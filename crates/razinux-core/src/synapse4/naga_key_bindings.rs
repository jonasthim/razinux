//! Key and chord assignments stored separately for each sideplate and layer.
use super::{naga::invalid, naga_macro_links::decode_input};
use crate::{
    device::DeviceId,
    workspace::{
        MouseBindingInput, MouseButtonLayer, MouseKeyBinding, MouseKeyModifier, SavedProfile,
    },
};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, io};

type Bindings = BTreeMap<(MouseBindingInput, MouseButtonLayer), MouseKeyBinding>;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mapping<'a> {
    #[serde(rename = "inputID")]
    input_id: &'a str,
    input_type: &'a str,
    #[serde(default)]
    is_hyper_shift: bool,
    #[serde(borrow)]
    keyboard_group: KeyboardGroup<'a>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyboardGroup<'a> {
    #[serde(borrow)]
    key: Key<'a>,
    #[serde(borrow)]
    modifiers: Vec<&'a str>,
    #[serde(rename = "keyGroup", default)]
    group: u8,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Key<'a> {
    Name(&'a str),
    #[serde(borrow)]
    Usage(Usage<'a>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Usage<'a> {
    #[serde(rename = "HID")]
    hid: &'a str,
    #[serde(rename = "pageID")]
    page: &'a str,
    flag: u8,
}

impl KeyboardGroup<'_> {
    fn binding(
        &self,
        input: MouseBindingInput,
        layer: MouseButtonLayer,
    ) -> Option<MouseKeyBinding> {
        if self.group != 0 {
            return None;
        }
        let hid_usage = match self.key {
            Key::Name(name) => named_usage(name)?,
            Key::Usage(Usage {
                hid,
                page: "7",
                flag: 0,
            }) if self.modifiers.is_empty() => {
                let usage = hid.parse::<u8>().ok()?;
                if usage.to_string() != hid {
                    return None;
                }
                usage
            }
            Key::Usage(_) => return None,
        };
        let modifiers = self
            .modifiers
            .iter()
            .map(|name| named_modifier(name))
            .collect::<Option<_>>()?;
        let binding = MouseKeyBinding {
            input,
            layer,
            hid_usage,
            modifiers,
        };
        binding.is_valid().then_some(binding)
    }
}

fn named_modifier(name: &str) -> Option<MouseKeyModifier> {
    use MouseKeyModifier::*;
    match name {
        "KEY_LEFT_CTRL" => Some(LeftControl),
        "KEY_LEFT_SHIFT" => Some(LeftShift),
        "KEY_LEFT_ALT" => Some(LeftAlt),
        "KEY_LEFT_GUI" => Some(LeftMeta),
        "KEY_RIGHT_CTRL" => Some(RightControl),
        "KEY_RIGHT_SHIFT" => Some(RightShift),
        "KEY_RIGHT_ALT" => Some(RightAlt),
        _ => None,
    }
}

fn named_usage(name: &str) -> Option<u8> {
    match name.strip_prefix("KEY_")?.as_bytes() {
        [letter @ b'A'..=b'Z'] => Some(4 + letter - b'A'),
        [digit @ b'1'..=b'9'] => Some(30 + digit - b'1'),
        b"0" => Some(39),
        b"HYPEN" => Some(45),
        b"EQUAL" => Some(46),
        _ => None,
    }
}

pub(super) fn collect_key_bindings(payload: &Value) -> io::Result<Bindings> {
    let mut bindings = BTreeMap::new();
    collect_rows(payload.get("mappings"), None, &mut bindings)?;
    if let Some(panels) = payload["sidePanelMappings"].as_object() {
        for (panel, rows) in panels {
            collect_rows(Some(rows), Some(panel), &mut bindings)?;
        }
    }
    Ok(bindings)
}

fn collect_rows(
    rows: Option<&Value>,
    panel: Option<&str>,
    bindings: &mut Bindings,
) -> io::Result<()> {
    for row in rows.and_then(Value::as_array).into_iter().flatten() {
        if row["outputType"] != "keyboardGroup" {
            continue;
        }
        let Ok(mapping) = Mapping::deserialize(row) else {
            continue;
        };
        let Some(input) = decode_input(panel, mapping.input_id, mapping.input_type) else {
            continue;
        };
        let layer = if mapping.is_hyper_shift {
            MouseButtonLayer::Second
        } else {
            MouseButtonLayer::Base
        };
        let Some(binding) = mapping.keyboard_group.binding(input, layer) else {
            continue;
        };
        if bindings.insert((input, layer), binding).is_some() {
            return Err(invalid(
                "A mouse input has duplicate key assignments on one layer",
            ));
        }
    }
    Ok(())
}

pub(super) fn import_key_bindings(
    payload: &Value,
    device: DeviceId,
    profile: &mut SavedProfile,
) -> io::Result<()> {
    let bindings = collect_key_bindings(payload)?;
    if bindings.is_empty() {
        return Ok(());
    }
    if let Some(macros) = profile.mouse_macros.get_mut(&device) {
        macros.retain(|entry| !bindings.contains_key(&(entry.input, entry.layer)));
        if macros.is_empty() {
            profile.mouse_macros.remove(&device);
        }
    }
    let target = profile.mouse_keys.entry(device).or_default();
    target.retain(|entry| !bindings.contains_key(&(entry.input, entry.layer)));
    target.extend(bindings.into_values());
    Ok(())
}
