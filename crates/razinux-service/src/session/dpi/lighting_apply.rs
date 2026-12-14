use super::{Client, FRAME_TIMEOUT, Job, ReadFailure, Reader, Session, error, poll_write_job};
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{
        BrightnessTarget, ErrorCode, LightingApplyDraft, LightingApplyOutcome, RequestBody,
        ResponseBody,
    },
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(in crate::session) type Provider = Arc<
    dyn Fn(&UsbConnection, &LightingApplyDraft, &AtomicBool) -> LightingApplyOutcome + Send + Sync,
>;

impl Session {
    pub(in crate::session) fn start_lighting_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: LightingApplyDraft,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if self
            .lighting_apply_job
            .as_ref()
            .is_some_and(Job::blocks_new)
        {
            return error(
                ErrorCode::Busy,
                "A lighting Apply is already active on this connection",
            );
        }
        self.lighting_apply_job = None;
        let Some(provider) = provider.cloned() else {
            return error(ErrorCode::Unavailable, "Native lighting Apply is disabled");
        };
        let snapshot = inventory.freeze();
        let revision = snapshot.status.revision;
        let Ok(target) = snapshot.resolve_connection(connection) else {
            return error(
                ErrorCode::Unavailable,
                "Brightness Apply connection unavailable",
            );
        };
        let Some(model) = target.lighting_apply_lab_target() else {
            return error(
                ErrorCode::Unavailable,
                "Brightness Apply requires a supported simulated wired mouse",
            );
        };
        if draft.plan(model).is_err() {
            return error(ErrorCode::InvalidRequest, "Invalid wired brightness draft");
        }
        match Job::launch(
            "razinux-lighting-apply",
            target,
            revision,
            move |target, stop| {
                let outcome = provider(target, &draft, stop);
                if draft.accepts_outcome(model, &outcome) {
                    outcome
                } else {
                    unconfirmed("Invalid lighting Apply result from the provider")
                }
            },
        ) {
            Ok(job) => {
                let id = job.id;
                self.lighting_apply_job = Some(job);
                ResponseBody::LightingApplyStarted {
                    connection,
                    job: id,
                }
            }
            Err(failure) => error(ErrorCode::Unavailable, failure.to_string()),
        }
    }

    pub(in crate::session) fn poll_lighting_apply(
        &mut self,
        connection: UsbConnectionId,
        id: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_write_job(
            &mut self.lighting_apply_job,
            connection,
            id,
            inventory,
            unconfirmed,
        )
        .map(|outcome| ResponseBody::LightingApplyStatus {
            connection,
            job: id,
            outcome,
        })
        .unwrap_or_else(ReadFailure::response)
    }
}

impl Client {
    pub fn lighting_apply_enabled(&mut self, connection: UsbConnectionId) -> io::Result<bool> {
        match self.request_with_budget(
            RequestBody::LightingApplyCapability { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::LightingApplyCapability {
                connection: returned,
                enabled,
            } if returned == connection => Ok(enabled),
            _ => self.reject("Invalid lighting Apply capability"),
        }
    }

    pub fn start_lighting_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: &LightingApplyDraft,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::LightingApplyStart {
                connection,
                draft: draft.clone(),
            },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::LightingApplyStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Unexpected lighting Apply acknowledgement"),
        }
    }

    pub fn poll_lighting_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        draft: &LightingApplyDraft,
        model: BrightnessTarget,
    ) -> io::Result<Option<LightingApplyOutcome>> {
        match self.request_with_budget(
            RequestBody::LightingApplyPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::LightingApplyStatus {
                connection: returned,
                job: id,
                outcome,
            } if returned == connection
                && id == job
                && outcome
                    .as_ref()
                    .is_none_or(|value| draft.accepts_outcome(model, value)) =>
            {
                Ok(outcome)
            }
            _ => self.reject("Invalid lighting Apply response"),
        }
    }
}

fn unconfirmed(message: &str) -> LightingApplyOutcome {
    LightingApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
