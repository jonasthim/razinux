use super::{
    Record, Synapse4File,
    macro_links::{decode_group, numeric_count},
    naga::invalid,
};
use crate::workspace::{
    FIRST_KEYBOARD_USAGE, ImportedKeyboardProfile, KEYBOARD_MODIFIER_USAGES,
    MAX_KEYBOARD_REPEAT_RATE, MAX_KEYBOARD_ROWS, Macro, ProfileBundle, SavedKeyboardAction,
    SavedKeyboardAssignment, SavedKeyboardLayer, unique_name,
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    num::NonZeroU32,
};

mod key_names;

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
        let code = decimal_byte(self.usage)
            .filter(|code| *code >= FIRST_KEYBOARD_USAGE)
            .ok_or_else(|| invalid("Invalid saved keyboard usage"))?;
        Ok(Some(code))
    }
}

fn decimal_byte(value: &str) -> Option<u8> {
    value
        .parse::<u8>()
        .ok()
        .filter(|code| code.to_string() == value)
}

#[derive(Deserialize)]
struct KeyOutput<'a> {
    #[serde(borrow)]
    key: SavedKey<'a>,
    modifiers: Vec<&'a str>,
    #[serde(rename = "turboMode", default)]
    turbo_mode: Option<RepeatSetting<'a>>,
    #[serde(rename = "mouseGroup", default)]
    mouse_group: Option<Value>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedKey<'a> {
    Name(&'a str),
    Usage {
        #[serde(flatten, borrow)]
        usage: Usage<'a>,
        flag: u8,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RepeatSetting<'a> {
    is_turbo: bool,
    #[serde(default, borrow)]
    keys_per_second: Option<RepeatRate<'a>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RepeatRate<'a> {
    Number(u8),
    Text(&'a str),
}

impl RepeatSetting<'_> {
    fn active_rate(&self) -> io::Result<Option<u8>> {
        if !self.is_turbo {
            return Ok(None);
        }
        let rate = match self.keys_per_second {
            Some(RepeatRate::Number(rate)) => Some(rate),
            Some(RepeatRate::Text(rate)) => decimal_byte(rate),
            None => None,
        };
        rate.filter(|rate| (1..=MAX_KEYBOARD_REPEAT_RATE).contains(rate))
            .map(Some)
            .ok_or_else(|| invalid("Invalid saved key repeat rate"))
    }
}

fn decode_key_output(value: &Value) -> io::Result<Option<SavedKeyboardAction>> {
    let output = KeyOutput::deserialize(value).map_err(invalid)?;
    if output.mouse_group.is_some() {
        return Ok(None);
    }
    let usage = match output.key {
        SavedKey::Name(name) => key_names::usage(name),
        SavedKey::Usage { usage, flag: 0 } => usage.keyboard_usage()?,
        SavedKey::Usage { .. } => None,
    };
    let modifiers: Option<Vec<_>> = output
        .modifiers
        .iter()
        .map(|name| key_names::usage(name).filter(|usage| KEYBOARD_MODIFIER_USAGES.contains(usage)))
        .collect();
    let (Some(usage), Some(modifiers)) = (usage, modifiers) else {
        return Ok(None);
    };
    let repeat_per_second = output
        .turbo_mode
        .as_ref()
        .map(RepeatSetting::active_rate)
        .transpose()?
        .flatten();
    Ok(Some(SavedKeyboardAction::Key {
        usage,
        modifiers,
        repeat_per_second,
    }))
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
            let Ok((macro_id, playback)) = decode_group(&row["macroGroup"], repeat_count) else {
                return Ok(None);
            };
            if !SavedKeyboardAction::supports_macro_playback(playback) {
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

fn repeat_count(count: &Value) -> Option<NonZeroU32> {
    numeric_count(count).or_else(|| {
        let count = decimal_byte(count.as_str()?)?;
        NonZeroU32::new(u32::from(count))
    })
}
