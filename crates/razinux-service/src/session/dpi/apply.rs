use super::{Client, FRAME_TIMEOUT, Job, ReadFailure, Reader, Session, error, poll_write_job};
use razinux_core::{
    ProfileId,
    inventory::{NAGA_PRO_WIRED_PID, UsbConnection, UsbConnectionId},
    ipc::{DpiApplyDraft, DpiApplyOutcome, ErrorCode, RequestBody, ResponseBody},
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(super) type ResultData = DpiApplyOutcome;
pub(in crate::session) type Provider =
    Arc<dyn Fn(&UsbConnection, &DpiApplyDraft, &AtomicBool) -> DpiApplyOutcome + Send + Sync>;

impl Session {
    pub(in crate::session) fn start_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: DpiApplyDraft,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if self.apply_job.as_ref().is_some_and(Job::blocks_new) {
            return error(
                ErrorCode::Busy,
                "A DPI Apply is already active on this connection",
            );
        }
        self.apply_job = None;
        let Some(provider) = provider.cloned() else {
            return error(ErrorCode::Unavailable, "Native DPI Apply is disabled");
        };
        if draft.plan().is_err() {
            return error(ErrorCode::InvalidRequest, "Invalid wired DPI draft");
        }
        let snapshot = inventory.freeze();
        let revision = snapshot.status.revision;
        let target = match snapshot.resolve_connection(connection) {
            Ok(target)
                if target.parent.product_id == NAGA_PRO_WIRED_PID
                    && target.supports_naga_dpi_read() =>
            {
                target
            }
            _ => {
                return error(
                    ErrorCode::Unavailable,
                    "DPI Apply requires the wired Naga Pro connection",
                );
            }
        };
        match Job::launch(
            "razinux-dpi-apply",
            target,
            revision,
            move |target, stop| {
                let outcome = provider(target, &draft, stop);
                if draft.accepts_outcome(&outcome) {
                    outcome
                } else {
                    unconfirmed("Invalid DPI Apply result from the provider")
                }
            },
        ) {
            Ok(job) => {
                let id = job.id;
                self.apply_job = Some(job);
                ResponseBody::DpiApplyStarted {
                    connection,
                    job: id,
                }
            }
            Err(error) => super::error(ErrorCode::Unavailable, error.to_string()),
        }
    }

    pub(in crate::session) fn poll_apply(
        &mut self,
        connection: UsbConnectionId,
        id: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_write_job(&mut self.apply_job, connection, id, inventory, unconfirmed)
            .map(|outcome| ResponseBody::DpiApplyStatus {
                connection,
                job: id,
                outcome,
            })
            .unwrap_or_else(ReadFailure::response)
    }
}

impl Client {
    pub fn dpi_apply_range(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<Option<razinux_core::device::Range>> {
        match self.request_with_budget(
            RequestBody::DpiApplyCapability { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::DpiApplyCapability {
                connection: returned,
                range,
            } if returned == connection
                && range.is_none_or(|value| value == DpiApplyDraft::LAB_RANGE) =>
            {
                Ok(range)
            }
            _ => self.reject("Invalid DPI Apply capability"),
        }
    }

    pub fn start_dpi_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: &DpiApplyDraft,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::DpiApplyStart {
                connection,
                draft: draft.clone(),
            },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::DpiApplyStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Unexpected DPI Apply acknowledgement"),
        }
    }

    pub fn poll_dpi_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        draft: &DpiApplyDraft,
    ) -> io::Result<Option<DpiApplyOutcome>> {
        match self
            .request_with_budget(RequestBody::DpiApplyPoll { connection, job }, FRAME_TIMEOUT)?
        {
            ResponseBody::DpiApplyStatus {
                connection: returned,
                job: id,
                outcome,
            } if returned == connection
                && id == job
                && outcome
                    .as_ref()
                    .is_none_or(|value| draft.accepts_outcome(value)) =>
            {
                Ok(outcome)
            }
            _ => self.reject("Invalid DPI Apply response"),
        }
    }
}

fn unconfirmed(message: &str) -> DpiApplyOutcome {
    DpiApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
