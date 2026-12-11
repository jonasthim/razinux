use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{NagaOnboardObservation, RequestBody, ResponseBody},
};
use std::io;

pub(super) type ResultData = Result<NagaOnboardObservation, String>;
pub(in crate::session) type Provider = WiredProvider<NagaOnboardObservation>;

impl Session {
    pub(in crate::session) fn start_onboard_read(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.onboard,
            connection,
            inventory,
            provider,
            UsbConnection::supports_naga_onboard_read,
        )
        .map(|job| ResponseBody::NagaOnboardReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_onboard_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(
            &mut self.onboard,
            connection,
            job,
            inventory,
            NagaOnboardObservation::is_valid,
        )
        .map(|observation| ResponseBody::NagaOnboardReadStatus {
            connection,
            job,
            observation,
        })
        .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_onboard_read(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaOnboardReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaOnboardReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid onboard profile read acknowledgement"),
        }
    }

    pub fn poll_naga_onboard_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<NagaOnboardObservation>> {
        match self.request_with_budget(
            RequestBody::NagaOnboardReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaOnboardReadStatus {
                connection: returned,
                job: id,
                observation,
            } if returned == connection
                && id == job
                && observation
                    .as_ref()
                    .is_none_or(NagaOnboardObservation::is_valid) =>
            {
                Ok(observation)
            }
            _ => self.reject("Invalid onboard profile read response"),
        }
    }
}
