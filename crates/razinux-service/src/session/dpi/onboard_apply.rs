use super::{Client, FRAME_TIMEOUT, Job, ReadFailure, Reader, Session, error, poll_write_job};
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{ErrorCode, OnboardApplyDraft, OnboardApplyOutcome, RequestBody, ResponseBody},
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(in crate::session) type Provider = Arc<
    dyn Fn(&UsbConnection, &OnboardApplyDraft, &AtomicBool) -> OnboardApplyOutcome + Send + Sync,
>;

impl Session {
    pub(in crate::session) fn start_onboard_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: OnboardApplyDraft,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if self.onboard_apply_job.as_ref().is_some_and(Job::blocks_new) {
            return error(
                ErrorCode::Busy,
                "An on-board profile selection is already active",
            );
        }
        self.onboard_apply_job = None;
        let Some(provider) = provider.cloned() else {
            return error(
                ErrorCode::Unavailable,
                "On-board profile selection is disabled",
            );
        };
        if draft.plan().is_none() {
            return error(
                ErrorCode::InvalidRequest,
                "The active and requested profile IDs must be different and nonzero",
            );
        }
        let inventory = inventory.freeze();
        let revision = inventory.status.revision;
        let target = match inventory.resolve_connection(connection) {
            Ok(target) if target.is_naga_onboard_lab_connection() => target,
            _ => {
                return error(
                    ErrorCode::Unavailable,
                    "On-board profile selection requires the simulated wired Naga Pro connection",
                );
            }
        };
        match Job::launch(
            "razinux-onboard-profile-apply",
            target,
            revision,
            move |target, stop| {
                let outcome = provider(target, &draft, stop);
                if draft.accepts_outcome(&outcome) {
                    outcome
                } else {
                    unconfirmed("Invalid on-board profile readback from the provider")
                }
            },
        ) {
            Ok(job) => {
                let id = job.id;
                self.onboard_apply_job = Some(job);
                ResponseBody::OnboardApplyStarted {
                    connection,
                    job: id,
                }
            }
            Err(error) => super::error(ErrorCode::Unavailable, error.to_string()),
        }
    }

    pub(in crate::session) fn poll_onboard_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_write_job(
            &mut self.onboard_apply_job,
            connection,
            job,
            inventory,
            unconfirmed,
        )
        .map(|outcome| ResponseBody::OnboardApplyStatus {
            connection,
            job,
            outcome,
        })
        .unwrap_or_else(ReadFailure::response)
    }
}

impl Client {
    pub fn onboard_apply_available(&mut self, connection: UsbConnectionId) -> io::Result<bool> {
        match self.request_with_budget(
            RequestBody::OnboardApplyCapability { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::OnboardApplyCapability {
                connection: returned,
                enabled,
            } if returned == connection => Ok(enabled),
            _ => self.reject("Invalid on-board profile capability"),
        }
    }

    pub fn start_onboard_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: &OnboardApplyDraft,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::OnboardApplyStart {
                connection,
                draft: *draft,
            },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::OnboardApplyStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid on-board profile selection acknowledgement"),
        }
    }

    pub fn poll_onboard_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        draft: &OnboardApplyDraft,
    ) -> io::Result<Option<OnboardApplyOutcome>> {
        match self.request_with_budget(
            RequestBody::OnboardApplyPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::OnboardApplyStatus {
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
            _ => self.reject("Invalid on-board profile selection response"),
        }
    }
}

fn unconfirmed(message: &str) -> OnboardApplyOutcome {
    OnboardApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
