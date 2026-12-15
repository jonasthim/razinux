use super::{
    Client, FRAME_TIMEOUT, Job, ReadFailure, Reader, Session, active_write_job, error,
    poll_write_job,
};
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{ErrorCode, LightingPreviewEffect, LightingPreviewOutcome, RequestBody, ResponseBody},
};
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub(in crate::session) type Provider = Arc<
    dyn Fn(&UsbConnection, LightingPreviewEffect, &AtomicBool) -> LightingPreviewOutcome
        + Send
        + Sync,
>;

impl Session {
    pub(in crate::session) fn start_lighting_preview(
        &mut self,
        connection: UsbConnectionId,
        effect: LightingPreviewEffect,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if self
            .lighting_preview_job
            .as_ref()
            .is_some_and(Job::blocks_new)
        {
            return error(ErrorCode::Busy, "A lighting preview is already active");
        }
        self.lighting_preview_job = None;
        let Some(provider) = provider.cloned() else {
            return error(ErrorCode::Unavailable, "Lighting preview is disabled");
        };
        let snapshot = inventory.freeze();
        let revision = snapshot.status.revision;
        let Ok(target) = snapshot.resolve_connection(connection) else {
            return error(ErrorCode::Unavailable, "USB connection is unavailable");
        };
        if !target.is_naga_lighting_lab_connection() {
            return error(
                ErrorCode::Unavailable,
                "Lighting preview requires the simulated wired Naga Pro",
            );
        }
        match Job::launch_for(
            "razinux-lighting-preview",
            target,
            revision,
            effect.result_lifetime(),
            move |target, stop| {
                let outcome = provider(target, effect, stop);
                if outcome.is_valid() {
                    outcome
                } else {
                    unconfirmed("Invalid lighting preview provider result")
                }
            },
        ) {
            Ok(job) => {
                let id = job.id;
                self.lighting_preview_job = Some(job);
                ResponseBody::LightingPreviewStarted {
                    connection,
                    job: id,
                }
            }
            Err(failure) => error(ErrorCode::Unavailable, failure.to_string()),
        }
    }

    pub(in crate::session) fn poll_lighting_preview(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_write_job(
            &mut self.lighting_preview_job,
            connection,
            job,
            inventory,
            unconfirmed,
        )
        .map(|outcome| ResponseBody::LightingPreviewStatus {
            connection,
            job,
            outcome,
        })
        .unwrap_or_else(ReadFailure::response)
    }

    pub(in crate::session) fn stop_lighting_preview(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        match active_write_job(&mut self.lighting_preview_job, connection, job) {
            Ok(active) => active.cancel.store(true, Ordering::Release),
            Err(error) => return error.response(),
        }
        self.poll_lighting_preview(connection, job, inventory)
    }
}

impl Client {
    pub fn lighting_preview_enabled(&mut self, connection: UsbConnectionId) -> io::Result<bool> {
        match self.request_with_budget(
            RequestBody::LightingPreviewCapability { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::LightingPreviewCapability {
                connection: returned,
                enabled,
            } if returned == connection => Ok(enabled),
            _ => self.reject("Invalid lighting preview capability"),
        }
    }

    pub fn start_lighting_preview(
        &mut self,
        connection: UsbConnectionId,
        colour: [u8; 3],
    ) -> io::Result<ProfileId> {
        self.start_lighting_effect_preview(connection, LightingPreviewEffect::Static { colour })
    }

    pub fn start_lighting_effect_preview(
        &mut self,
        connection: UsbConnectionId,
        effect: LightingPreviewEffect,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::LightingPreviewStart { connection, effect },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::LightingPreviewStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Unexpected lighting preview acknowledgement"),
        }
    }

    pub fn poll_lighting_preview(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<LightingPreviewOutcome>> {
        self.lighting_preview_status(
            RequestBody::LightingPreviewPoll { connection, job },
            connection,
            job,
        )
    }

    pub fn stop_lighting_preview(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<LightingPreviewOutcome>> {
        self.lighting_preview_status(
            RequestBody::LightingPreviewStop { connection, job },
            connection,
            job,
        )
    }

    fn lighting_preview_status(
        &mut self,
        request: RequestBody,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<LightingPreviewOutcome>> {
        match self.request_with_budget(request, FRAME_TIMEOUT)? {
            ResponseBody::LightingPreviewStatus {
                connection: returned,
                job: id,
                outcome,
            } if returned == connection
                && id == job
                && outcome
                    .as_ref()
                    .is_none_or(LightingPreviewOutcome::is_valid) =>
            {
                Ok(outcome)
            }
            _ => self.reject("Invalid lighting preview response"),
        }
    }
}

fn unconfirmed(message: &str) -> LightingPreviewOutcome {
    LightingPreviewOutcome::Unconfirmed {
        message: message.into(),
    }
}
