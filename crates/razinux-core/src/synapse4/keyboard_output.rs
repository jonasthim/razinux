use super::{
    Synapse4File,
    macro_links::{decode_group, numeric_or_decimal_count},
    naga::invalid,
};
use crate::workspace::{
    FIRST_KEYBOARD_USAGE, ImportedKeyboardProfile, KEYBOARD_MODIFIER_USAGES,
    MAX_KEYBOARD_REPEAT_RATE, Macro, SavedKeyboardAction, unique_name,
};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, io};

pub(super) mod key_names;

pub fn saved_keyboard_name(usage: u8) -> Option<&'static str> {
    key_names::name(usage)
}

pub fn saved_keyboard_usage(input_id: &str) -> Option<u8> {
    key_names::usage(input_id)
}

impl Synapse4File {
    pub(super) fn link_keyboard_macros(
        &self,
        keyboard: &mut ImportedKeyboardProfile,
    ) -> io::Result<Vec<Macro>> {
        let records = self.linked_macro_records(keyboard.macro_ids());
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
        keyboard.rewrite_macro_ids(|guid| imported.get(&guid).copied());
        Ok(macros)
    }
}

pub(super) fn decode_macro_output(group: &Value) -> Option<SavedKeyboardAction> {
    let (macro_id, playback) = decode_group(group, numeric_or_decimal_count).ok()?;
    playback
        .is_standard_synapse4()
        .then_some(SavedKeyboardAction::Macro { macro_id, playback })
}

#[derive(Deserialize)]
pub(super) struct Usage<'a> {
    #[serde(rename = "pageID")]
    page: &'a str,
    #[serde(rename = "HID")]
    usage: &'a str,
}

impl Usage<'_> {
    pub(super) fn keyboard_usage(&self) -> io::Result<Option<u8>> {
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

pub(super) fn decode_key_output(value: &Value) -> io::Result<Option<SavedKeyboardAction>> {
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
        .map(|name| match *name {
            // The BlackWidow editor's Left Super control saves this modifier name.
            "KEY_LEFT_GUI" => Some(0xe3),
            name => key_names::usage(name).filter(|usage| KEYBOARD_MODIFIER_USAGES.contains(usage)),
        })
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
