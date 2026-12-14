use super::{
    Record, Synapse4File,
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
    num::NonZeroU32,
};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mapping<'a> {
    #[serde(rename = "inputID")]
    input_id: &'a str,
    input_type: &'a str,
    #[serde(default)]
    is_hyper_shift: bool,
    macro_group: MacroGroup,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MacroGroup {
    guid: Uuid,
    macro_playback_option: PlaybackOption,
}

#[derive(Deserialize)]
enum PlaybackOption {
    Once,
    NTimes,
    ContinuousHeld,
    ContinuousToggle,
    Sequence,
    Queue,
    PhasedMacro,
    Phased,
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
    ) -> io::Result<()> {
        let mut bindings = BTreeMap::new();
        collect_mappings(payload.get("mappings"), None, layout, &mut bindings)?;
        if layout == Layout::Naga
            && let Some(panels) = payload.get("sidePanelMappings")
        {
            let panels = panels
                .as_object()
                .ok_or_else(|| invalid("Expected named mouse sideplate mappings"))?;
            for (name, rows) in panels {
                collect_mappings(Some(rows), Some(name), layout, &mut bindings)?;
            }
        }
        if bindings.is_empty() {
            return Ok(());
        }
        let records = self.linked_macro_records(bindings.values().map(|(guid, _)| *guid))?;
        let mut ids = BTreeMap::new();
        for (guid, index) in records {
            let mut item = self.draft_standard_macro(index)?;
            item.name = unique_name(&item.name, draft.macros.iter().map(|m| m.name.as_str()))
                .map_err(invalid)?;
            ids.insert(guid, item.id);
            draft.macros.push(item);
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
        Ok(())
    }

    fn linked_macro_records(
        &self,
        guids: impl Iterator<Item = Uuid>,
    ) -> io::Result<BTreeMap<Uuid, usize>> {
        let mut pending = guids.collect::<BTreeSet<_>>();
        let mut found = BTreeMap::new();
        for (index, record) in self.macros.iter().enumerate() {
            let Record::Decoded { name, payload, .. } = record else {
                continue;
            };
            let Some(guid) = payload["guid"].as_str().and_then(|id| id.parse().ok()) else {
                continue;
            };
            if pending.remove(&guid) {
                found.insert(guid, index);
            } else if let Some(&first) = found.get(&guid)
                && let Record::Decoded {
                    name: first_name,
                    payload: first_payload,
                    ..
                } = &self.macros[first]
                && (first_name != name || first_payload != payload)
            {
                return Err(invalid(format!("Conflicting macro records for {guid}")));
            }
        }
        if let Some(guid) = pending.first() {
            return Err(invalid(format!("No decoded macro record for {guid}")));
        }
        Ok(found)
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
) -> io::Result<()> {
    let Some(source) = source else { return Ok(()) };
    let rows = source
        .as_array()
        .ok_or_else(|| invalid("Expected a list of mouse mappings"))?;
    for row in rows {
        if row["mapping"]
            .as_array()
            .is_some_and(|nested| nested.iter().any(|entry| !entry["macroGroup"].is_null()))
        {
            return Err(invalid("Nested mouse macro links are not mapped"));
        }
        if row["outputType"] != "macroGroup" {
            continue;
        }
        let (input_layer, link) = decode_direct_macro(layout, panel, row)?;
        if bindings.insert(input_layer, link).is_some() {
            return Err(invalid(
                "A mouse input has duplicate macro links on one layer",
            ));
        }
    }
    Ok(())
}

pub(super) fn decode_direct_macro(
    layout: Layout,
    panel: Option<&str>,
    row: &Value,
) -> io::Result<(InputLayer, MacroLink)> {
    let mapping = Mapping::deserialize(row)?;
    let input = layout
        .decode(panel, mapping.input_id, mapping.input_type)
        .ok_or_else(|| invalid(format!("Unknown mouse macro input {}", mapping.input_id)))?;
    let layer = if mapping.is_hyper_shift {
        MouseButtonLayer::Second
    } else {
        MouseButtonLayer::Base
    };
    let guid = mapping.macro_group.guid;
    if guid.is_nil() {
        return Err(invalid("A linked macro has an empty GUID"));
    }
    let playback = decode_playback(
        mapping.macro_group.macro_playback_option,
        &row["macroGroup"]["repeatCount"],
    )?;
    Ok(((input, layer), (guid, playback)))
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

fn decode_playback(option: PlaybackOption, count: &Value) -> io::Result<MouseMacroPlayback> {
    Ok(match option {
        PlaybackOption::Once => MouseMacroPlayback::Once,
        PlaybackOption::NTimes => MouseMacroPlayback::Repeat(
            count
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .and_then(NonZeroU32::new)
                .ok_or_else(|| invalid("A repeated macro needs a positive repeat count"))?,
        ),
        PlaybackOption::ContinuousHeld => MouseMacroPlayback::WhileHeld,
        PlaybackOption::ContinuousToggle => MouseMacroPlayback::Toggle,
        PlaybackOption::Sequence => MouseMacroPlayback::Sequence,
        PlaybackOption::Queue => MouseMacroPlayback::Queue,
        PlaybackOption::PhasedMacro => MouseMacroPlayback::PhasedMacro,
        PlaybackOption::Phased => MouseMacroPlayback::Phased,
    })
}
