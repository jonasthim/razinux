//! Plain key assignments stored separately for each sideplate and layer.
use super::{naga::invalid, naga_macro_links::decode_input};
use crate::{
    device::DeviceId,
    workspace::{MouseBindingInput, MouseButtonLayer, MouseKeyBinding, SavedProfile},
};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, io};

type Bindings = BTreeMap<(MouseBindingInput, MouseButtonLayer), u8>;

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
    modifiers: Vec<Value>,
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
    fn plain_usage(&self) -> Option<u8> {
        if !self.modifiers.is_empty() {
            return None;
        }
        let usage = match self.key {
            Key::Name(name) => named_usage(name)?,
            Key::Usage(Usage {
                hid,
                page: "7",
                flag: 0,
            }) => {
                let usage = hid.parse::<u8>().ok()?;
                if usage.to_string() != hid {
                    return None;
                }
                usage
            }
            Key::Usage(_) => return None,
        };
        MouseKeyBinding::supports_usage(usage).then_some(usage)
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
        let (Some(input), Some(usage)) = (
            decode_input(panel, mapping.input_id, mapping.input_type),
            mapping.keyboard_group.plain_usage(),
        ) else {
            continue;
        };
        let layer = if mapping.is_hyper_shift {
            MouseButtonLayer::Second
        } else {
            MouseButtonLayer::Base
        };
        if bindings.insert((input, layer), usage).is_some() {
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
    target.extend(
        bindings
            .into_iter()
            .map(|((input, layer), hid_usage)| MouseKeyBinding {
                input,
                layer,
                hid_usage,
            }),
    );
    Ok(())
}
