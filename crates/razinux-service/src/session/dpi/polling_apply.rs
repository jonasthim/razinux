use super::{Client, FRAME_TIMEOUT, Job, ReadFailure, Reader, Session, error, poll_write_job};
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{
        ErrorCode, PollingApplyDraft, PollingApplyOutcome, PollingRate, RequestBody, ResponseBody,
    },
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(in crate::session) type Provider = Arc<
    dyn Fn(&UsbConnection, &PollingApplyDraft, &AtomicBool) -> PollingApplyOutcome + Send + Sync,
>;

impl Session {
    pub(in crate::session) fn start_polling_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: PollingApplyDraft,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if self.polling_apply_job.as_ref().is_some_and(Job::blocks_new) {
            return error(ErrorCode::Busy, "A polling-rate edit is already active");
        }
        self.polling_apply_job = None;
        let Some(provider) = provider.cloned() else {
            return error(ErrorCode::Unavailable, "Polling-rate editing is disabled");
        };
        if draft.plan().is_none() {
            return error(ErrorCode::InvalidRequest, "The polling rate is unchanged");
        }
        let inventory = inventory.freeze();
        let revision = inventory.status.revision;
        let target = match inventory.resolve_connection(connection) {
            Ok(target) if target.is_naga_polling_lab_connection() => target,
            _ => {
                return error(
                    ErrorCode::Unavailable,
                    "Polling Apply requires the simulated wired Naga Pro connection",
                );
            }
        };
        match Job::launch(
            "razinux-polling-apply",
            target,
            revision,
            move |target, stop| {
                let outcome = provider(target, &draft, stop);
                if draft.accepts_outcome(&outcome) {
                    outcome
                } else {
                    unconfirmed("Invalid polling-rate readback from the provider")
                }
            },
        ) {
            Ok(job) => {
                let id = job.id;
                self.polling_apply_job = Some(job);
                ResponseBody::PollingApplyStarted {
                    connection,
                    job: id,
                }
            }
            Err(error) => super::error(ErrorCode::Unavailable, error.to_string()),
        }
    }

    pub(in crate::session) fn poll_polling_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_write_job(
            &mut self.polling_apply_job,
            connection,
            job,
            inventory,
            unconfirmed,
        )
        .map(|outcome| ResponseBody::PollingApplyStatus {
            connection,
            job,
            outcome,
        })
        .unwrap_or_else(ReadFailure::response)
    }
}

impl Client {
    pub fn polling_apply_rates(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<Option<[PollingRate; 3]>> {
        match self.request_with_budget(
            RequestBody::PollingApplyCapability { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::PollingApplyCapability {
                connection: returned,
                rates,
            } if returned == connection
                && rates.is_none_or(|rates| rates == PollingApplyDraft::LAB_RATES) =>
            {
                Ok(rates)
            }
            _ => self.reject("Invalid polling-rate capability"),
        }
    }

    pub fn start_polling_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: &PollingApplyDraft,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::PollingApplyStart {
                connection,
                draft: *draft,
            },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::PollingApplyStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid polling Apply acknowledgement"),
        }
    }

    pub fn poll_polling_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        draft: &PollingApplyDraft,
    ) -> io::Result<Option<PollingApplyOutcome>> {
        match self.request_with_budget(
            RequestBody::PollingApplyPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::PollingApplyStatus {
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
            _ => self.reject("Invalid polling Apply response"),
        }
    }
}

fn unconfirmed(message: &str) -> PollingApplyOutcome {
    PollingApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
