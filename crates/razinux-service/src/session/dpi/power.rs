use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{NagaPowerObservation, RequestBody, ResponseBody},
};
use std::io;

pub(super) type ResultData = Result<NagaPowerObservation, String>;
pub(in crate::session) type Provider = WiredProvider<NagaPowerObservation>;

impl Session {
    pub(in crate::session) fn start_power_read(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.power,
            connection,
            inventory,
            provider,
            UsbConnection::supports_naga_power_read,
        )
        .map(|job| ResponseBody::NagaPowerReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_power_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(&mut self.power, connection, job, inventory, |_| true)
            .map(|observation| ResponseBody::NagaPowerReadStatus {
                connection,
                job,
                observation,
            })
            .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_power_read(&mut self, connection: UsbConnectionId) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaPowerReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaPowerReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid power read acknowledgement"),
        }
    }

    pub fn poll_naga_power_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<NagaPowerObservation>> {
        match self.request_with_budget(
            RequestBody::NagaPowerReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaPowerReadStatus {
                connection: returned,
                job: id,
                observation,
            } if returned == connection && id == job => Ok(observation),
            _ => self.reject("Invalid power read response"),
        }
    }
}
