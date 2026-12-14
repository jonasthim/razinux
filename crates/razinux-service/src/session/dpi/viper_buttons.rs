use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{RequestBody, ResponseBody, ViperButtonObservation},
};
use std::io;

pub(super) type ResultData = Result<ViperButtonObservation, String>;
pub(in crate::session) type Provider = WiredProvider<ViperButtonObservation>;

impl Session {
    pub(in crate::session) fn start_viper_buttons(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.viper_buttons,
            connection,
            inventory,
            provider,
            UsbConnection::supports_viper_button_lab_read,
        )
        .map(|job| ResponseBody::ViperButtonReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_viper_buttons(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(
            &mut self.viper_buttons,
            connection,
            job,
            inventory,
            ViperButtonObservation::is_valid,
        )
        .map(|observation| ResponseBody::ViperButtonReadStatus {
            connection,
            job,
            observation,
        })
        .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_viper_button_read(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::ViperButtonReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::ViperButtonReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Unexpected Viper Mini button read acknowledgement"),
        }
    }

    pub fn poll_viper_button_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<ViperButtonObservation>> {
        match self.request_with_budget(
            RequestBody::ViperButtonReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::ViperButtonReadStatus {
                connection: returned,
                job: id,
                observation,
            } if returned == connection
                && id == job
                && observation
                    .as_ref()
                    .is_none_or(ViperButtonObservation::is_valid) =>
            {
                Ok(observation)
            }
            _ => self.reject("Invalid Viper Mini button read response"),
        }
    }
}
