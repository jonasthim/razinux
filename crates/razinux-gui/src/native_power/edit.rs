use super::{PowerRead, Readout, ServiceConfig, UsbConnectionId};
use crate::{native_read::ConnectionRead, workspace_connection::check_cancel};
use razinux_core::{
    device::Range,
    ipc::{NagaPowerObservation, PowerApplyDraft, PowerApplyOutcome, PowerSetting},
};
use std::{
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PowerField {
    Idle,
    Threshold,
}

impl PowerField {
    pub(crate) fn range(self) -> Range {
        match self {
            Self::Idle => PowerApplyDraft::IDLE_MINUTES,
            Self::Threshold => PowerApplyDraft::THRESHOLD_PERCENT,
        }
    }

    fn observed(self, observation: NagaPowerObservation) -> Option<u16> {
        let value = match self {
            Self::Idle if observation.idle_timeout_seconds.is_multiple_of(60) => {
                observation.idle_timeout_seconds / 60
            }
            Self::Idle => return None,
            Self::Threshold => u16::from(observation.critical_threshold_percent()),
        };
        self.range().contains(value).then_some(value)
    }

    fn draft(self, observation: NagaPowerObservation, value: u16) -> Option<PowerApplyDraft> {
        if self.observed(observation)? == value || !self.range().contains(value) {
            return None;
        }
        let value = u8::try_from(value).ok()?;
        let draft = match self {
            Self::Idle => PowerApplyDraft::IdleTimeout {
                baseline_seconds: observation.idle_timeout_seconds,
                target_minutes: value,
                restore: false,
            },
            Self::Threshold => PowerApplyDraft::CriticalThreshold {
                baseline_raw: observation.critical_threshold_raw,
                target_percent: value,
                restore: false,
            },
        };
        draft.plan().map(|_| draft)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Draft {
    connection: UsbConnectionId,
    field: PowerField,
    value: u16,
}

#[derive(Default)]
pub(super) struct Editor {
    pub(super) draft: Option<Draft>,
    pub(super) apply: ConnectionRead<PowerApplyOutcome>,
}

impl Editor {
    pub(super) fn clear(&mut self) {
        self.draft = None;
        self.apply.clear();
    }
}

impl PowerRead {
    fn editable_observation(&self, id: UsbConnectionId) -> Option<NagaPowerObservation> {
        let Readout {
            observation,
            editing_enabled,
        } = self.read.result(id)?.ok()?;
        editing_enabled.then_some(*observation)
    }

    pub(crate) fn field_value(&self, id: UsbConnectionId, field: PowerField) -> Option<u16> {
        let observed = field.observed(self.editable_observation(id)?)?;
        Some(
            self.editor
                .draft
                .filter(|draft| draft.connection == id && draft.field == field)
                .map_or(observed, |draft| draft.value),
        )
    }

    pub(crate) fn can_edit_field(&self, id: UsbConnectionId, field: PowerField) -> bool {
        !self.pending()
            && self.field_value(id, field).is_some()
            && self
                .editor
                .draft
                .is_none_or(|draft| draft.connection == id && draft.field == field)
    }

    pub(crate) fn set_field(&mut self, id: UsbConnectionId, field: PowerField, value: u16) {
        if !self.can_edit_field(id, field) {
            return;
        }
        self.editor.draft = self
            .editable_observation(id)
            .and_then(|observed| field.draft(observed, value))
            .map(|_| Draft {
                connection: id,
                field,
                value,
            });
    }

    pub(crate) fn discard_edit(&mut self) {
        if !self.editor.apply.pending() {
            self.editor.draft = None;
        }
    }

    pub(crate) fn dock(&self, id: UsbConnectionId) -> Option<bool> {
        self.editor.draft.filter(|draft| draft.connection == id)?;
        self.editable_observation(id)?;
        Some(self.editor.apply.pending())
    }

    pub(crate) fn apply_edit(&mut self, id: UsbConnectionId, config: &ServiceConfig) {
        let Some(draft) = self.editor.draft.filter(|draft| draft.connection == id) else {
            return;
        };
        if !self.can_edit_field(id, draft.field) {
            return;
        }
        let Some(request) = self
            .editable_observation(id)
            .and_then(|observed| draft.field.draft(observed, draft.value))
        else {
            return;
        };
        self.editor
            .apply
            .start_with(id, config, "power-apply", move |client, cancelled| {
                let job = client
                    .start_power_apply(id, &request)
                    .map_err(|error| error.to_string())?;
                let deadline = Instant::now() + Duration::from_secs(15);
                while Instant::now() < deadline {
                    check_cancel(Some(cancelled))?;
                    if let Some(outcome) = client
                        .poll_power_apply(id, job, &request)
                        .map_err(|error| error.to_string())?
                    {
                        return Ok(outcome);
                    }
                    thread::sleep(Duration::from_millis(100));
                }
                Err("The power Apply did not return a result.".into())
            });
    }

    pub(crate) fn poll_apply(
        &mut self,
        current: Option<UsbConnectionId>,
    ) -> Option<PowerApplyOutcome> {
        self.editor.apply.poll(current);
        if self
            .editor
            .draft
            .is_some_and(|draft| Some(draft.connection) != current)
        {
            self.editor.clear();
        }
        let id = current?;
        let result = self.editor.apply.take_result(id)?;
        self.editor.draft = None;
        let outcome = result.unwrap_or_else(|message| PowerApplyOutcome::Unconfirmed { message });
        match outcome {
            PowerApplyOutcome::Verified { value } => {
                self.read.update_current(id, |read| match value {
                    PowerSetting::IdleTimeout(seconds) => {
                        read.observation.idle_timeout_seconds = seconds
                    }
                    PowerSetting::CriticalThreshold(raw) => {
                        read.observation.critical_threshold_raw = raw
                    }
                })
            }
            _ => self.read.clear(),
        }
        Some(outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_edits_use_the_observed_value_and_preserve_the_raw_threshold() {
        let observation = NagaPowerObservation {
            idle_timeout_seconds: 60,
            critical_threshold_raw: 14,
        };
        assert_eq!(PowerField::Idle.draft(observation, 1), None);
        assert!(PowerField::Idle.draft(observation, 2).is_some());
        assert_eq!(
            PowerField::Threshold.draft(observation, 10),
            Some(PowerApplyDraft::CriticalThreshold {
                baseline_raw: 14,
                target_percent: 10,
                restore: false
            }),
        );
        assert_eq!(PowerField::Threshold.draft(observation, 5), None);
        assert_eq!(PowerField::Threshold.draft(observation, 6), None);
        let unsupported = NagaPowerObservation {
            idle_timeout_seconds: 75,
            ..observation
        };
        assert_eq!(PowerField::Idle.draft(unsupported, 2), None);
    }
}
