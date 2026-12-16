use super::{Client, FRAME_TIMEOUT, Job, ReadFailure, Reader, Session, error, poll_write_job};
use razinux_core::{
    ProfileId,
    device::Range,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{DpiApplyDraft, DpiApplyOutcome, ErrorCode, RequestBody, ResponseBody},
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(super) type ResultData = DpiApplyOutcome;
pub(in crate::session) type Provider =
    Arc<dyn Fn(&UsbConnection, &DpiApplyDraft, &AtomicBool) -> DpiApplyOutcome + Send + Sync>;

pub(in crate::session) fn apply_range(target: &UsbConnection) -> Option<Range> {
    #[cfg(feature = "naga-dpi-wired-trial")]
    if target.is_naga_dpi_wired_trial_connection() {
        return Some(DpiApplyDraft::WIRED_TRIAL_RANGE);
    }
    #[cfg(feature = "naga-dpi-write-lab")]
    if target.is_naga_dpi_lab_connection() {
        return Some(DpiApplyDraft::LAB_RANGE);
    }
    #[cfg(feature = "viper-dpi-write-lab")]
    if target.is_viper_dpi_lab_connection() {
        return Some(DpiApplyDraft::VIPER_RANGE);
    }
    None
}

fn validates_target(draft: &DpiApplyDraft, target: &UsbConnection) -> bool {
    #[cfg(feature = "naga-dpi-wired-trial")]
    if target.is_naga_dpi_wired_trial_connection() {
        return draft.wired_trial_plan().is_ok();
    }
    #[cfg(feature = "viper-dpi-write-lab")]
    if target.is_viper_dpi_lab_connection() {
        return draft.viper_plan().is_ok();
    }
    #[cfg(feature = "naga-dpi-write-lab")]
    if target.supports_naga_wired_identity_read() {
        return draft.plan().is_ok();
    }
    false
}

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
        if draft.validate().is_err() {
            return error(ErrorCode::InvalidRequest, "Invalid DPI draft");
        }
        let snapshot = inventory.freeze();
        let revision = snapshot.status.revision;
        let target = match snapshot.resolve_connection(connection) {
            Ok(target) if validates_target(&draft, &target) => target,
            _ => {
                return error(
                    ErrorCode::Unavailable,
                    "DPI Apply is unavailable for this draft and connection",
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
            } if returned == connection && range.is_none_or(known_apply_range) => Ok(range),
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

fn known_apply_range(range: Range) -> bool {
    #[cfg(feature = "naga-dpi-wired-trial")]
    if range == DpiApplyDraft::WIRED_TRIAL_RANGE {
        return true;
    }
    #[cfg(feature = "viper-dpi-write-lab")]
    if range == DpiApplyDraft::VIPER_RANGE {
        return true;
    }
    cfg!(feature = "naga-dpi-write-lab") && range == DpiApplyDraft::LAB_RANGE
}

fn unconfirmed(message: &str) -> DpiApplyOutcome {
    DpiApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
