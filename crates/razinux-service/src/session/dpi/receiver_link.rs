use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{RequestBody, ResponseBody},
};
use std::io;

impl Session {
    pub(in crate::session) fn start_receiver_link_read(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&WiredProvider<u8>>,
    ) -> ResponseBody {
        start_wired_read(
            &mut self.receiver_link,
            connection,
            inventory,
            provider,
            UsbConnection::supports_naga_receiver_link_read,
        )
        .map(|job| ResponseBody::NagaReceiverLinkReadStarted { connection, job })
        .unwrap_or_else(super::ReadFailure::response)
    }

    pub(in crate::session) fn poll_receiver_link_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_wired_read(&mut self.receiver_link, connection, job, inventory, |_| {
            true
        })
        .map(|raw| ResponseBody::NagaReceiverLinkReadStatus {
            connection,
            job,
            raw,
        })
        .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_receiver_link_read(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaReceiverLinkReadStart { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaReceiverLinkReadStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid receiver link read acknowledgement"),
        }
    }

    pub fn poll_naga_receiver_link_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<u8>> {
        match self.request_with_budget(
            RequestBody::NagaReceiverLinkReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaReceiverLinkReadStatus {
                connection: returned,
                job: id,
                raw,
            } if returned == connection && id == job => Ok(raw),
            _ => self.reject("Invalid receiver link read response"),
        }
    }
}
