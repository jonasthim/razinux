use super::{Client, FRAME_TIMEOUT, Session, WiredProvider, poll_wired_read, start_wired_read};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{NagaReceiverObservation, NagaReceiverRead, RequestBody, ResponseBody},
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(super) type Provider = Arc<
    dyn Fn(&UsbConnection, NagaReceiverRead, &AtomicBool) -> Result<NagaReceiverObservation, String>
        + Send
        + Sync,
>;

impl Session {
    pub(in crate::session) fn start_receiver_link_read(
        &mut self,
        connection: UsbConnectionId,
        read: NagaReceiverRead,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        let provider = provider.cloned().map(|provider| -> WiredProvider<_> {
            Arc::new(move |target, cancel| {
                let observation = provider(target, read, cancel)?;
                if !read.matches(observation) {
                    return Err("The receiver returned an unexpected observation".into());
                }
                Ok(observation)
            })
        });
        start_wired_read(
            &mut self.receiver_link,
            connection,
            inventory,
            provider.as_ref(),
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
        poll_wired_read(
            &mut self.receiver_link,
            connection,
            job,
            inventory,
            |value| value.firmware.is_none() || value.link == 0,
        )
        .map(|observation| ResponseBody::NagaReceiverLinkReadStatus {
            connection,
            job,
            observation,
        })
        .unwrap_or_else(super::ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_receiver_link_read(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<ProfileId> {
        self.start_receiver_read(connection, NagaReceiverRead::Link)
    }

    pub fn start_naga_receiver_firmware_read(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<ProfileId> {
        self.start_receiver_read(connection, NagaReceiverRead::Firmware)
    }

    fn start_receiver_read(
        &mut self,
        connection: UsbConnectionId,
        read: NagaReceiverRead,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::NagaReceiverLinkReadStart { connection, read },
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
        self.poll_receiver_read(connection, job, NagaReceiverRead::Link)
            .map(|value| value.map(|value| value.link))
    }

    pub fn poll_naga_receiver_firmware_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<[u8; 4]>> {
        self.poll_receiver_read(connection, job, NagaReceiverRead::Firmware)
            .map(|value| value.and_then(|value| value.firmware))
    }

    fn poll_receiver_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        read: NagaReceiverRead,
    ) -> io::Result<Option<NagaReceiverObservation>> {
        match self.request_with_budget(
            RequestBody::NagaReceiverLinkReadPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaReceiverLinkReadStatus {
                connection: returned,
                job: id,
                observation,
            } if returned == connection
                && id == job
                && observation.is_none_or(|value| read.matches(value)) =>
            {
                Ok(observation)
            }
            _ => self.reject("Invalid receiver link read response"),
        }
    }
}
