use super::{Client, FRAME_TIMEOUT, Job, ReadFailure, Session, poll_wired_read, read_failure};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::UsbConnection,
    ipc::{ErrorCode, NagaConnectionObservation, NagaConnectionPair, RequestBody, ResponseBody},
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(super) type ResultData = Result<NagaConnectionObservation, String>;
pub(in crate::session) type Provider =
    Arc<dyn Fn(&UsbConnection, &UsbConnection, &AtomicBool) -> ResultData + Send + Sync>;

impl Session {
    pub(in crate::session) fn start_connection_read(
        &mut self,
        pair: NagaConnectionPair,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        self.launch_connection_read(pair, inventory, provider)
            .map(|job| ResponseBody::NagaConnectionReadStarted { pair, job })
            .unwrap_or_else(ReadFailure::response)
    }

    fn launch_connection_read(
        &mut self,
        pair: NagaConnectionPair,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> Result<ProfileId, ReadFailure> {
        if self.connection.as_ref().is_some_and(Job::blocks_new) {
            return Err(read_failure(
                ErrorCode::Busy,
                "A connection comparison is already active",
            ));
        }
        self.connection = None;
        let provider = provider.cloned().ok_or_else(|| {
            read_failure(
                ErrorCode::Unavailable,
                "Connection comparison is unavailable in this resident",
            )
        })?;
        let snapshot = inventory.freeze();
        let revision = snapshot.status.revision;
        let mut wired = None;
        let mut receiver = None;
        for connection in snapshot
            .connections()
            .map_err(|error| read_failure(ErrorCode::Unavailable, error.to_string()))?
        {
            if connection.handle == pair.wired && connection.supports_naga_wired_identity_read() {
                wired = Some(connection);
            } else if connection.handle == pair.receiver
                && connection.supports_naga_receiver_link_read()
            {
                receiver = Some(connection);
            }
        }
        let (Some(wired), Some(receiver)) = (wired, receiver) else {
            return Err(read_failure(
                ErrorCode::Unavailable,
                "Select a wired Naga Pro and a Naga Pro receiver",
            ));
        };
        let selected_wired = wired.clone();
        let mut job = Job::launch(
            "razinux-naga-connections",
            receiver,
            revision,
            move |receiver, stop| provider(&selected_wired, receiver, stop),
        )
        .map_err(|error| read_failure(ErrorCode::Unavailable, error.to_string()))?;
        job.second_target = Some(wired);
        let id = job.id;
        self.connection = Some(job);
        Ok(id)
    }

    pub(in crate::session) fn poll_connection_read(
        &mut self,
        pair: NagaConnectionPair,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        if self
            .connection
            .as_ref()
            .and_then(|job| job.second_target.as_ref())
            .is_none_or(|wired| wired.handle != pair.wired)
        {
            return read_failure(ErrorCode::InvalidRequest, "Read identity does not match")
                .response();
        }
        poll_wired_read(&mut self.connection, pair.receiver, job, inventory, |_| {
            true
        })
        .map(|observation| ResponseBody::NagaConnectionReadStatus {
            pair,
            job,
            observation,
        })
        .unwrap_or_else(ReadFailure::response)
    }
}

impl Client {
    pub fn start_naga_connection_read(
        &mut self,
        pair: NagaConnectionPair,
    ) -> io::Result<ProfileId> {
        match self
            .request_with_budget(RequestBody::NagaConnectionReadStart { pair }, FRAME_TIMEOUT)?
        {
            ResponseBody::NagaConnectionReadStarted {
                pair: returned,
                job,
            } if returned == pair && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid connection comparison acknowledgement"),
        }
    }

    pub fn poll_naga_connection_read(
        &mut self,
        pair: NagaConnectionPair,
        job: ProfileId,
    ) -> io::Result<Option<NagaConnectionObservation>> {
        match self.request_with_budget(
            RequestBody::NagaConnectionReadPoll { pair, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::NagaConnectionReadStatus {
                pair: returned,
                job: id,
                observation,
            } if returned == pair && id == job => Ok(observation),
            _ => self.reject("Invalid connection comparison response"),
        }
    }
}
