use crate::{native_read::ConnectionRead, workspace_connection::ServiceConfig};
use razinux_core::{
    inventory::UsbConnectionId,
    ipc::{NagaOnboardObservation, OnboardApplyDraft, OnboardApplyOutcome},
};
use std::{
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(crate) struct Selection {
    capability: ConnectionRead<bool>,
    draft: Option<(UsbConnectionId, OnboardApplyDraft)>,
    apply: ConnectionRead<OnboardApplyOutcome>,
    applying_to: Option<UsbConnectionId>,
}

impl Selection {
    pub fn update_scope(
        &mut self,
        current: Option<UsbConnectionId>,
        config: Option<&ServiceConfig>,
    ) {
        self.capability.poll(current);
        if let Some(handle) = current
            && let Some(config) = config
            && self.capability.result(handle).is_none()
            && !self.capability.pending()
        {
            self.capability.start_with(
                handle,
                config,
                "onboard-profile-capability",
                move |client, _| {
                    client
                        .onboard_apply_available(handle)
                        .map_err(|error| error.to_string())
                },
            );
        }
        if self
            .draft
            .is_some_and(|(handle, _)| Some(handle) != current)
            && !self.applying()
        {
            self.discard();
        }
    }

    pub fn draft(&self, handle: UsbConnectionId) -> Option<OnboardApplyDraft> {
        self.draft
            .filter(|(current, _)| *current == handle)
            .map(|(_, draft)| draft)
    }

    pub fn available(&self, handle: UsbConnectionId) -> bool {
        matches!(self.capability.result(handle), Some(Ok(true)))
    }

    pub fn pending(&self) -> bool {
        self.capability.pending() || self.applying()
    }

    pub fn applying(&self) -> bool {
        self.applying_to.is_some()
    }

    pub fn stage(
        &mut self,
        handle: UsbConnectionId,
        observation: &NagaOnboardObservation,
        target: u8,
    ) {
        if self.applying() || !self.available(handle) {
            return;
        }
        let draft = OnboardApplyDraft {
            baseline: observation.active_id,
            target,
        };
        self.draft = (draft.plan().is_some()
            && observation
                .occupied_ids()
                .is_some_and(|ids| ids.contains(&target)))
        .then_some((handle, draft));
    }

    pub fn discard(&mut self) {
        if !self.applying() {
            self.draft = None;
        }
    }

    pub fn apply(
        &mut self,
        handle: UsbConnectionId,
        observation: &NagaOnboardObservation,
        config: &ServiceConfig,
    ) {
        let Some(draft) = self.draft(handle).filter(|draft| {
            draft.baseline == observation.active_id
                && observation
                    .occupied_ids()
                    .is_some_and(|ids| ids.contains(&draft.target))
        }) else {
            return;
        };
        if self.applying() || !self.available(handle) {
            return;
        }
        self.applying_to = Some(handle);
        self.apply.start_with(
            handle,
            config,
            "onboard-profile-apply",
            move |client, cancel| {
                let job = client
                    .start_onboard_apply(handle, &draft)
                    .map_err(|error| error.to_string())?;
                let deadline = Instant::now() + Duration::from_secs(10);
                while Instant::now() < deadline && !cancel.load(Ordering::Acquire) {
                    if let Some(outcome) = client
                        .poll_onboard_apply(handle, job, &draft)
                        .map_err(|error| error.to_string())?
                    {
                        return Ok(outcome);
                    }
                    thread::sleep(Duration::from_millis(100));
                }
                Err("On-board profile selection did not finish in time".into())
            },
        );
    }

    pub fn poll(&mut self) -> Option<(UsbConnectionId, OnboardApplyOutcome)> {
        let handle = self.applying_to?;
        self.apply.poll(Some(handle));
        let result = self.apply.take_result(handle)?;
        self.applying_to = None;
        self.draft = None;
        Some((
            handle,
            result.unwrap_or_else(|message| OnboardApplyOutcome::Unconfirmed { message }),
        ))
    }
}
