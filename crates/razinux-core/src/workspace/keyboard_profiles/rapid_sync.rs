use super::{
    HUNTSMAN_DEFAULT_THRESHOLD, SavedKeyActuation, SavedKeyRapidTriggerEdit, SavedKeyboardLayer,
    SavedPrimaryContext, SavedRapidTrigger, WorkspaceError, default_huntsman_row,
    huntsman_row_index, rapid_sync_inputs::HUNTSMAN_US_RAPID_INPUTS,
};
use std::collections::BTreeSet;

#[derive(Debug, Clone)]
enum Targets {
    Selected(Vec<String>),
    UsLayout,
}

impl Targets {
    fn inputs<'a>(&'a self, keys: &[SavedKeyActuation]) -> Vec<&'a str> {
        match self {
            Self::Selected(inputs) => inputs.iter().map(String::as_str).collect(),
            Self::UsLayout => HUNTSMAN_US_RAPID_INPUTS
                .iter()
                .copied()
                .filter(|input| {
                    SavedKeyRapidTriggerEdit::can_edit(keys, input, SavedKeyboardLayer::Base)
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
        let mut seen = BTreeSet::new();
        let inputs = inputs
            .into_iter()
            .filter(|input| seen.insert(*input))
            .collect::<Vec<_>>();
        if !inputs
            .iter()
            .all(|input| SavedKeyRapidTriggerEdit::can_edit(keys, input, layer))
        {
            return None;
        }
        Self::new(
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
        Self::new(keys, source, layer, Targets::UsLayout)
    }

    fn new(
        keys: &[SavedKeyActuation],
        source: &str,
        layer: SavedKeyboardLayer,
        targets: Targets,
    ) -> Option<Box<Self>> {
        if !SavedKeyRapidTriggerEdit::can_edit(keys, source, layer) {
            return None;
        }
        let setting = SavedKeyRapidTriggerEdit::settings(keys, source, layer)?.clone();
        let inputs = targets.inputs(keys);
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

    pub(super) fn apply(&self, keys: &mut Vec<SavedKeyActuation>) -> Result<(), WorkspaceError> {
        let inputs = self.targets.inputs(keys);
        if !self.source_context.matches(keys, &self.source, self.layer)
            || !SavedKeyRapidTriggerEdit::can_edit(keys, &self.source, self.layer)
            || inputs
                .iter()
                .copied()
                .ne(self.expected.iter().map(|(input, _)| input.as_str()))
            || self.expected.iter().any(|(input, context)| {
                !context.matches(keys, input, SavedKeyboardLayer::Base)
                    || (matches!(self.targets, Targets::Selected(_))
                        && !SavedKeyRapidTriggerEdit::can_edit(keys, input, self.layer))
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
                                default_huntsman_row(
                                    input,
                                    SavedKeyboardLayer::Base,
                                    &HUNTSMAN_DEFAULT_THRESHOLD,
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
                            let mut row =
                                default_huntsman_row(input, layer, &HUNTSMAN_DEFAULT_THRESHOLD);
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
