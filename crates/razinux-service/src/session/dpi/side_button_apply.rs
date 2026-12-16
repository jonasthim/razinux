use super::{Client, FRAME_TIMEOUT, Job, ReadFailure, Reader, Session, error, poll_write_job};
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{
        ErrorCode, RequestBody, ResponseBody, SideButtonApplyDraft, SideButtonApplyOutcome,
        SideButtonApplyScope,
    },
};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool},
};

pub(in crate::session) type Provider = Arc<
    dyn Fn(&UsbConnection, &SideButtonApplyDraft, &AtomicBool) -> SideButtonApplyOutcome
        + Send
        + Sync,
>;

impl Session {
    pub(in crate::session) fn start_side_button_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: SideButtonApplyDraft,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if self
            .side_button_apply_job
            .as_ref()
            .is_some_and(Job::blocks_new)
        {
            return error(
                ErrorCode::Busy,
                "A side-button assignment edit is already active",
            );
        }
        self.side_button_apply_job = None;
        let Some(provider) = provider.cloned() else {
            return error(ErrorCode::Unavailable, "Side-button editing is disabled");
        };
        if draft.plan().is_none() {
            return error(
                ErrorCode::InvalidRequest,
                "Invalid side-button assignment draft",
            );
        }
        let inventory = inventory.freeze();
        let revision = inventory.status.revision;
        let target = match inventory.resolve_connection(connection) {
            Ok(target) => target,
            Err(_) => {
                return error(
                    ErrorCode::Unavailable,
                    "The wired Naga Pro connection is unavailable",
                );
            }
        };
        let scope = SideButtonApplyScope::for_connection(&target);
        if scope == SideButtonApplyScope::ReadOnly {
            return error(
                ErrorCode::Unavailable,
                "Side-button Apply is unavailable for this connection",
            );
        }
        if !scope.permits(draft) {
            return error(
                ErrorCode::InvalidRequest,
                "This assignment is outside the wired trial",
            );
        }
        match Job::launch(
            "razinux-side-button-apply",
            target,
            revision,
            move |target, stop| {
                let outcome = provider(target, &draft, stop);
                if draft.accepts_outcome(&outcome) {
                    outcome
                } else {
                    unconfirmed("Invalid side-button assignment readback from the provider")
                }
            },
        ) {
            Ok(job) => {
                let id = job.id;
                self.side_button_apply_job = Some(job);
                ResponseBody::SideButtonApplyStarted {
                    connection,
                    job: id,
                }
            }
            Err(error) => super::error(ErrorCode::Unavailable, error.to_string()),
        }
    }

    pub(in crate::session) fn poll_side_button_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        poll_write_job(
            &mut self.side_button_apply_job,
            connection,
            job,
            inventory,
            unconfirmed,
        )
        .map(|outcome| ResponseBody::SideButtonApplyStatus {
            connection,
            job,
            outcome,
        })
        .unwrap_or_else(ReadFailure::response)
    }
}

impl Client {
    pub fn side_button_apply_scope(
        &mut self,
        connection: UsbConnectionId,
    ) -> io::Result<SideButtonApplyScope> {
        match self.request_with_budget(
            RequestBody::SideButtonApplyCapability { connection },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::SideButtonApplyCapability {
                connection: returned,
                scope,
            } if returned == connection => Ok(scope),
            _ => self.reject("Invalid side-button editing capability"),
        }
    }

    pub fn start_side_button_apply(
        &mut self,
        connection: UsbConnectionId,
        draft: &SideButtonApplyDraft,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::SideButtonApplyStart {
                connection,
                draft: *draft,
            },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::SideButtonApplyStarted {
                connection: returned,
                job,
            } if returned == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Invalid side-button Apply acknowledgement"),
        }
    }

    pub fn poll_side_button_apply(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
        draft: &SideButtonApplyDraft,
    ) -> io::Result<Option<SideButtonApplyOutcome>> {
        match self.request_with_budget(
            RequestBody::SideButtonApplyPoll { connection, job },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::SideButtonApplyStatus {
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
            _ => self.reject("Invalid side-button Apply response"),
        }
    }
}

fn unconfirmed(message: &str) -> SideButtonApplyOutcome {
    SideButtonApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
