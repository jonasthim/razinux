use super::{
    Record, Synapse4File,
    keyboard_output::{Usage, decode_key_output, decode_macro_output, key_names},
    mouse_performance::profile_brightness,
    naga::invalid,
    naga_effect::profile_effect_for,
    saved_game_mode,
};
use crate::workspace::{
    DigitalKeyboardModel, ImportedKeyboardProfile, MAX_KEYBOARD_ROWS, ProfileBundle,
    SavedEffectLimits, SavedKeyboardAction, SavedKeyboardAssignment, SavedKeyboardLayer,
};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeSet, io};

pub const BLACKWIDOW_V4_PROFILE_PRODUCT: u32 = 647;

/// The input name for an observed BlackWidow V4 keyboard-page usage.
pub fn blackwidow_v4_key_name(usage: u8) -> Option<&'static str> {
    key_names::name(usage)
}

pub struct DigitalKeyboardProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_assignments: usize,
}

impl Synapse4File {
    pub fn draft_blackwidow_v4_profile(
        &self,
        index: usize,
    ) -> io::Result<DigitalKeyboardProfileImport> {
        if self.product_id != BLACKWIDOW_V4_PROFILE_PRODUCT || self.category != "KEYBOARD" {
            return Err(invalid("Expected a BlackWidow V4 keyboard export"));
        }
        self.draft_digital_profile(index, None)
    }

    pub fn draft_digital_keyboard_family_profile(
        &self,
        index: usize,
    ) -> io::Result<DigitalKeyboardProfileImport> {
        let family = DigitalKeyboardModel::from_product(self.product_id)
            .filter(|_| self.category == "KEYBOARD")
            .ok_or_else(|| invalid("Expected a supported digital keyboard profile"))?;
        self.draft_digital_profile(index, Some(family))
    }

    fn draft_digital_profile(
        &self,
        index: usize,
        family: Option<DigitalKeyboardModel>,
    ) -> io::Result<DigitalKeyboardProfileImport> {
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
                && family.is_none_or(|model| model.input_usages().contains(&assignment.input_usage))
            {
                assignments.push(assignment);
            }
        }
        let game_mode = payload.get("gamingMode").and_then(saved_game_mode);
        let mut keyboard = match family {
            Some(family) => ImportedKeyboardProfile::Digital {
                family,
                assignments,
                game_mode: game_mode.filter(|_| family.supports_saved_game_mode()),
                brightness: family
                    .supports_saved_brightness()
                    .then(|| profile_brightness(payload, "brightness"))
                    .transpose()?
                    .flatten(),
                quick_effect: family
                    .supports_saved_effects()
                    .then(|| profile_effect_for(payload, family.saved_effect_limits()))
                    .flatten(),
            },
            None => ImportedKeyboardProfile::BlackWidowV4 {
                assignments,
                game_mode,
                brightness: profile_brightness(payload, "brightness")?,
                quick_effect: profile_effect_for(payload, SavedEffectLimits::DIGITAL_KEYBOARD),
            },
        };
        let macros = self.link_keyboard_macros(&mut keyboard)?;
        let skipped_assignments = rows.len() - keyboard.assignments().len();
        let mut bundle = ProfileBundle::unbound_keyboard(name.clone(), keyboard);
        bundle.macros = macros;
        bundle.validate().map_err(invalid)?;
        Ok(DigitalKeyboardProfileImport {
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
            let Some(action) = decode_macro_output(&row["macroGroup"]) else {
                return Ok(None);
            };
            action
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
