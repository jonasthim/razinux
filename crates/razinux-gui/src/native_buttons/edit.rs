use super::{ButtonRead, Readout, ServiceConfig, UsbConnectionId};
use crate::{native_read::ConnectionRead, workspace_connection::check_cancel};
use razinux_core::{
    ProfileId,
    device::NagaIdentityKey,
    ipc::{
        AssignmentLayer, NagaButton, SideButtonApplyDraft, SideButtonApplyOutcome,
        SideButtonApplyScope, SideButtonAssignment, SideButtonClick, SideButtonKey,
    },
    workspace::{
        MouseBindingInput, MouseButtonLayer, MouseKeyBinding, MouseSideplate, SavedProfile,
    },
};
use std::{
    num::NonZeroU8,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct Editor {
    pub(super) draft: Option<(UsbConnectionId, SideButtonApplyDraft)>,
    pub(super) apply: ConnectionRead<SideButtonApplyOutcome>,
    attempt: Option<(ApplyOrigin, SideButtonApplyDraft)>,
    trial: Option<TrialKey>,
    pub(super) keyboard: Option<KeyboardEdit>,
    pub(super) repeat_click: Option<RepeatClickEdit>,
}

#[derive(Clone, Copy)]
pub(crate) enum ApplyOrigin {
    Trial(Option<ProfileId>),
    Saved(SideButtonApplyDraft),
    Discard,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonDock {
    Draft,
    Applying,
    Trial(Option<ProfileId>),
}

#[derive(Clone, Copy)]
struct TrialKey {
    connection: UsbConnectionId,
    profile: Option<ProfileId>,
    draft: SideButtonApplyDraft,
}

pub(crate) struct KeyboardEdit {
    connection: UsbConnectionId,
    button: NagaButton,
    layer: AssignmentLayer,
    pub(crate) key: SideButtonKey,
    pub(crate) modifier_mask: u8,
}

pub(crate) struct RepeatClickEdit {
    connection: UsbConnectionId,
    button: NagaButton,
    layer: AssignmentLayer,
    pub(crate) click: SideButtonClick,
    pub(crate) per_second: NonZeroU8,
}

impl Editor {
    pub(super) fn clear(&mut self) {
        self.draft = None;
        self.apply.clear();
        self.attempt = None;
        self.trial = None;
        self.keyboard = None;
        self.repeat_click = None;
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

    fn apply_scope(&self, id: UsbConnectionId) -> SideButtonApplyScope {
        self.assignments
            .result(id)
            .and_then(Result::ok)
            .map(|read| read.apply_scope)
            .unwrap_or_default()
    }

    pub(crate) fn is_wired_trial(&self, id: UsbConnectionId) -> bool {
        self.apply_scope(id) == SideButtonApplyScope::WiredTrial
    }

    pub(super) fn wired_trial_awaits_restore(&self) -> bool {
        self.editor
            .trial
            .is_some_and(|trial| self.is_wired_trial(trial.connection))
    }

    fn baseline_assignment(
        &self,
        id: UsbConnectionId,
        button: NagaButton,
        layer: AssignmentLayer,
    ) -> Option<SideButtonAssignment> {
        let Readout {
            observation,
            apply_scope,
        } = self.assignments.result(id)?.ok()?;
        apply_scope.observed_assignment(observation, button, layer)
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

    pub(crate) fn uses_shared_button_banks(&self, id: UsbConnectionId, button: NagaButton) -> bool {
        (button == NagaButton::Side6 || self.is_wired_trial(id))
            && self
                .result(id)
                .and_then(Result::ok)
                .is_some_and(|observation| {
                    observation.verified_shared_wired_reports(button).is_some()
                })
    }

    pub(crate) fn supports_target(
        &self,
        id: UsbConnectionId,
        button: NagaButton,
        layer: AssignmentLayer,
        target: SideButtonAssignment,
    ) -> bool {
        let Some(baseline) = self.baseline_assignment(id, button, layer) else {
            return false;
        };
        if baseline == target {
            return true;
        }
        let draft = SideButtonApplyDraft {
            button,
            layer,
            baseline,
            target,
        };
        self.apply_scope(id).permits(draft)
            && (self.is_wired_trial(id)
                || !self.uses_shared_button_banks(id, button)
                || draft
                    .plan()
                    .is_some_and(|plan| plan.supports_shared_bank_transition()))
    }

    pub(crate) fn can_edit_button(
        &self,
        id: UsbConnectionId,
        button: NagaButton,
        layer: AssignmentLayer,
    ) -> bool {
        self.edit_available()
            && self.editor.trial.is_none()
            && self.editor.draft.is_none_or(|(connection, draft)| {
                connection == id && draft.button == button && draft.layer == layer
            })
    }

    pub(crate) fn edit_available(&self) -> bool {
        !self.pending()
            && !self.checking_plate()
            && !self.editor.apply.pending()
            && self.editor.keyboard.is_none()
            && self.editor.repeat_click.is_none()
    }

    pub(crate) fn pending_key_identity(&self, id: UsbConnectionId) -> bool {
        self.apply_scope(id) == SideButtonApplyScope::UsbLab
            && self.wired_identity.pending()
            && self
                .current_draft(id)
                .is_some_and(|draft| matches!(draft.target, SideButtonAssignment::Key(_)))
    }

    pub(crate) fn open_keyboard_editor(
        &mut self,
        id: UsbConnectionId,
        button: NagaButton,
        layer: AssignmentLayer,
    ) {
        if !self.can_edit_button(id, button, layer) || self.uses_shared_button_banks(id, button) {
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

    pub(crate) fn open_repeat_click_editor(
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
        let click = current.click().unwrap_or(SideButtonClick::Right);
        let per_second = match current {
            SideButtonAssignment::RepeatClick { per_second, .. } => per_second,
            _ => SideButtonAssignment::DEFAULT_REPEAT_RATE,
        };
        if self.supports_target(
            id,
            button,
            layer,
            SideButtonAssignment::RepeatClick { click, per_second },
        ) {
            self.editor.repeat_click = Some(RepeatClickEdit {
                connection: id,
                button,
                layer,
                click,
                per_second,
            });
        }
    }

    pub(crate) fn repeat_click_editor(
        &mut self,
        id: UsbConnectionId,
    ) -> Option<&mut RepeatClickEdit> {
        self.editor
            .repeat_click
            .as_mut()
            .filter(|edit| edit.connection == id)
    }

    pub(crate) fn finish_repeat_click_editor(&mut self, id: UsbConnectionId, accepted: bool) {
        if let Some(edit) = self.editor.repeat_click.take()
            && edit.connection == id
            && accepted
        {
            self.set_assignment(
                id,
                edit.button,
                edit.layer,
                SideButtonAssignment::RepeatClick {
                    click: edit.click,
                    per_second: edit.per_second,
                },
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
            && self.supports_target(id, button, layer, target)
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

    pub(crate) fn dock(&self, id: UsbConnectionId) -> Option<ButtonDock> {
        if self.editor.apply.pending() {
            return Some(ButtonDock::Applying);
        }
        if let Some(trial) = self.current_trial(id) {
            return Some(ButtonDock::Trial(trial.profile));
        }
        self.current_draft(id).map(|_| ButtonDock::Draft)
    }

    fn current_draft(&self, id: UsbConnectionId) -> Option<SideButtonApplyDraft> {
        let (connection, draft) = self.editor.draft?;
        (connection == id
            && self.supports_target(id, draft.button, draft.layer, draft.target)
            && self.baseline_assignment(id, draft.button, draft.layer)? == draft.baseline)
            .then_some(draft)
    }

    fn current_trial(&self, id: UsbConnectionId) -> Option<TrialKey> {
        let trial = self.editor.trial?;
        (trial.connection == id
            && self.supports_target(
                id,
                trial.draft.button,
                trial.draft.layer,
                trial.draft.baseline,
            )
            && self.baseline_assignment(id, trial.draft.button, trial.draft.layer)?
                == trial.draft.target)
            .then_some(trial)
    }

    pub(super) fn discard_stale_trial(&mut self) {
        if let Some(trial) = self.editor.trial
            && self.current_trial(trial.connection).is_none()
        {
            self.editor.trial = None;
        }
    }

    pub(crate) fn acknowledge_trial(&mut self, id: UsbConnectionId, draft: SideButtonApplyDraft) {
        if self
            .editor
            .trial
            .is_some_and(|trial| trial.connection == id && trial.draft == draft)
        {
            self.editor.trial = None;
        }
    }

    pub(crate) fn profile_key(
        &self,
        id: UsbConnectionId,
        profile: &SavedProfile,
    ) -> Option<(NagaIdentityKey, MouseKeyBinding, SideButtonApplyDraft)> {
        if self.apply_scope(id) != SideButtonApplyScope::UsbLab {
            return None;
        }
        let draft = self.current_draft(id).or_else(|| {
            self.current_trial(id)
                .filter(|trial| trial.profile == Some(profile.id))
                .map(|trial| trial.draft)
        })?;
        let SideButtonAssignment::Key(key) = draft.target else {
            return None;
        };
        let identity = *self.wired_identity.result(id)?.ok()?;
        let entry = profile.bound_naga_entry(identity)?;
        let (input, layer) = profile_input(draft.button, draft.layer)?;
        let binding = MouseKeyBinding {
            input,
            layer,
            hid_usage: key as u8,
            modifiers: Vec::new(),
        };
        (!profile
            .mouse_keys
            .get(&entry)
            .is_some_and(|keys| keys.contains(&binding)))
        .then_some((identity, binding, draft))
    }

    pub(crate) fn apply_edit(
        &mut self,
        id: UsbConnectionId,
        config: &ServiceConfig,
        origin: ApplyOrigin,
    ) -> bool {
        let request = match origin {
            ApplyOrigin::Trial(_) => self.current_draft(id),
            ApplyOrigin::Saved(committed) => {
                self.current_draft(id).filter(|draft| *draft == committed)
            }
            ApplyOrigin::Discard => self.current_trial(id).map(|trial| SideButtonApplyDraft {
                baseline: trial.draft.target,
                target: trial.draft.baseline,
                ..trial.draft
            }),
        };
        let Some(request) = request.filter(|request| request.plan().is_some()) else {
            return false;
        };
        if !self.edit_available() {
            return false;
        }
        self.editor.attempt = Some((origin, request));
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
    ) -> Option<(SideButtonApplyOutcome, ApplyOrigin)> {
        self.editor.apply.poll(current);
        let id = current?;
        let result = self.editor.apply.take_result(id)?;
        let (origin, draft) = self.editor.attempt.take()?;
        let wired_trial = self.is_wired_trial(id);
        self.editor.draft = None;
        self.assignments.clear();
        let outcome =
            result.unwrap_or_else(|message| SideButtonApplyOutcome::Unconfirmed { message });
        let verified = matches!(outcome, SideButtonApplyOutcome::Verified { .. });
        if verified {
            self.editor.trial = match origin {
                ApplyOrigin::Trial(profile)
                    if wired_trial
                        || profile.is_some()
                        || matches!(draft.baseline, SideButtonAssignment::RepeatClick { .. })
                        || matches!(draft.target, SideButtonAssignment::RepeatClick { .. }) =>
                {
                    Some(TrialKey {
                        connection: id,
                        profile,
                        draft,
                    })
                }
                _ => None,
            };
        }
        if (verified || matches!(origin, ApplyOrigin::Discard))
            && let Some(config) = config
        {
            self.start(id, config);
        }
        Some((outcome, origin))
    }
}
