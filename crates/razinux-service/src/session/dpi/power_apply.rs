use super::{Client, FRAME_TIMEOUT, Job, ReadFailure, Reader, Session, error, poll_write_job};
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{ErrorCode, PowerApplyDraft, PowerApplyOutcome, RequestBody, ResponseBody},
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(in crate::session) type Provider =
    Arc<dyn Fn(&UsbConnection, &PowerApplyDraft, &AtomicBool) -> PowerApplyOutcome + Send + Sync>;

impl Session {
    pub(in crate::session) fn start_power_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: PowerApplyDraft,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if self.power_apply_job.as_ref().is_some_and(Job::blocks_new) {
            return error(ErrorCode::Busy, "A power setting edit is already active");
        }
        self.power_apply_job = None;
        let Some(provider) = provider.cloned() else {
            return error(ErrorCode::Unavailable, "Power editing is disabled");
        };
        if draft.plan().is_none() {
            return error(
                ErrorCode::InvalidRequest,
                "The power draft is unchanged or outside the lab range",
            );
        }
        let inventory = inventory.freeze();
        let revision = inventory.status.revision;
        let target = match inventory.resolve_connection(connection) {
            Ok(target) if target.is_naga_power_lab_connection() => target,
            _ => {
                return error(
                    ErrorCode::Unavailable,
                    "Power Apply requires the simulated wired Naga Pro connection",
                );
            }
        };
        match Job::launch(
            "razinux-power-apply",
            target,
            revision,
            move |target, stop| {
                let outcome = provider(target, &draft, stop);
                if draft.accepts_outcome(&outcome) {
                    outcome
                } else {
                    unconfirmed("Invalid power setting readback from the provider")
                }
            },
        ) {
            Ok(job) => {
                let id = job.id;
                self.power_apply_job = Some(job);
                ResponseBody::PowerApplyStarted {
                    connection,
                    job: id,
                }
            }
            Err(error) => super::error(ErrorCode::Unavailable, error.to_string()),
        }
    }

    pub(in crate::session) fn poll_power_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_write_job(
            &mut self.power_apply_job,
            connection,
            job,
            inventory,
            unconfirmed,
        )
        .map(|outcome| ResponseBody::PowerApplyStatus {
            connection,
            job,
            outcome,
        })
        .unwrap_or_else(ReadFailure::response)
    }
}

impl Client {
    pub fn power_apply_available(&mut self, connection: UsbConnectionId) -> io::Result<bool> {
        match self.request_with_budget(
            RequestBody::PowerApplyCapability { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::PowerApplyCapability {
                connection: returned,
                enabled,
            } if returned == connection => Ok(enabled),
            _ => self.reject("Invalid power editing capability"),
        }
    }

    pub fn start_power_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: &PowerApplyDraft,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::PowerApplyStart {
                connection,
                draft: *draft,
            },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::PowerApplyStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid power Apply acknowledgement"),
        }
    }

    pub fn poll_power_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        draft: &PowerApplyDraft,
    ) -> io::Result<Option<PowerApplyOutcome>> {
        match self.request_with_budget(
            RequestBody::PowerApplyPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::PowerApplyStatus {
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
            _ => self.reject("Invalid power Apply response"),
        }
    }
}

fn unconfirmed(message: &str) -> PowerApplyOutcome {
    PowerApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
