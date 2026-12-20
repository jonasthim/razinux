use super::{
    Synapse4File,
    macro_links::{decode_group, numeric_count, numeric_or_decimal_count},
    naga::invalid,
    naga_bindings::{Layout, remove_replaced_buttons, remove_replaced_layer_triggers},
};
use crate::{
    device::DeviceId,
    workspace::{
        MouseBindingInput, MouseButtonLayer, MouseMacroBinding, MouseMacroPlayback, MouseSideplate,
        ProfileBundle, unique_name,
    },
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};
use uuid::Uuid;

/// A saved mouse profile and the count of explicit macro links left unresolved.
pub struct MouseProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_macro_assignments: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mapping<'a> {
    #[serde(rename = "inputID")]
    input_id: &'a str,
    input_type: &'a str,
    #[serde(default)]
    is_hyper_shift: bool,
}

impl Synapse4File {
    /// Draft wired performance and direct macro links from product 143. Each linked
    /// macro must be available as a supported standard macro in the source file.
    pub fn draft_naga_wired_profile_with_macros(
        &self,
        index: usize,
        device: DeviceId,
        template: ProfileBundle,
    ) -> io::Result<ProfileBundle> {
        let mut draft = self.draft_naga_wired_profile(index, device, template)?;
        let (_, payload) = self.naga_profile(index)?;
        self.import_mouse_macro_links(payload, device, &mut draft, Layout::Naga)?;
        draft.validate().map_err(invalid)?;
        Ok(draft)
    }

    pub(super) fn import_mouse_macro_links(
        &self,
        payload: &Value,
        device: DeviceId,
        draft: &mut ProfileBundle,
        layout: Layout,
    ) -> io::Result<usize> {
        let mut bindings = BTreeMap::new();
        let mut skipped = collect_mappings(payload.get("mappings"), None, layout, &mut bindings)?;
        if layout.has_side_panel_mappings()
            && let Some(panels) = payload.get("sidePanelMappings")
        {
            let panels = panels
                .as_object()
                .ok_or_else(|| invalid("Expected named mouse sideplate mappings"))?;
            for (name, rows) in panels {
                skipped += collect_mappings(Some(rows), Some(name), layout, &mut bindings)?;
            }
        }
        let records = self.linked_macro_records(bindings.values().map(|(guid, _)| *guid));
        let mut ids = BTreeMap::new();
        for (guid, index) in records {
            let mut item = match index.and_then(|index| self.draft_standard_macro(index)) {
                Ok(item) => item,
                Err(_) if layout.allows_partial_macro_import() => continue,
                Err(error) => return Err(error),
            };
            item.name = unique_name(&item.name, draft.macros.iter().map(|m| m.name.as_str()))
                .map_err(invalid)?;
            ids.insert(guid, item.id);
            draft.macros.push(item);
        }
        let original_count = bindings.len();
        bindings.retain(|_, (guid, _)| ids.contains_key(guid));
        skipped += original_count - bindings.len();
        if bindings.is_empty() {
            return Ok(skipped);
        }
        if let Some(keys) = draft.profile.mouse_keys.get_mut(&device) {
            keys.retain(|entry| !bindings.contains_key(&(entry.input, entry.layer)));
            if keys.is_empty() {
                draft.profile.mouse_keys.remove(&device);
            }
        }
        remove_replaced_layer_triggers(&mut draft.profile, device, |input| {
            bindings.contains_key(&(input, MouseButtonLayer::Base))
        });
        remove_replaced_buttons(&mut draft.profile, device, |input, layer| {
            bindings.contains_key(&(input, layer))
        });
        let target = draft.profile.mouse_macros.entry(device).or_default();
        target.retain(|entry| !bindings.contains_key(&(entry.input, entry.layer)));
        target.extend(
            bindings
                .into_iter()
                .map(|((input, layer), (guid, playback))| MouseMacroBinding {
                    input,
                    layer,
                    macro_id: ids[&guid],
                    playback,
                }),
        );
        Ok(skipped)
    }
}

type InputLayer = (MouseBindingInput, MouseButtonLayer);
type MacroLink = (Uuid, MouseMacroPlayback);
type Bindings = BTreeMap<InputLayer, MacroLink>;

