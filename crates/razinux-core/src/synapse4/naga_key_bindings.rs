//! Key, chord and layer assignments stored separately for each sideplate.
use super::{naga::invalid, naga_macro_links::decode_input};
use crate::{
    device::DeviceId,
    workspace::{
        MouseBindingInput, MouseButtonLayer, MouseKeyBinding, MouseKeyModifier, SavedProfile,
    },
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};

#[derive(Default)]
pub(super) struct Bindings {
    keys: BTreeMap<(MouseBindingInput, MouseButtonLayer), MouseKeyBinding>,
    layer_triggers: BTreeSet<MouseBindingInput>,
}

impl Bindings {
    pub(super) fn contains(&self, input: MouseBindingInput, layer: MouseButtonLayer) -> bool {
        self.keys.contains_key(&(input, layer))
            || (layer == MouseButtonLayer::Base && self.layer_triggers.contains(&input))
    }
}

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

pub(super) fn collect_keys_and_layer_triggers(payload: &Value) -> io::Result<Bindings> {
    let mut bindings = Bindings::default();
    collect_rows(payload.get("mappings"), None, &mut bindings)?;
    if let Some(panels) = payload["sidePanelMappings"].as_object() {
        for (panel, rows) in panels {
            collect_rows(Some(rows), Some(panel), &mut bindings)?;
        }
    }
    Ok(bindings)
}

fn layer_trigger(panel: Option<&str>, row: &Value) -> Option<MouseBindingInput> {
    if !matches!(panel, Some("2ButtonSide" | "6ButtonSide" | "12ButtonSide"))
        || !matches!(row.get("isHyperShift"), None | Some(Value::Bool(false)))
        || row
            .get("hyperShiftGroup")
            .is_some_and(|group| !group.as_object().is_some_and(|fields| fields.is_empty()))
    {
        return None;
    }
    decode_input(panel, row["inputID"].as_str()?, row["inputType"].as_str()?)
}

fn collect_rows(
    rows: Option<&Value>,
    panel: Option<&str>,
    bindings: &mut Bindings,
) -> io::Result<()> {
    for row in rows.and_then(Value::as_array).into_iter().flatten() {
        if row["outputType"] == "hyperShiftGroup" {
            if let Some(input) = layer_trigger(panel, row) {
                if bindings.contains(input, MouseButtonLayer::Base) {
                    return Err(invalid(
                        "A mouse input has duplicate base-layer assignments",
                    ));
                }
                bindings.layer_triggers.insert(input);
            }
            continue;
        }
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
        if bindings.contains(input, layer) {
            return Err(invalid("A mouse input has duplicate bindings on one layer"));
        }
        bindings.keys.insert((input, layer), binding);
    }
    Ok(())
}

pub(super) fn import_keys_and_layer_triggers(
    payload: &Value,
    device: DeviceId,
    profile: &mut SavedProfile,
) -> io::Result<()> {
    let bindings = collect_keys_and_layer_triggers(payload)?;
    if bindings.keys.is_empty() && bindings.layer_triggers.is_empty() {
        return Ok(());
    }
    if let Some(macros) = profile.mouse_macros.get_mut(&device) {
        macros.retain(|entry| !bindings.contains(entry.input, entry.layer));
        if macros.is_empty() {
            profile.mouse_macros.remove(&device);
        }
    }
    remove_replaced_layer_triggers(profile, device, |input| {
        bindings.contains(input, MouseButtonLayer::Base)
    });
    let target = profile.mouse_keys.entry(device).or_default();
    target.retain(|entry| !bindings.contains(entry.input, entry.layer));
    target.extend(bindings.keys.into_values());
    if target.is_empty() {
        profile.mouse_keys.remove(&device);
    }
    if !bindings.layer_triggers.is_empty() {
        profile
            .mouse_layer_triggers
            .entry(device)
            .or_default()
            .extend(bindings.layer_triggers);
    }
    Ok(())
}

pub(super) fn remove_replaced_layer_triggers(
    profile: &mut SavedProfile,
    device: DeviceId,
    replaced: impl Fn(MouseBindingInput) -> bool,
) {
    if let Some(triggers) = profile.mouse_layer_triggers.get_mut(&device) {
        triggers.retain(|&input| !replaced(input));
        if triggers.is_empty() {
            profile.mouse_layer_triggers.remove(&device);
        }
    }
}
