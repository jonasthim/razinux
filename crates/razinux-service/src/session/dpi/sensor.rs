use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{NagaSensorObservation, RequestBody, ResponseBody},
};
use std::io;

pub(super) type ResultData = Result<NagaSensorObservation, String>;
pub(in crate::session) type Provider = WiredProvider<NagaSensorObservation>;

impl Session {
    pub(in crate::session) fn start_sensor(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.sensor,
            connection,
            inventory,
            provider,
            UsbConnection::supports_naga_sensor_read,
        )
        .map(|job| ResponseBody::NagaSensorReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_sensor(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(
            &mut self.sensor,
            connection,
            job,
            inventory,
            NagaSensorObservation::is_valid,
        )
        .map(|observation| ResponseBody::NagaSensorReadStatus {
            connection,
            job,
            observation,
        })
        .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_sensor_read(&mut self, connection: UsbConnectionId) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaSensorReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaSensorReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Unexpected sensor read acknowledgement"),
        }
    }

    pub fn poll_naga_sensor_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<NagaSensorObservation>> {
        match self.request_with_budget(
            RequestBody::NagaSensorReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaSensorReadStatus {
                connection: returned,
                job: id,
                observation,
            } if returned == connection
                && id == job
                && observation
                    .as_ref()
                    .is_none_or(NagaSensorObservation::is_valid) =>
            {
                Ok(observation)
            }
            _ => self.reject("Invalid sensor read response"),
        }
    }
}