fn collect_mappings(
    source: Option<&Value>,
    panel: Option<&str>,
    layout: Layout,
    bindings: &mut Bindings,
) -> io::Result<usize> {
    let Some(source) = source else { return Ok(0) };
    let rows = source
        .as_array()
        .ok_or_else(|| invalid("Expected a list of mouse mappings"))?;
    let allow_skips = layout.allows_partial_macro_import();
    let mut skipped = 0;
    let mut seen = BTreeSet::new();
    for row in rows {
        if row["mapping"]
            .as_array()
            .is_some_and(|nested| nested.iter().any(|entry| !entry["macroGroup"].is_null()))
        {
            if allow_skips {
                skipped += 1;
                continue;
            }
            return Err(invalid("Nested mouse macro links are not mapped"));
        }
        if row["outputType"] != "macroGroup" {
            continue;
        }
        let input_layer = match decode_macro_input(layout, panel, row) {
            Ok(input_layer) => input_layer,
            Err(_) if allow_skips => {
                skipped += 1;
                continue;
            }
            Err(error) => return Err(error),
        };
        if !seen.insert(input_layer) || bindings.contains_key(&input_layer) {
            return Err(invalid(
                "A mouse input has duplicate macro links on one layer",
            ));
        }
        match decode_macro_playback(layout, input_layer.0, row) {
            Ok(link) => {
                bindings.insert(input_layer, link);
            }
            Err(_) if allow_skips => skipped += 1,
            Err(error) => return Err(error),
        }
    }
    Ok(skipped)
}

pub(super) fn decode_direct_macro(
    layout: Layout,
    panel: Option<&str>,
    row: &Value,
) -> io::Result<(InputLayer, MacroLink)> {
    let input_layer = decode_macro_input(layout, panel, row)?;
    Ok((
        input_layer,
        decode_macro_playback(layout, input_layer.0, row)?,
    ))
}

pub(super) fn decode_macro_input(
    layout: Layout,
    panel: Option<&str>,
    row: &Value,
) -> io::Result<InputLayer> {
    let mapping = Mapping::deserialize(row)?;
    let input = layout
        .decode(panel, mapping.input_id, mapping.input_type)
        .ok_or_else(|| invalid(format!("Unknown mouse macro input {}", mapping.input_id)))?;
    let layer = if mapping.is_hyper_shift {
        MouseButtonLayer::Second
    } else {
        MouseButtonLayer::Base
    };
    if layout
        .paired_layout()
        .is_some_and(|layout| !layout.supports_stored_slot(input, layer))
    {
        return Err(invalid("Unsupported mouse macro input layer"));
    }
    Ok((input, layer))
}

fn decode_macro_playback(
    layout: Layout,
    input: MouseBindingInput,
    row: &Value,
) -> io::Result<MacroLink> {
    let group = &row["macroGroup"];
    if !layout.allows_partial_macro_import() {
        return decode_group(group, numeric_count);
    }
    let link = decode_group(group, numeric_or_decimal_count)?;
    let supported = match layout {
        Layout::BasiliskV3 => input.supports_basilisk_v3_macro(link.1),
        Layout::StandardMacroMouse(layout) => layout.supports(input, link.1),
        _ => false,
    };
    if !supported {
        return Err(invalid("Unsupported macro playback for this mouse input"));
    }
    Ok(link)
}

pub(super) fn decode_input(panel: Option<&str>, id: &str, kind: &str) -> Option<MouseBindingInput> {
    use MouseBindingInput::*;
    let (plate, position) = match (panel, id, kind) {
        (None, "LeftClick", "MouseInput") => return Some(PrimaryClick),
        (None, "RightClick", "MouseInput") => return Some(SecondaryClick),
        (None, "ScrollButton", "MouseInput") => return Some(WheelClick),
        (None, "ScrollUp", "MouseInput") => return Some(WheelUp),
        (None, "ScrollDown", "MouseInput") => return Some(WheelDown),
        (None, "ScrollLeft", "MouseInput") => return Some(WheelLeft),
        (None, "ScrollRight", "MouseInput") => return Some(WheelRight),
        (None, "DKM_M_01", "DKMInput") => return Some(SensitivityUp),
        (None, "DKM_M_02", "DKMInput") => return Some(SensitivityDown),
        (None, "DKM_SB_01", "DKMInput") => return Some(ProfileCycle),
        (Some("2ButtonSide"), "Button5", "MouseInput") => (MouseSideplate::TwoButtons, 1),
        (Some("2ButtonSide"), "Button4", "MouseInput") => (MouseSideplate::TwoButtons, 2),
        (Some("6ButtonSide"), _, "KeyInput") => {
            (MouseSideplate::SixButtons, side_position(id, "HPAD_NUM_")?)
        }
        (Some("12ButtonSide"), _, "KeyInput") => (
            MouseSideplate::TwelveButtons,
            side_position(id, "SPAD_NUM_")?,
        ),
        _ => return None,
    };
    (1..=plate.button_count())
        .contains(&position)
        .then_some(Side { plate, position })
}

fn side_position(id: &str, prefix: &str) -> Option<u8> {
    let digits = id.strip_prefix(prefix)?;
    let position: u8 = digits.parse().ok()?;
    (position.to_string() == digits).then_some(position)
}
