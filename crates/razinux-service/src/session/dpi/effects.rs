use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{NagaEffectsObservation, RequestBody, ResponseBody},
};
use std::io;

pub(super) type ResultData = Result<NagaEffectsObservation, String>;
pub(in crate::session) type Provider = WiredProvider<NagaEffectsObservation>;

impl Session {
    pub(in crate::session) fn start_effects(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.effects,
            connection,
            inventory,
            provider,
            UsbConnection::supports_naga_effect_read,
        )
        .map(|job| ResponseBody::NagaEffectsReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_effects(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(
            &mut self.effects,
            connection,
            job,
            inventory,
            NagaEffectsObservation::is_valid,
        )
        .map(|observation| ResponseBody::NagaEffectsReadStatus {
            connection,
            job,
            observation,
        })
        .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_effects_read(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaEffectsReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaEffectsReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Unexpected effect read acknowledgement"),
        }
    }

    pub fn poll_naga_effects_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<NagaEffectsObservation>> {
        match self.request_with_budget(
            RequestBody::NagaEffectsReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaEffectsReadStatus {
                connection: returned,
                job: id,
                observation,
            } if returned == connection
                && id == job
                && observation
                    .as_ref()
                    .is_none_or(NagaEffectsObservation::is_valid) =>
            {
                Ok(observation)
            }
            _ => self.reject("Invalid effect read response"),
        }
    }
}
