//! Short-lived receiver and identity observations bound to inventory handles.
use crate::{native_read::ConnectionRead, workspace_connection::ServiceConfig};
use razinux_core::{
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{NagaConnectionObservation, NagaConnectionPair},
};
use razinux_service::session::Client;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

const REFRESH: Duration = Duration::from_secs(5);
const MAX_AGE: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReceiverLink {
    Active,
    Inactive,
    Unknown,
}

#[derive(Default)]
pub(crate) struct ReceiverLinks {
    link_read: ConnectionRead<u8>,
    pending_link: Option<UsbConnectionId>,
    observed: HashMap<UsbConnectionId, (Instant, ReceiverLink)>,
    firmware_read: ConnectionRead<[u8; 4]>,
    firmware_target: Option<UsbConnectionId>,
    firmware_results: HashMap<UsbConnectionId, Result<[u8; 4], String>>,
    comparison_read: ConnectionRead<NagaConnectionObservation, NagaConnectionPair>,
    pending_comparison: Option<NagaConnectionPair>,
    comparisons: HashMap<NagaConnectionPair, (Instant, Option<NagaConnectionObservation>)>,
}

impl ReceiverLinks {
    pub fn state(&self, handle: UsbConnectionId) -> ReceiverLink {
        self.observed
            .get(&handle)
            .filter(|(at, _)| at.elapsed() < MAX_AGE)
            .map_or(ReceiverLink::Unknown, |(_, state)| *state)
    }

    pub fn last_observed_state(&self, handle: UsbConnectionId) -> ReceiverLink {
        self.observed
            .get(&handle)
            .map_or(ReceiverLink::Unknown, |(_, state)| *state)
    }

    pub fn clear(&mut self) {
        self.link_read.clear();
        self.pending_link = None;
        self.observed.clear();
        self.firmware_read.clear();
        self.firmware_target = None;
        self.firmware_results.clear();
        self.comparison_read.clear();
        self.pending_comparison = None;
        self.comparisons.clear();
    }

    pub fn pending(&self) -> bool {
        self.link_read.pending() || self.comparison_read.pending() || self.firmware_read.pending()
    }

    pub fn can_read_firmware(&self, handle: UsbConnectionId) -> bool {
        self.state(handle) == ReceiverLink::Inactive
            && !self.link_read.pending()
            && !self.comparison_read.pending()
            && !self.firmware_read.pending()
    }

    pub fn read_firmware(&mut self, handle: UsbConnectionId, config: &ServiceConfig) {
        if self.can_read_firmware(handle) {
            self.firmware_target = Some(handle);
            self.firmware_read.start(
                handle,
                config,
                "receiver-firmware",
                Client::start_naga_receiver_firmware_read,
                Client::poll_naga_receiver_firmware_read,
            );
        }
    }

    pub fn firmware_pending(&self, handle: UsbConnectionId) -> bool {
        self.firmware_target == Some(handle) && self.firmware_read.pending()
    }

    pub fn firmware_result(&self, handle: UsbConnectionId) -> Option<Result<&[u8; 4], &str>> {
        (self.state(handle) == ReceiverLink::Inactive)
            .then(|| self.firmware_results.get(&handle))
            .flatten()
            .map(|result| result.as_ref().map_err(String::as_str))
    }

