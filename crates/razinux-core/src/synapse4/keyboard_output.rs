use super::naga::invalid;
use crate::workspace::{
    FIRST_KEYBOARD_USAGE, KEYBOARD_MODIFIER_USAGES, MAX_KEYBOARD_REPEAT_RATE, SavedKeyboardAction,
};
use serde::Deserialize;
use serde_json::Value;
use std::io;

pub(super) mod key_names;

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
