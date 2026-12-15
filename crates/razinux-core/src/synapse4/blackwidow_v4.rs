use super::{
    Record, Synapse4File,
    keyboard_output::{Usage, decode_key_output, key_names},
    macro_links::{decode_group, numeric_or_decimal_count},
    naga::invalid,
};
use crate::workspace::{
    ImportedKeyboardProfile, MAX_KEYBOARD_ROWS, Macro, ProfileBundle, SavedKeyboardAction,
    SavedKeyboardAssignment, SavedKeyboardLayer, unique_name,
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};

pub const BLACKWIDOW_V4_PROFILE_PRODUCT: u32 = 647;

/// The input name for an observed BlackWidow V4 keyboard-page usage.
pub fn blackwidow_v4_key_name(usage: u8) -> Option<&'static str> {
    key_names::name(usage)
}

pub struct BlackWidowProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_assignments: usize,
}

impl Synapse4File {
    pub fn draft_blackwidow_v4_profile(&self, index: usize) -> io::Result<BlackWidowProfileImport> {
        if self.product_id != BLACKWIDOW_V4_PROFILE_PRODUCT || self.category != "KEYBOARD" {
            return Err(invalid("Expected a BlackWidow V4 keyboard export"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let rows = payload
            .get("mappings")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("Invalid saved keyboard mappings"))?;
        if rows.len() > MAX_KEYBOARD_ROWS {
            return Err(invalid("The workspace limit was reached"));
        }
        let mut inputs = BTreeSet::new();
        let mut assignments = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            if let Some(assignment) = decode_assignment(row, &mut inputs)
                .map_err(|error| invalid(format!("Keyboard mapping row {}: {error}", index + 1)))?
            {
                assignments.push(assignment);
            }
        }
        let records =
            self.linked_macro_records(assignments.iter().filter_map(|row| row.action.macro_id()));
        let mut macros: Vec<Macro> = Vec::new();
        let mut imported = BTreeMap::new();
        for (guid, record) in records {
            let Ok(mut item) = record.and_then(|index| self.draft_standard_macro(index)) else {
                continue;
            };
            item.name =
                unique_name(&item.name, macros.iter().map(|m| m.name.as_str())).map_err(invalid)?;
            imported.insert(guid, item.id);
            macros.push(item);
        }
        assignments.retain_mut(|row| {
            if let SavedKeyboardAction::Macro { macro_id, .. } = &mut row.action {
                let Some(id) = imported.get(macro_id) else {
                    return false;
                };
                *macro_id = *id;
            }
            true
        });
        let skipped_assignments = rows.len() - assignments.len();
        let mut bundle = ProfileBundle::unbound_keyboard(
            name.clone(),
            ImportedKeyboardProfile::BlackWidowV4 { assignments },
        );
        bundle.macros = macros;
        bundle.validate().map_err(invalid)?;
        Ok(BlackWidowProfileImport {
            bundle,
            skipped_assignments,
        })
    }
}

#[derive(Deserialize)]
struct Mapping<'a> {
    #[serde(rename = "inputID")]
    input_id: &'a str,
    #[serde(rename = "keyInput", default, borrow)]
    key_input: Option<Usage<'a>>,
    #[serde(rename = "isHyperShift", default)]
    second_layer: bool,
}

fn decode_assignment<'a>(
    row: &'a Value,
    inputs: &mut BTreeSet<(&'a str, SavedKeyboardLayer)>,
) -> io::Result<Option<SavedKeyboardAssignment>> {
    if row["inputType"] != "KeyInput" {
        return Ok(None);
    }
    let mapping = Mapping::deserialize(row).map_err(invalid)?;
    let layer = if mapping.second_layer {
        SavedKeyboardLayer::Second
    } else {
        SavedKeyboardLayer::Base
    };
    if !inputs.insert((mapping.input_id, layer)) {
        return Err(invalid(
            "A keyboard input has duplicate assignments on one layer",
        ));
    }
    let named_usage = key_names::usage(mapping.input_id);
    let input_usage = match &mapping.key_input {
        Some(usage) => {
            let code = usage.keyboard_usage()?;
            if let (Some(named), Some(explicit)) = (named_usage, code)
                && named != explicit
            {
                return Err(invalid("Saved keyboard name and usage differ"));
            }
            code
        }
        None => named_usage,
    };
    let Some(input_usage) = input_usage else {
        return Ok(None);
    };
    let action = match row["outputType"].as_str() {
        Some("keyboardGroup") => {
            let Some(action) = decode_key_output(&row["keyboardGroup"])? else {
                return Ok(None);
            };
            action
        }
        Some("disableGroup") => SavedKeyboardAction::Disabled,
        Some("macroGroup") if named_usage == Some(input_usage) => {
            let Ok((macro_id, playback)) =
                decode_group(&row["macroGroup"], numeric_or_decimal_count)
            else {
                return Ok(None);
            };
            if !playback.is_standard_synapse4() {
                return Ok(None);
            }
            SavedKeyboardAction::Macro { macro_id, playback }
        }
        _ => return Ok(None),
    };
    Ok(Some(SavedKeyboardAssignment {
        input_id: mapping.input_id.to_owned(),
        input_usage,
        layer,
        action,
    }))
}
