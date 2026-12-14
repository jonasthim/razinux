use super::{Client, FRAME_TIMEOUT, Job, ReadFailure, Reader, Session, error, poll_write_job};
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{ErrorCode, RequestBody, ResponseBody, ViperButtonApplyOutcome, ViperButtonEdit},
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(in crate::session) type Provider = Arc<
    dyn Fn(&UsbConnection, ViperButtonEdit, &AtomicBool) -> ViperButtonApplyOutcome + Send + Sync,
>;

impl Session {
    pub(in crate::session) fn start_viper_button_apply(
        &mut self,
        connection: UsbConnectionId,
        edit: ViperButtonEdit,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if self
            .viper_button_apply_job
            .as_ref()
            .is_some_and(Job::blocks_new)
        {
            return error(
                ErrorCode::Busy,
                "A Viper Mini button edit is already active",
            );
        }
        self.viper_button_apply_job = None;
        let Some(provider) = provider.cloned() else {
            return error(
                ErrorCode::Unavailable,
                "Viper Mini button editing is disabled",
            );
        };
        let frozen = inventory.freeze();
        let revision = frozen.status.revision;
        let target = match frozen.resolve_connection(connection) {
            Ok(target) if target.supports_viper_button_lab_read() => target,
            _ => {
                return error(
                    ErrorCode::Unavailable,
                    "Viper Mini Apply requires a simulated USB connection",
                );
            }
        };
        let job = Job::launch(
            "razinux-viper-button-apply",
            target,
            revision,
            move |target, stop| {
                let outcome = provider(target, edit, stop);
                if outcome.is_valid_for(edit) {
                    outcome
                } else {
                    unconfirmed("Invalid Viper Mini assignment readback from the provider")
                }
            },
        );
        match job {
            Ok(job) => {
                let id = job.id;
                self.viper_button_apply_job = Some(job);
                ResponseBody::ViperButtonApplyStarted {
                    connection,
                    job: id,
                }
            }
            Err(err) => error(ErrorCode::Unavailable, err.to_string()),
        }
    }

    pub(in crate::session) fn poll_viper_button_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_write_job(
            &mut self.viper_button_apply_job,
            connection,
            job,
            inventory,
            unconfirmed,
        )
        .map(|outcome| ResponseBody::ViperButtonApplyStatus {
            connection,
            job,
            outcome,
        })
        .unwrap_or_else(ReadFailure::response)
    }
}

impl Client {
    pub fn viper_button_apply_available(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<bool> {
        match self.request_with_budget(
            RequestBody::ViperButtonApplyCapability { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::ViperButtonApplyCapability {
                connection: returned,
                enabled,
            } if returned == connection => Ok(enabled),
            _ => self.reject("Invalid Viper Mini editing capability"),
        }
    }

    pub fn start_viper_button_apply(
        &mut self,
        connection: UsbConnectionId,
        edit: ViperButtonEdit,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::ViperButtonApplyStart { connection, edit },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::ViperButtonApplyStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid Viper Mini Apply acknowledgement"),
        }
    }

    pub fn poll_viper_button_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        edit: ViperButtonEdit,
    ) -> io::Result<Option<ViperButtonApplyOutcome>> {
        match self.request_with_budget(
            RequestBody::ViperButtonApplyPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::ViperButtonApplyStatus {
                connection: returned,
                job: id,
                outcome,
            } if returned == connection
                && id == job
                && outcome
                    .as_ref()
                    .is_none_or(|value| value.is_valid_for(edit)) =>
            {
                Ok(outcome)
            }
            _ => self.reject("Invalid Viper Mini Apply response"),
        }
    }
}

fn unconfirmed(message: &str) -> ViperButtonApplyOutcome {
    ViperButtonApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
