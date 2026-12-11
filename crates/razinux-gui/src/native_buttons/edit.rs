use super::{ButtonRead, Readout, ServiceConfig, UsbConnectionId};
use crate::{native_read::ConnectionRead, workspace_connection::check_cancel};
use razinux_core::ipc::{SideButtonApplyDraft, SideButtonApplyOutcome, SideButtonKey};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Editor {
    pub(super) draft: Option<(UsbConnectionId, SideButtonApplyDraft)>,
    pub(super) apply: ConnectionRead<SideButtonApplyOutcome>,
}

impl Editor {
    pub(super) fn clear(&mut self) {
        self.draft = None;
        self.apply.clear();
    }
}

impl ButtonRead {
    fn candidate(&self, id: UsbConnectionId) -> Option<SideButtonApplyDraft> {
        let Readout {
            observation,
            editing_enabled: true,
        } = self.assignments.result(id)?.ok()?
        else {
            return None;
        };
        SideButtonApplyDraft::from_observation(observation)
    }

    pub(crate) fn edit_value(&self, id: UsbConnectionId) -> Option<SideButtonKey> {
        let candidate = self.candidate(id)?;
        Some(
            self.editor
                .draft
                .filter(|draft| *draft == (id, candidate))
                .map_or_else(|| candidate.baseline(), |(_, draft)| draft.target()),
        )
    }

    pub(crate) fn edit_available(&self) -> bool {
        !self.pending() && !self.checking_plate() && !self.editor.apply.pending()
    }

    pub(crate) fn set_key(&mut self, id: UsbConnectionId, value: SideButtonKey) {
        if self.edit_available()
            && let Some(candidate) = self.candidate(id)
        {
            self.editor.draft = (candidate.target() == value).then_some((id, candidate));
        }
    }

    pub(crate) fn discard_edit(&mut self) {
        if !self.editor.apply.pending() {
            self.editor.draft = None;
        }
    }

    pub(crate) fn dock(&self, id: UsbConnectionId) -> Option<bool> {
        (self.editor.draft? == (id, self.candidate(id)?)).then_some(self.editor.apply.pending())
    }

    pub(crate) fn apply_edit(&mut self, id: UsbConnectionId, config: &ServiceConfig) {
        let Some((connection, request)) = self.editor.draft else {
            return;
        };
        if connection != id || !self.edit_available() || self.candidate(id) != Some(request) {
            return;
        }
        self.editor
            .apply
            .start_with(id, config, "side-button-apply", move |client, cancelled| {
                let job = client
                    .start_side_button_apply(id, &request)
                    .map_err(|error| error.to_string())?;
                let deadline = Instant::now() + Duration::from_secs(15);
                while Instant::now() < deadline {
                    check_cancel(Some(cancelled))?;
                    if let Some(outcome) = client
                        .poll_side_button_apply(id, job, &request)
                        .map_err(|error| error.to_string())?
                    {
                        return Ok(outcome);
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err("The assignment Apply did not return a result.".into())
            });
    }

    pub(crate) fn poll_apply(
        &mut self,
        current: Option<UsbConnectionId>,
        config: Option<&ServiceConfig>,
    ) -> Option<SideButtonApplyOutcome> {
        self.editor.apply.poll(current);
        let id = current?;
        let result = self.editor.apply.take_result(id)?;
        self.editor.draft = None;
        self.assignments.clear();
        let outcome =
            result.unwrap_or_else(|message| SideButtonApplyOutcome::Unconfirmed { message });
        if matches!(outcome, SideButtonApplyOutcome::Verified { .. })
            && let Some(config) = config
        {
            self.start(id, config);
        }
        Some(outcome)
    }
}
