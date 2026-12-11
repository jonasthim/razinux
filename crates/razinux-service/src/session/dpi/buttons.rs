use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{NagaButtonObservation, RequestBody, ResponseBody},
};
use std::io;

pub(super) type ResultData = Result<NagaButtonObservation, String>;
pub(in crate::session) type Provider = WiredProvider<NagaButtonObservation>;

impl Session {
    pub(in crate::session) fn start_buttons(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.buttons,
            connection,
            inventory,
            provider,
            UsbConnection::supports_naga_button_read,
        )
        .map(|job| ResponseBody::NagaButtonReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_buttons(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(
            &mut self.buttons,
            connection,
            job,
            inventory,
            NagaButtonObservation::is_valid,
        )
        .map(|observation| ResponseBody::NagaButtonReadStatus {
            connection,
            job,
            observation,
        })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn start_sideplate(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&WiredProvider<u8>>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.sideplate,
            connection,
            inventory,
            provider,
            UsbConnection::supports_naga_button_read,
        )
        .map(|job| ResponseBody::NagaSideplateReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_sideplate(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(&mut self.sideplate, connection, job, inventory, |_| true)
            .map(|status| ResponseBody::NagaSideplateReadStatus {
                connection,
                job,
                status,
            })
            .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_sideplate_read(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaSideplateReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaSideplateReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid sideplate observation acknowledgement"),
        }
    }

    pub fn poll_naga_sideplate_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<u8>> {
        match self.request_with_budget(
            RequestBody::NagaSideplateReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaSideplateReadStatus {
                connection: returned,
                job: id,
                status,
            } if returned == connection && id == job => Ok(status),
            _ => self.reject("Invalid sideplate observation response"),
        }
    }

    pub fn start_naga_button_read(&mut self, connection: UsbConnectionId) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaButtonReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaButtonReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Unexpected button read acknowledgement"),
        }
    }

    pub fn poll_naga_button_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<NagaButtonObservation>> {
        match self.request_with_budget(
            RequestBody::NagaButtonReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaButtonReadStatus {
                connection: returned,
                job: id,
                observation,
            } if returned == connection
                && id == job
                && observation
                    .as_ref()
                    .is_none_or(NagaButtonObservation::is_valid) =>
            {
                Ok(observation)
            }
            _ => self.reject("Invalid button read response"),
        }
    }
}