    pub fn update(
        &mut self,
        connections: &[UsbConnection],
        config: Option<&ServiceConfig>,
        can_start: bool,
    ) {
        let receivers = connections
            .iter()
            .filter(|connection| connection.supports_naga_receiver_link_read())
            .map(|connection| connection.handle)
            .collect::<Vec<_>>();
        self.observed.retain(|handle, _| receivers.contains(handle));
        self.pending_link = self
            .pending_link
            .filter(|handle| receivers.contains(handle));
        self.link_read.poll(self.pending_link);
        if !self.link_read.pending()
            && let Some(handle) = self.pending_link.take()
        {
            let state = match self.link_read.result(handle) {
                Some(Ok(1)) => ReceiverLink::Active,
                Some(Ok(0)) => ReceiverLink::Inactive,
                _ => ReceiverLink::Unknown,
            };
            self.observed.insert(handle, (Instant::now(), state));
        }

        let (wired, active) = self.identity_candidates(connections);
        let current = |pair: &NagaConnectionPair| {
            wired.contains(&pair.wired) && active.contains(&pair.receiver)
        };
        self.comparisons.retain(|pair, _| current(pair));
        self.pending_comparison = self.pending_comparison.filter(current);
        self.comparison_read.poll(self.pending_comparison);
        if !self.comparison_read.pending()
            && let Some(pair) = self.pending_comparison.take()
        {
            let observation = self
                .comparison_read
                .result(pair)
                .and_then(Result::ok)
                .copied();
            let at = Instant::now();
            let state = match observation {
                Some(NagaConnectionObservation::ReceiverInactive) => Some(ReceiverLink::Inactive),
                Some(
                    NagaConnectionObservation::ReceiverLinkUnknown { .. }
                    | NagaConnectionObservation::ReceiverLinkChanged
                    | NagaConnectionObservation::ReceiverSerialChanged,
                ) => Some(ReceiverLink::Unknown),
                _ => None,
            };
            if let Some(state) = state {
                self.observed.insert(pair.receiver, (at, state));
                self.comparisons
                    .retain(|key, _| key.receiver != pair.receiver);
            } else {
                self.comparisons.insert(pair, (at, observation));
            }
        }

        self.firmware_target = self.firmware_target.filter(|handle| {
            receivers.contains(handle) && self.state(*handle) == ReceiverLink::Inactive
        });
        self.firmware_read.poll(self.firmware_target);
        if !self.firmware_read.pending()
            && let Some(handle) = self.firmware_target.take()
            && let Some(result) = self.firmware_read.result(handle)
        {
            self.firmware_results
                .insert(handle, result.copied().map_err(str::to_owned));
        }
        self.firmware_results.retain(|handle, _| {
            receivers.contains(handle)
                && self.observed.get(handle).is_some_and(|(at, state)| {
                    at.elapsed() < MAX_AGE && *state == ReceiverLink::Inactive
                })
        });

        if !can_start
            || self.link_read.pending()
            || self.comparison_read.pending()
            || self.firmware_read.pending()
        {
            return;
        }
        let Some(config) = config else { return };
        let next_link = receivers
            .iter()
            .copied()
            .map(|handle| (handle, self.observed.get(&handle).map(|(at, _)| *at)))
            .filter(|(_, observed_at)| needs_refresh(*observed_at))
            .min_by_key(|(_, observed_at)| *observed_at);
        let next_pair = wired
            .iter()
            .flat_map(|&wired| {
                active
                    .iter()
                    .copied()
                    .map(move |receiver| NagaConnectionPair { wired, receiver })
            })
            .filter(|pair| self.state(pair.receiver) == ReceiverLink::Active)
            .map(|pair| (pair, self.comparisons.get(&pair).map(|(at, _)| *at)))
            .filter(|(_, observed_at)| needs_refresh(*observed_at))
            .min_by_key(|(_, observed_at)| *observed_at);

        if let Some((handle, at)) = next_link
            && next_pair.is_none_or(|(_, pair_at)| at <= pair_at)
        {
            self.link_read.start(
                handle,
                config,
                "receiver-link",
                Client::start_naga_receiver_link_read,
                Client::poll_naga_receiver_link_read,
            );
            self.pending_link = Some(handle);
        } else if let Some((pair, _)) = next_pair {
            self.comparison_read.start(
                pair,
                config,
                "naga-connections",
                Client::start_naga_connection_read,
                Client::poll_naga_connection_read,
            );
            self.pending_comparison = Some(pair);
        } else if let Some(handle) = receivers.into_iter().find(|handle| {
            self.state(*handle) == ReceiverLink::Inactive
                && !self.firmware_results.contains_key(handle)
        }) {
            self.read_firmware(handle, config);
        }
    }

    fn identity_candidates(
        &self,
        connections: &[UsbConnection],
    ) -> (Vec<UsbConnectionId>, Vec<UsbConnectionId>) {
        let mut wired = Vec::new();
        let mut active = Vec::new();
        for connection in connections {
            if connection.supports_naga_wired_identity_read() {
                wired.push(connection.handle);
            } else if connection.supports_naga_receiver_link_read()
                && self.state(connection.handle) == ReceiverLink::Active
            {
                active.push(connection.handle);
            }
        }
        (wired, active)
    }

    /// The order of connections cannot break ties. Require a conclusive,
    /// unique result in both directions for every grouped pair.
    pub fn matching_receivers(
        &self,
        connections: &[UsbConnection],
    ) -> HashMap<UsbConnectionId, UsbConnectionId> {
        let (wired, active) = self.identity_candidates(connections);
        let compare = |wired, receiver| {
            self.comparisons
                .get(&NagaConnectionPair { wired, receiver })
                .filter(|(at, _)| at.elapsed() < MAX_AGE)
                .and_then(|(_, observation)| *observation)
        };
        wired
            .iter()
            .copied()
            .filter_map(|mouse| {
                let receiver = unique_match(&active, |receiver| compare(mouse, receiver))?;
                (unique_match(&wired, |wired| compare(wired, receiver)) == Some(mouse))
                    .then_some((mouse, receiver))
            })
            .collect()
    }
}

fn needs_refresh(at: Option<Instant>) -> bool {
    at.is_none_or(|at| at.elapsed() >= REFRESH)
}

fn unique_match(
    candidates: &[UsbConnectionId],
    compare: impl Fn(UsbConnectionId) -> Option<NagaConnectionObservation>,
) -> Option<UsbConnectionId> {
    let mut matched = None;
    for &candidate in candidates {
        match compare(candidate) {
            Some(NagaConnectionObservation::DifferentSerials) => {}
            Some(NagaConnectionObservation::MatchingSerials) if matched.is_none() => {
                matched = Some(candidate);
            }
            _ => return None,
        }
    }
    matched
}
