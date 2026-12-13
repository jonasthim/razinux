use super::{ButtonRead, Readout, ServiceConfig, UsbConnectionId};
use crate::{native_read::ConnectionRead, workspace_connection::check_cancel};
use razinux_core::{
    device::NagaIdentityKey,
    ipc::{
        AssignmentLayer, NagaButton, SideButtonApplyDraft, SideButtonApplyOutcome,
        SideButtonAssignment, SideButtonKey,
    },
    workspace::{
        MouseBindingInput, MouseButtonLayer, MouseKeyBinding, MouseSideplate, SavedProfile,
    },
};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Editor {
    pub(super) draft: Option<(UsbConnectionId, SideButtonApplyDraft)>,
    pub(super) apply: ConnectionRead<SideButtonApplyOutcome>,
    apply_saved_key: bool,
    pub(super) keyboard: Option<KeyboardEdit>,
}

pub(crate) struct KeyboardEdit {
    connection: UsbConnectionId,
    button: NagaButton,
    layer: AssignmentLayer,
    pub(crate) key: SideButtonKey,
    pub(crate) modifier_mask: u8,
}

impl Editor {
    pub(super) fn clear(&mut self) {
        self.draft = None;
        self.apply.clear();
        self.apply_saved_key = false;
        self.keyboard = None;
    }
}

fn profile_input(
    button: NagaButton,
    layer: AssignmentLayer,
) -> Option<(MouseBindingInput, MouseButtonLayer)> {
    let input = [
        (MouseSideplate::SixButtons, &NagaButton::SIX_KEY_SIDE[..]),
        (
            MouseSideplate::TwelveButtons,
            &NagaButton::TWELVE_KEY_SIDE[..],
        ),
    ]
    .into_iter()
    .find_map(|(plate, buttons)| {
        let index = buttons.iter().position(|candidate| *candidate == button)?;
        Some(MouseBindingInput::Side {
            plate,
            position: u8::try_from(index + 1).ok()?,
        })
    })?;
    let layer = match layer {
        AssignmentLayer::Normal => MouseButtonLayer::Base,
        AssignmentLayer::Hypershift => MouseButtonLayer::Second,
    };
    Some((input, layer))
}

impl ButtonRead {
    pub(crate) fn saved_key(
        &self,
        id: UsbConnectionId,
        profile: &SavedProfile,
    ) -> Option<SideButtonKey> {
        let edit = self
            .editor
            .keyboard
            .as_ref()
            .filter(|edit| edit.connection == id)?;
        let identity = *self.wired_identity.result(id)?.ok()?;
        let entry = profile.bound_naga_entry(identity)?;
        let (input, layer) = profile_input(edit.button, edit.layer)?;
        let binding = profile.mouse_keys.get(&entry)?.iter().find(|binding| {
            binding.input == input && binding.layer == layer && binding.modifiers.is_empty()
        })?;
        SideButtonKey::ALL
            .into_iter()
            .find(|key| *key as u8 == binding.hid_usage)
    }

    fn baseline_assignment(
        &self,
        id: UsbConnectionId,
        button: NagaButton,
        layer: AssignmentLayer,
    ) -> Option<SideButtonAssignment> {
        let Readout {
            observation,
            editing_enabled: true,
        } = self.assignments.result(id)?.ok()?
        else {
            return None;
        };
        SideButtonApplyDraft::observed_assignment(observation, button, layer)
    }

    pub(crate) fn edit_value(
        &self,
        id: UsbConnectionId,
        button: NagaButton,
        layer: AssignmentLayer,
    ) -> Option<SideButtonAssignment> {
        let baseline = self.baseline_assignment(id, button, layer)?;
        Some(
            self.editor
                .draft
                .filter(|(connection, draft)| {
                    *connection == id
                        && draft.button == button
                        && draft.layer == layer
                        && draft.baseline == baseline
                })
                .map_or(baseline, |(_, draft)| draft.target),
        )
    }

    pub(crate) fn can_edit_button(
        &self,
        id: UsbConnectionId,
        button: NagaButton,
        layer: AssignmentLayer,
    ) -> bool {
        self.edit_available()
            && self.editor.draft.is_none_or(|(connection, draft)| {
                connection == id && draft.button == button && draft.layer == layer
            })
    }

    pub(crate) fn edit_available(&self) -> bool {
        !self.pending()
            && !self.checking_plate()
            && !self.editor.apply.pending()
            && self.editor.keyboard.is_none()
    }

