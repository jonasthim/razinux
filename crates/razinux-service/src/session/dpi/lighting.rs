use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{NagaLightingObservation, RequestBody, ResponseBody},
};
use std::io;

pub(super) type ResultData = Result<NagaLightingObservation, String>;
pub(in crate::session) type Provider = WiredProvider<NagaLightingObservation>;

impl Session {
    pub(in crate::session) fn start_lighting(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.lighting,
            connection,
            inventory,
            provider,
            UsbConnection::supports_mouse_lighting_read,
        )
        .map(|job| ResponseBody::NagaLightingReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_lighting(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(
            &mut self.lighting,
            connection,
            job,
            inventory,
            NagaLightingObservation::is_valid,
        )
        .map(|observation| ResponseBody::NagaLightingReadStatus {
            connection,
            job,
            observation,
        })
        .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_lighting_read(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaLightingReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaLightingReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Unexpected lighting read acknowledgement"),
        }
    }

    pub fn poll_naga_lighting_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<NagaLightingObservation>> {
        match self.request_with_budget(
            RequestBody::NagaLightingReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaLightingReadStatus {
                connection: returned,
                job: id,
                observation,
            } if returned == connection
                && id == job
                && observation
                    .as_ref()
                    .is_none_or(NagaLightingObservation::is_valid) =>
            {
                Ok(observation)
            }
            _ => self.reject("Invalid lighting read response"),
        }
    }
}
