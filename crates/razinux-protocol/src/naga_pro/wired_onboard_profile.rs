//! Candidate profile selection from the pinned Naga Pro middleware.
//! Linux callers must bind an exclusive dummy USB generation for this lab.
use super::{
    Error, ProfileListObservation, Query, Response,
    wired_edit::{ApplyError, ExchangeError, query, require_mode},
};
use crate::{
    frame25::{Protocol25Encoder, decode_reply},
    protocol25::CommandStatus,
};
use std::num::NonZeroU8;

#[derive(Debug, PartialEq, Eq)]
pub struct WiredOnboardProfileSelection {
    expected_id: NonZeroU8,
    requested_id: NonZeroU8,
}

impl WiredOnboardProfileSelection {
    pub fn new(expected_id: u8, requested_id: u8) -> Option<Self> {
        (expected_id != requested_id).then_some(Self {
            expected_id: NonZeroU8::new(expected_id)?,
            requested_id: NonZeroU8::new(requested_id)?,
        })
    }

    /// Check the occupied profiles and saved active ID, send one SET,
    /// then independently verify the new ID and the same profile inventory.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<(), ApplyError<E>> {
        let firmware = query(Query::FirmwareVersion {}, encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?;
        if firmware != (Response::Firmware { major: 2, minor: 1 }) {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }

        require_mode(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        let active = active_id(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        if active != self.expected_id.get() {
            return Err(ApplyError::BaselineChanged);
        }

        let inventory = read_inventory(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        if !inventory.permits_selection(self.expected_id, self.requested_id) {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        let active = active_id(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        if active != self.expected_id.get() {
            return Err(ApplyError::BaselineChanged);
        }
        require_mode(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;

        let request = encoder
            .encode([1, 5, 0x04], &[self.requested_id.get()], None)
            .map_err(|error| {
                ApplyError::BeforeWrite(ExchangeError::Command(Error::Frame(error)))
            })?;
        let response = exchange(&request)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Transport(error)))?;
        let ack = decode_reply(&response, &request)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Reply(error)))?;
        if ack.status != CommandStatus::Success {
            return Err(ApplyError::Unconfirmed(ExchangeError::Rejected(ack.status)));
        }

        let after = read_inventory(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        let observed_id = active_id(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        require_mode(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        if after != inventory || observed_id != self.requested_id.get() {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(())
    }
}

#[derive(PartialEq, Eq)]
struct ProfileInventory {
    count: u8,
    capacity: u8,
    list: ProfileListObservation,
}

impl ProfileInventory {
    fn permits_selection(&self, expected: NonZeroU8, requested: NonZeroU8) -> bool {
        occupied_profile_ids(expected.get(), self.count, self.capacity, &self.list)
            .is_some_and(|ids| ids.contains(&requested.get()))
    }
}

/// Check the occupied IDs independently of the opaque list header.
pub fn occupied_profile_ids(
    active_id: u8,
    count: u8,
    capacity: u8,
    list: &ProfileListObservation,
) -> Option<&[u8]> {
    let ids = list.ids();
    if !list.is_structurally_valid()
        || count > capacity
        || ids.len() != usize::from(count)
        || !ids.contains(&active_id)
    {
        return None;
    }
    let mut seen = [false; 256];
    for &id in ids {
        let present = &mut seen[usize::from(id)];
        if id == 0 || *present {
            return None;
        }
        *present = true;
    }
    Some(ids)
}

fn read_inventory<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<ProfileInventory, ExchangeError<E>> {
    let [
        Response::ProfileCount { count },
        Response::ProfileList { value: list },
        Response::ProfileCapacity { maximum: capacity },
    ] = [
        query(Query::ProfileCount {}, encoder, exchange)?,
        query(Query::ProfileList {}, encoder, exchange)?,
        query(Query::ProfileCapacity {}, encoder, exchange)?,
    ]
    else {
        return Err(ExchangeError::UnexpectedDeviceState);
    };
    Ok(ProfileInventory {
        count,
        capacity,
        list,
    })
}

fn active_id<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<u8, ExchangeError<E>> {
    match query(Query::ActiveProfile {}, encoder, exchange)? {
        Response::ActiveProfile { profile_id } => Ok(profile_id),
        _ => Err(ExchangeError::UnexpectedDeviceState),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame25::ReplyError;

    struct Device {
        active: u8,
        count: u8,
        ids: Vec<u8>,
        update: bool,
        status: u8,
        change_list: bool,
        wrong_ack: bool,
        sets: Vec<u8>,
    }

    impl Default for Device {
        fn default() -> Self {
            Self {
                active: 1,
                count: 2,
                ids: vec![1, 2],
                update: true,
                status: 2,
                change_list: false,
                wrong_ack: false,
                sets: vec![],
            }
        }
    }

    impl Device {
        fn exchange(&mut self, request: &[u8; 90]) -> Result<Vec<u8>, ()> {
            let mut reply = vec![0; 90];
            let mut response_id = request[7];
            let mut status = 2;
            let payload = match (request[6], response_id) {
                (0, 0x81) => vec![2, 1],
                (0, 0x84) => vec![0, 0],
                (5, 0x80) => vec![self.count],
                (5, 0x81) => {
                    let mut list = vec![5];
                    list.extend_from_slice(&self.ids);
                    list
                }
                (5, 0x84) => vec![self.active],
                (5, 0x8a) => vec![5],
                (5, 0x04) => {
                    assert_eq!(request[5], 1);
                    assert!(request[9..88].iter().all(|&byte| byte == 0));
                    self.sets.push(request[8]);
                    if self.update {
                        self.active = request[8];
                    }
                    if self.change_list {
                        self.ids = vec![1, 3];
                    }
                    if self.wrong_ack {
                        response_id = 0x84;
                    }
                    status = self.status;
                    vec![]
                }
                command => panic!("Unexpected report {command:?}"),
            };
            reply[..8].copy_from_slice(&[
                status,
                request[1],
                0,
                0,
                0,
                payload.len() as u8,
                request[6],
                response_id,
            ]);
            reply[8..8 + payload.len()].copy_from_slice(&payload);
            reply[88] = reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
            Ok(reply)
        }

        fn select(&mut self, from: u8, to: u8) -> Result<(), ApplyError<()>> {
            WiredOnboardProfileSelection::new(from, to)
                .unwrap()
                .apply_with_transport(&mut Protocol25Encoder::default(), |frame| {
                    self.exchange(frame)
                })
        }
    }

    #[test]
    fn verifies_selection_and_separate_restore_with_empty_acknowledgements() {
        let mut device = Device::default();
        assert_eq!(device.select(1, 2), Ok(()));
        assert_eq!(device.active, 2);
        assert_eq!(device.select(2, 1), Ok(()));
        assert_eq!(device.active, 1);
        assert_eq!(device.sets, [2, 1]);
    }

    #[test]
    fn requires_both_distinct_occupied_ids_and_a_current_baseline() {
        assert!(WiredOnboardProfileSelection::new(1, 1).is_none());
        assert!(WiredOnboardProfileSelection::new(0, 2).is_none());
        assert!(WiredOnboardProfileSelection::new(1, 0).is_none());
        let mut wrong_baseline = Device {
            active: 2,
            ..Device::default()
        };
        assert_eq!(
            wrong_baseline.select(1, 2),
            Err(ApplyError::BaselineChanged)
        );
        assert!(wrong_baseline.sets.is_empty());
        for (count, ids) in [
            (1, vec![1]),
            (2, vec![1]),
            (3, vec![1, 2, 2]),
            (3, vec![0, 1, 2]),
        ] {
            let mut device = Device {
                count,
                ids,
                ..Device::default()
            };
            assert_eq!(
                device.select(1, 2),
                Err(ApplyError::BeforeWrite(
                    ExchangeError::UnexpectedDeviceState
                ))
            );
            assert!(device.sets.is_empty());
        }
    }

    #[test]
    fn never_retries_a_set_with_stale_readback_changed_inventory_or_bad_acknowledgement() {
        for (mut device, error) in [
            (
                Device {
                    update: false,
                    ..Device::default()
                },
                ExchangeError::UnexpectedDeviceState,
            ),
            (
                Device {
                    change_list: true,
                    ..Device::default()
                },
                ExchangeError::UnexpectedDeviceState,
            ),
            (
                Device {
                    status: 5,
                    update: false,
                    ..Device::default()
                },
                ExchangeError::Rejected(CommandStatus::NotSupported),
            ),
            (
                Device {
                    wrong_ack: true,
                    ..Device::default()
                },
                ExchangeError::Reply(ReplyError::Correlation),
            ),
        ] {
            assert_eq!(device.select(1, 2), Err(ApplyError::Unconfirmed(error)));
            assert_eq!(device.sets, [2]);
        }
    }
}