    pub(crate) fn open_keyboard_editor(
        &mut self,
        id: UsbConnectionId,
        button: NagaButton,
        layer: AssignmentLayer,
    ) {
        if !self.can_edit_button(id, button, layer) {
            return;
        }
        let Some(current) = self.edit_value(id, button, layer) else {
            return;
        };
        let (key, modifier_mask) = match current {
            SideButtonAssignment::Key(key) => (key, 0),
            SideButtonAssignment::Chord { key, modifiers } => (key, modifiers.get()),
            _ => (SideButtonKey::A, 0),
        };
        self.editor.keyboard = Some(KeyboardEdit {
            connection: id,
            button,
            layer,
            key,
            modifier_mask,
        });
    }

    pub(crate) fn keyboard_editor(&mut self, id: UsbConnectionId) -> Option<&mut KeyboardEdit> {
        self.editor
            .keyboard
            .as_mut()
            .filter(|edit| edit.connection == id)
    }

    pub(crate) fn finish_keyboard_editor(&mut self, id: UsbConnectionId, accepted: bool) {
        if let Some(edit) = self.editor.keyboard.take()
            && edit.connection == id
            && accepted
        {
            self.set_assignment(
                id,
                edit.button,
                edit.layer,
                SideButtonAssignment::keyboard(edit.key, edit.modifier_mask),
            );
        }
    }

    pub(crate) fn set_assignment(
        &mut self,
        id: UsbConnectionId,
        button: NagaButton,
        layer: AssignmentLayer,
        target: SideButtonAssignment,
    ) {
        if self.can_edit_button(id, button, layer)
            && let Some(baseline) = self.baseline_assignment(id, button, layer)
        {
            let draft = SideButtonApplyDraft {
                button,
                layer,
                baseline,
                target,
            };
            self.editor.draft = draft.plan().map(|_| (id, draft));
        }
    }

    pub(crate) fn discard_edit(&mut self) {
        if !self.editor.apply.pending() {
            self.editor.draft = None;
        }
    }

    pub(crate) fn dock(&self, id: UsbConnectionId) -> Option<bool> {
        self.current_draft(id)?;
        Some(self.editor.apply.pending())
    }

    fn current_draft(&self, id: UsbConnectionId) -> Option<SideButtonApplyDraft> {
        let (connection, draft) = self.editor.draft?;
        (connection == id
            && self.baseline_assignment(id, draft.button, draft.layer)? == draft.baseline)
            .then_some(draft)
    }

    pub(crate) fn draft_profile_key(
        &self,
        id: UsbConnectionId,
        profile: &SavedProfile,
    ) -> Option<(NagaIdentityKey, MouseKeyBinding, SideButtonApplyDraft)> {
        let draft = self.current_draft(id)?;
        let SideButtonAssignment::Key(key) = draft.target else {
            return None;
        };
        let identity = *self.wired_identity.result(id)?.ok()?;
        profile.bound_naga_entry(identity)?;
        let (input, layer) = profile_input(draft.button, draft.layer)?;
        Some((
            identity,
            MouseKeyBinding {
                input,
                layer,
                hid_usage: key as u8,
                modifiers: Vec::new(),
            },
            draft,
        ))
    }

    pub(crate) fn apply_edit(
        &mut self,
        id: UsbConnectionId,
        config: &ServiceConfig,
        committed: Option<SideButtonApplyDraft>,
    ) -> bool {
        let Some(request) = self.current_draft(id) else {
            return false;
        };
        if !self.edit_available() || committed.is_some_and(|draft| draft != request) {
            return false;
        }
        self.editor.apply_saved_key = committed.is_some();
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
        true
    }

    pub(crate) fn poll_apply(
        &mut self,
        current: Option<UsbConnectionId>,
        config: Option<&ServiceConfig>,
    ) -> Option<(SideButtonApplyOutcome, bool)> {
        self.editor.apply.poll(current);
        let id = current?;
        let result = self.editor.apply.take_result(id)?;
        let saved = std::mem::take(&mut self.editor.apply_saved_key);
        self.editor.draft = None;
        self.assignments.clear();
        let outcome =
            result.unwrap_or_else(|message| SideButtonApplyOutcome::Unconfirmed { message });
        if matches!(outcome, SideButtonApplyOutcome::Verified { .. })
            && let Some(config) = config
        {
            self.start(id, config);
        }
        Some((outcome, saved))
    }
}
