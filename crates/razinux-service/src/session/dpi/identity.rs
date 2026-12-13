use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{NagaIdentityKey, RequestBody, ResponseBody},
};
use std::io;

impl Session {
    pub(in crate::session) fn start_identity_read(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&WiredProvider<NagaIdentityKey>>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.identity,
            connection,
            inventory,
            provider,
            UsbConnection::supports_naga_wired_identity_read,
        )
        .map(|job| ResponseBody::NagaIdentityReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_identity_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(&mut self.identity, connection, job, inventory, |_| true)
            .map(|key| ResponseBody::NagaIdentityReadStatus {
                connection,
                job,
                key,
            })
            .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_identity_read(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaIdentityReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaIdentityReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid Naga identity read acknowledgement"),
        }
    }

    pub fn poll_naga_identity_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<NagaIdentityKey>> {
        match self.request_with_budget(
            RequestBody::NagaIdentityReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaIdentityReadStatus {
                connection: returned,
                job: id,
                key,
            } if returned == connection && id == job => Ok(key),
            _ => self.reject("Invalid Naga identity read response"),
        }
    }
}
