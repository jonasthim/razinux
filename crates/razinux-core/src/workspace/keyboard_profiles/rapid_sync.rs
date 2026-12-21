use super::{
    AnalogKeyboardModel, SavedKeyActuation, SavedKeyRapidTriggerEdit, SavedKeyboardLayer,
    SavedPrimaryContext, SavedRapidTrigger, WorkspaceError, default_analog_row, huntsman_row_index,
    rapid_sync_inputs::HUNTSMAN_US_RAPID_INPUTS,
};
use std::collections::BTreeSet;

#[derive(Debug, Clone)]
enum Targets {
    Selected(Vec<String>),
    UsLayout,
}

impl Targets {
    fn inputs<'a>(
        &'a self,
        family: AnalogKeyboardModel,
        keys: &[SavedKeyActuation],
    ) -> Vec<&'a str> {
        match self {
            Self::Selected(inputs) => inputs.iter().map(String::as_str).collect(),
            Self::UsLayout if family.is_legacy_analog() => family
                .input_usages()
                .iter()
                .filter_map(|&usage| crate::synapse4::saved_keyboard_name(usage))
                .filter(|input| {
                    SavedKeyRapidTriggerEdit::can_edit_for(
                        family,
                        keys,
                        input,
                        SavedKeyboardLayer::Base,
                    )
                })
                .collect(),
            Self::UsLayout => HUNTSMAN_US_RAPID_INPUTS
                .iter()
                .copied()
                .filter(|input| {
                    SavedKeyRapidTriggerEdit::can_edit_for(
                        family,
                        keys,
                        input,
                        SavedKeyboardLayer::Base,
                    )
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SavedRapidTriggerSyncEdit {
    source: String,
    layer: SavedKeyboardLayer,
    source_context: Box<SavedPrimaryContext>,
    setting: SavedRapidTrigger,
    targets: Targets,
    expected: Vec<(String, Box<SavedPrimaryContext>)>,
}

impl SavedRapidTriggerSyncEdit {
    pub fn selected<'a>(
        keys: &[SavedKeyActuation],
        source: &str,
        layer: SavedKeyboardLayer,
        inputs: impl IntoIterator<Item = &'a str>,
    ) -> Option<Box<Self>> {
        Self::selected_for(
            AnalogKeyboardModel::HuntsmanV3Pro,
            keys,
            source,
            layer,
            inputs,
        )
    }

    pub fn selected_for<'a>(
        family: AnalogKeyboardModel,
        keys: &[SavedKeyActuation],
        source: &str,
        layer: SavedKeyboardLayer,
        inputs: impl IntoIterator<Item = &'a str>,
    ) -> Option<Box<Self>> {
        let mut seen = BTreeSet::new();
        let inputs = inputs
            .into_iter()
            .filter(|input| seen.insert(*input))
            .collect::<Vec<_>>();
        if !inputs
            .iter()
            .all(|input| SavedKeyRapidTriggerEdit::can_edit_for(family, keys, input, layer))
        {
            return None;
        }
        Self::new(
            family,
            keys,
            source,
            layer,
            Targets::Selected(inputs.into_iter().map(str::to_owned).collect()),
        )
    }

    pub fn all_us_layout(
        keys: &[SavedKeyActuation],
        source: &str,
        layer: SavedKeyboardLayer,
    ) -> Option<Box<Self>> {
        Self::all_us_layout_for(AnalogKeyboardModel::HuntsmanV3Pro, keys, source, layer)
    }

    pub fn all_us_layout_for(
        family: AnalogKeyboardModel,
        keys: &[SavedKeyActuation],
        source: &str,
        layer: SavedKeyboardLayer,
    ) -> Option<Box<Self>> {
        Self::new(family, keys, source, layer, Targets::UsLayout)
    }

    fn new(
        family: AnalogKeyboardModel,
        keys: &[SavedKeyActuation],
        source: &str,
        layer: SavedKeyboardLayer,
        targets: Targets,
    ) -> Option<Box<Self>> {
        if !SavedKeyRapidTriggerEdit::can_edit_for(family, keys, source, layer) {
            return None;
        }
        let mut setting = SavedKeyRapidTriggerEdit::settings(keys, source, layer)?.clone();
        if family.is_legacy_analog() {
            setting.continuous = Some(false);
        }
        let inputs = targets.inputs(family, keys);
        let changes_setting =
            |row: &SavedKeyActuation| row.rapid_trigger.as_ref() != Some(&setting);
        let changed = inputs.iter().any(|&input| match targets {
            Targets::Selected(_) => huntsman_row_index(keys, input, SavedKeyboardLayer::Base)
                .is_none_or(|pos| changes_setting(&keys[pos])),
            Targets::UsLayout => {
                let mut rows = keys.iter().filter(|row| row.input_id == input);
                rows.next()
                    .is_none_or(|row| changes_setting(row) || rows.any(changes_setting))
            }
        });
        if !changed {
            return None;
        }
        let expected = inputs
            .into_iter()
            .map(|input| {
                (
                    input.to_owned(),
                    SavedPrimaryContext::capture(keys, input, SavedKeyboardLayer::Base),
                )
            })
            .collect();
        Some(Box::new(Self {
            source: source.into(),
            layer,
            source_context: SavedPrimaryContext::capture(keys, source, layer),
            setting,
            targets,
            expected,
        }))
    }

    pub(super) fn apply_for(
        &self,
        family: AnalogKeyboardModel,
        keys: &mut Vec<SavedKeyActuation>,
    ) -> Result<(), WorkspaceError> {
        let inputs = self.targets.inputs(family, keys);
        if !self.source_context.matches(keys, &self.source, self.layer)
            || !SavedKeyRapidTriggerEdit::can_edit_for(family, keys, &self.source, self.layer)
            || inputs
                .iter()
                .copied()
                .ne(self.expected.iter().map(|(input, _)| input.as_str()))
            || self.expected.iter().any(|(input, context)| {
                !context.matches(keys, input, SavedKeyboardLayer::Base)
                    || (matches!(self.targets, Targets::Selected(_))
                        && !SavedKeyRapidTriggerEdit::can_edit_for(family, keys, input, self.layer))
            })
        {
            return Err(WorkspaceError::Conflict);
        }
        match self.targets {
            Targets::Selected(_) => {
                let mut edited = Vec::with_capacity(inputs.len());
                for input in inputs {
                    let mut row = huntsman_row_index(keys, input, SavedKeyboardLayer::Base)
                        .map_or_else(
                            || {
                                default_analog_row(
                                    family,
                                    input,
                                    SavedKeyboardLayer::Base,
                                    &family.default_threshold(),
                                )
                            },
                            |index| keys.remove(index),
                        );
                    row.rapid_trigger = Some(self.setting.clone());
                    edited.push(row);
                }
                keys.splice(..0, edited);
            }
            Targets::UsLayout => {
                for (input, context) in &self.expected {
                    if context.current.is_none() && context.other.is_none() {
                        for layer in [SavedKeyboardLayer::Base, SavedKeyboardLayer::Second] {
                            let mut row = default_analog_row(
                                family,
                                input,
                                layer,
                                &family.default_threshold(),
                            );
                            row.rapid_trigger = Some(self.setting.clone());
                            keys.push(row);
                        }
                    } else {
                        for row in keys.iter_mut().filter(|row| &row.input_id == input) {
                            row.rapid_trigger = Some(self.setting.clone());
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
