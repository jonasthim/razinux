use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{NagaBatteryObservation, RequestBody, ResponseBody},
};
use std::io;

pub(super) type ResultData = Result<NagaBatteryObservation, String>;
pub(in crate::session) type Provider = WiredProvider<NagaBatteryObservation>;

impl Session {
    pub(in crate::session) fn start_battery_read(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.battery,
            connection,
            inventory,
            provider,
            UsbConnection::supports_naga_battery_read,
        )
        .map(|job| ResponseBody::NagaBatteryReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_battery_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(
            &mut self.battery,
            connection,
            job,
            inventory,
            NagaBatteryObservation::is_valid,
        )
        .map(|observation| ResponseBody::NagaBatteryReadStatus {
            connection,
            job,
            observation,
        })
        .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_battery_read(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaBatteryReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaBatteryReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid battery read acknowledgement"),
        }
    }

    pub fn poll_naga_battery_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<NagaBatteryObservation>> {
        match self.request_with_budget(
            RequestBody::NagaBatteryReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaBatteryReadStatus {
                connection: returned,
                job: id,
                observation,
            } if returned == connection
                && id == job
                && observation
                    .as_ref()
                    .is_none_or(NagaBatteryObservation::is_valid) =>
            {
                Ok(observation)
            }
            _ => self.reject("Invalid battery read response"),
        }
    }
}
