use super::{Client, FRAME_TIMEOUT, Job, Reader, Session, error};
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{
        ErrorCode, RequestBody, ResponseBody,
        keyboard_slot::{Outcome, Request},
    },
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
    time::Duration,
};

pub(in crate::session) type Provider =
    Arc<dyn Fn(&UsbConnection, &Request, &AtomicBool) -> Result<Outcome, String> + Send + Sync>;

pub(super) struct Pending {
    apply: bool,
    job: Job<Result<Outcome, String>>,
}

impl Session {
    pub(in crate::session) fn start_keyboard_slot(
        &mut self,
        connection: UsbConnectionId,
        request: Request,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if self
            .keyboard_slot_job
            .as_ref()
            .is_some_and(|pending| pending.job.blocks_new())
        {
            return error(
                ErrorCode::Busy,
                "A keyboard slot operation is already active",
            );
        }
        self.keyboard_slot_job = None;
        let Some(provider) = provider.cloned() else {
            return error(ErrorCode::Unavailable, "Keyboard slot lab is disabled");
        };
        if let Err(message) = request.selection.plan() {
            return error(ErrorCode::InvalidRequest, message);
        }
        let snapshot = inventory.freeze();
        let revision = snapshot.status.revision;
        let Ok(target) = snapshot.resolve_connection(connection) else {
            return error(
                ErrorCode::Unavailable,
                "Keyboard slot connection is unavailable",
            );
        };
        if !target.is_keyboard_slot_lab_connection() {
            return error(
                ErrorCode::Unavailable,
                "Keyboard slot lab requires the isolated USB connection",
            );
        }

        let apply = request.is_apply();
        // The slowest observed single-assignment layout requires a worker
        // Apply budget of up to 30 seconds. Leave time to collect its result.
        let lifetime = Duration::from_secs(if apply { 35 } else { 20 });
        match Job::launch_for(
            "razinux-keyboard-slot",
            target,
            revision,
            lifetime,
            move |target, stop| {
                let outcome = provider(target, &request, stop)?;
                if outcome.matches_request(&request) {
                    Ok(outcome)
                } else {
                    Err("Keyboard slot worker returned an unrelated result".into())
                }
            },
        ) {
            Ok(job) => {
                let id = job.id;
                self.keyboard_slot_job = Some(Pending { apply, job });
                ResponseBody::KeyboardSlotStarted {
                    connection,
                    job: id,
                }
            }
            Err(failure) => error(ErrorCode::Unavailable, failure.to_string()),
        }
    }

    pub(in crate::session) fn poll_keyboard_slot(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        let Some(pending) = self.keyboard_slot_job.as_mut() else {
            return error(
                ErrorCode::InvalidRequest,
                "No active keyboard slot operation",
            );
        };
        if pending.job.target.handle != connection || pending.job.id != job {
            return error(
                ErrorCode::InvalidRequest,
                "Keyboard slot operation identity does not match",
            );
        }
        let apply = pending.apply;
        let outcome = match pending.job.read_finished(inventory) {
            Ok(false) => None,
            Ok(true) => {
                let pending = self
                    .keyboard_slot_job
                    .take()
                    .expect("active slot operation");
                match pending.job.finish() {
                    Ok(Ok(outcome)) => Some(outcome),
                    Ok(Err(message)) => {
                        return operation_error(
                            connection,
                            job,
                            apply,
                            ErrorCode::Unavailable,
                            &message,
                        );
                    }
                    Err(_) => {
                        return operation_error(
                            connection,
                            job,
                            apply,
                            ErrorCode::Unavailable,
                            "Keyboard slot worker stopped unexpectedly",
                        );
                    }
                }
            }
            Err(code) => {
                let message = if code == ErrorCode::Expired {
                    "Keyboard slot operation expired before confirmation"
                } else {
                    "USB connection changed during the keyboard slot operation"
                };
                return operation_error(connection, job, apply, code, message);
            }
        };
        ResponseBody::KeyboardSlotStatus {
            connection,
            job,
            outcome,
        }
    }
}

fn operation_error(
    connection: UsbConnectionId,
    job: ProfileId,
    apply: bool,
    code: ErrorCode,
    message: &str,
) -> ResponseBody {
    let message = message.chars().take(256).collect();
    if apply {
        ResponseBody::KeyboardSlotStatus {
            connection,
            job,
            outcome: Some(Outcome::Unconfirmed { message }),
        }
    } else {
        ResponseBody::Error { code, message }
    }
}

impl Client {
    pub fn keyboard_slot_available(&mut self, connection: UsbConnectionId) -> io::Result<bool> {
        match self.request_with_budget(
            RequestBody::KeyboardSlotCapability { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::KeyboardSlotCapability {
                connection: returned,
                enabled,
            } if returned == connection => Ok(enabled),
            _ => self.reject("Invalid keyboard slot capability"),
        }
    }

    pub fn start_keyboard_slot(
        &mut self,
        connection: UsbConnectionId,
        request: &Request,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::KeyboardSlotStart {
                connection,
                request: Box::new(request.clone()),
            },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::KeyboardSlotStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid keyboard slot acknowledgement"),
        }
    }

    pub fn poll_keyboard_slot(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        request: &Request,
    ) -> io::Result<Option<Outcome>> {
        match self.request_with_budget(
            RequestBody::KeyboardSlotPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::KeyboardSlotStatus {
                connection: returned,
                job: id,
                outcome,
            } if returned == connection
                && id == job
                && outcome
                    .as_ref()
                    .is_none_or(|value| value.matches_request(request)) =>
            {
                Ok(outcome)
            }
            _ => self.reject("Invalid keyboard slot response"),
        }
    }
}
