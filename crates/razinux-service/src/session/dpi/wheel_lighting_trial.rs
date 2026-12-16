use super::{Client, FRAME_TIMEOUT, Job, ReadFailure, Reader, Session, error, poll_write_job};
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{
        ErrorCode, RequestBody, ResponseBody,
        wheel_lighting_trial::{Outcome, Request},
    },
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(in crate::session) type Provider =
    Arc<dyn Fn(&UsbConnection, &Request, &AtomicBool) -> Outcome + Send + Sync>;

impl Session {
    pub(in crate::session) fn start_wheel_lighting_trial(
        &mut self,
        connection: UsbConnectionId,
        request: Request,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if self
            .wheel_lighting_trial
            .as_ref()
            .is_some_and(Job::blocks_new)
        {
            return error(ErrorCode::Busy, "A wheel lighting operation is active");
        }
        let Some(provider) = provider.cloned() else {
            return error(
                ErrorCode::Unavailable,
                "The wheel lighting trial is unavailable",
            );
        };
        if !request.is_valid() {
            return error(ErrorCode::InvalidRequest, "Invalid wheel lighting request");
        }
        let snapshot = inventory.freeze();
        let revision = snapshot.status.revision;
        let target = match snapshot.resolve_connection(connection) {
            Ok(target) if target.is_naga_wheel_lighting_trial_connection() => target,
            _ => {
                return error(
                    ErrorCode::Unavailable,
                    "The wired wheel trial connection is unavailable",
                );
            }
        };
        match Job::launch(
            "razinux-wheel-lighting-trial",
            target,
            revision,
            move |target, stop| {
                let outcome = provider(target, &request, stop);
                if request.accepts(&outcome) {
                    outcome
                } else {
                    unconfirmed("Invalid wheel lighting result from the provider")
                }
            },
        ) {
            Ok(job) => {
                let id = job.id;
                self.wheel_lighting_trial = Some(job);
                ResponseBody::WheelLightingTrialStarted {
                    connection,
                    job: id,
                }
            }
            Err(failure) => error(ErrorCode::Unavailable, failure.to_string()),
        }
    }

    pub(in crate::session) fn poll_wheel_lighting_trial(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_write_job(
            &mut self.wheel_lighting_trial,
            connection,
            job,
            inventory,
            unconfirmed,
        )
        .map(|outcome| ResponseBody::WheelLightingTrialStatus {
            connection,
            job,
            outcome,
        })
        .unwrap_or_else(ReadFailure::response)
    }
}

impl Client {
    pub fn start_wheel_lighting_trial(
        &mut self,
        connection: UsbConnectionId,
        request: Request,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::WheelLightingTrialStart {
                connection,
                request,
            },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::WheelLightingTrialStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid wheel lighting acknowledgement"),
        }
    }

    pub fn poll_wheel_lighting_trial(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        request: &Request,
    ) -> io::Result<Option<Outcome>> {
        match self.request_with_budget(
            RequestBody::WheelLightingTrialPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::WheelLightingTrialStatus {
                connection: returned,
                job: id,
                outcome,
            } if returned == connection
                && job == id
                && outcome.as_ref().is_none_or(|value| request.accepts(value)) =>
            {
                Ok(outcome)
            }
            _ => self.reject("Invalid wheel lighting result"),
        }
    }
}

fn unconfirmed(message: &str) -> Outcome {
    Outcome::Unconfirmed {
        message: message.into(),
    }
}
