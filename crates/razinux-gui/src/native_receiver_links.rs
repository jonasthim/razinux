//! Short-lived link observations scoped to the current USB connection handles.
use crate::{native_read::ConnectionRead, workspace_connection::ServiceConfig};
use razinux_core::inventory::{UsbConnection, UsbConnectionId};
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
    read: ConnectionRead<u8>,
    pending: Option<UsbConnectionId>,
    observed: HashMap<UsbConnectionId, (Instant, ReceiverLink)>,
}

impl ReceiverLinks {
    pub fn state(&self, handle: UsbConnectionId) -> ReceiverLink {
        self.observed
            .get(&handle)
            .filter(|(at, _)| at.elapsed() < MAX_AGE)
            .map_or(ReceiverLink::Unknown, |(_, state)| *state)
    }

    pub fn clear(&mut self) {
        self.read.clear();
        self.pending = None;
        self.observed.clear();
    }

    pub fn update(
        &mut self,
        connections: &[UsbConnection],
        config: Option<&ServiceConfig>,
        can_start: bool,
    ) {
        let receivers = || {
            connections
                .iter()
                .filter(|connection| connection.supports_naga_receiver_link_read())
                .map(|connection| connection.handle)
        };
        self.observed
            .retain(|handle, _| receivers().any(|id| id == *handle));
        self.pending = self
            .pending
            .filter(|handle| receivers().any(|id| id == *handle));
        self.read.poll(self.pending);
        if self.read.pending() {
            return;
        }
        if let Some(handle) = self.pending.take() {
            let state = match self.read.result(handle) {
                Some(Ok(1)) => ReceiverLink::Active,
                Some(Ok(0)) => ReceiverLink::Inactive,
                _ => ReceiverLink::Unknown,
            };
            self.observed.insert(handle, (Instant::now(), state));
        }
        if can_start
            && let Some(config) = config
            && let Some(handle) = receivers()
                .filter(|handle| {
                    self.observed
                        .get(handle)
                        .is_none_or(|(at, _)| at.elapsed() >= REFRESH)
                })
                .min_by_key(|handle| self.observed.get(handle).map(|(at, _)| *at))
        {
            self.read.start(
                handle,
                config,
                "receiver-link",
                Client::start_naga_receiver_link_read,
                Client::poll_naga_receiver_link_read,
            );
            self.pending = Some(handle);
        }
    }
}
