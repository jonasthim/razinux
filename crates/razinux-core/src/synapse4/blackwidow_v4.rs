use super::{Record, Synapse4File, naga::invalid};
use crate::workspace::{
    FIRST_KEYBOARD_USAGE, ImportedKeyboardProfile, MAX_KEYBOARD_ROWS, ProfileBundle,
    SavedKeyboardAction, SavedKeyboardAssignment, SavedKeyboardLayer,
};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeSet, io};

pub const BLACKWIDOW_V4_PROFILE_PRODUCT: u32 = 647;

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
        let skipped_assignments = rows.len() - assignments.len();
        let bundle = ProfileBundle::unbound_keyboard(
            name.clone(),
            ImportedKeyboardProfile::BlackWidowV4 { assignments },
        );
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
    #[serde(rename = "keyInput")]
    key_input: Usage<'a>,
    #[serde(rename = "isHyperShift", default)]
    second_layer: bool,
}

#[derive(Deserialize)]
struct Usage<'a> {
    #[serde(rename = "pageID")]
    page: &'a str,
    #[serde(rename = "HID")]
    usage: &'a str,
}

impl Usage<'_> {
    fn keyboard_usage(&self) -> io::Result<Option<u8>> {
        if self.page != "7" {
            return Ok(None);
        }
        let code = self.usage.parse::<u8>().map_err(invalid)?;
        if code < FIRST_KEYBOARD_USAGE || code.to_string() != self.usage {
            return Err(invalid("Invalid saved keyboard usage"));
        }
        Ok(Some(code))
    }
}

#[derive(Deserialize)]
struct KeyOutput<'a> {
    #[serde(borrow)]
    key: Usage<'a>,
    modifiers: Vec<&'a str>,
    #[serde(rename = "turboMode", default)]
    turbo_mode: Option<Value>,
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
    let Some(input_usage) = mapping.key_input.keyboard_usage()? else {
        return Ok(None);
    };
    let action = match row["outputType"].as_str() {
        Some("keyboardGroup") => {
            let value = &row["keyboardGroup"];
            let output = KeyOutput::deserialize(value).map_err(invalid)?;
            if !output.modifiers.is_empty()
                || output.turbo_mode.is_some()
                || value["key"]["flag"].as_u64() != Some(0)
            {
                return Ok(None);
            }
            let Some(usage) = output.key.keyboard_usage()? else {
                return Ok(None);
            };
            SavedKeyboardAction::Key { usage }
        }
        Some("disableGroup") => SavedKeyboardAction::Disabled,
        _ => return Ok(None),
    };
    Ok(Some(SavedKeyboardAssignment {
        input_id: mapping.input_id.to_owned(),
        input_usage,
        layer,
        action,
    }))
}
