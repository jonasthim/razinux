use super::{
    Record, Rejection, Synapse4File,
    keyboard_output::{decode_key_output, decode_macro_output},
    mouse_performance::profile_brightness,
    naga::invalid,
    naga_effect::profile_effect_for,
    saved_game_mode,
};
use crate::workspace::{
    ActuationPair, AnalogKeyboardModel, ImportedKeyboardProfile, ProfileBundle, SavedGameModeCombo,
    SavedKeyActuation, SavedKeyboardAction, SavedKeyboardActuation, SavedKeyboardLayer,
    SavedRapidTrigger, SavedSnapTap, SavedSnapTapMode,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io;

pub const HUNTSMAN_V3_PRO_PROFILE_PRODUCT: u32 = 678;

pub struct HuntsmanProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_macro_assignments: usize,
    pub skipped_key_assignments: usize,
}

#[derive(Debug, Serialize)]
pub struct HuntsmanActuationInspection<'a> {
    product_id: u32,
    device_name: &'a str,
    profiles: Vec<ProfileInspection<'a>>,
}

#[derive(Debug, Serialize)]
struct ProfileInspection<'a> {
    profile_number: usize,
    #[serde(flatten)]
    record: ActuationRecord<'a>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum ActuationRecord<'a> {
    Decoded {
        name: &'a str,
        profile_actuation: Option<ActuationPair<f64>>,
        key_actuation: Vec<KeyActuation<'a>>,
        unreadable_mappings: bool,
        unreadable_analog_rows: Vec<usize>,
    },
    Rejected {
        name: Option<&'a str>,
        reason: &'a Rejection,
    },
}

#[derive(Debug, Serialize)]
struct KeyActuation<'a> {
    source_row: usize,
    input_id: &'a str,
    layer: Layer,
    raw: ActuationPair<u16>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum Layer {
    Normal,
    Hypershift,
}

impl Synapse4File {
    pub fn inspect_huntsman_actuation(&self) -> io::Result<HuntsmanActuationInspection<'_>> {
        self.require_huntsman_v3_pro()?;
        let profiles = self
            .profiles
            .iter()
            .enumerate()
            .map(|(index, record)| ProfileInspection {
                profile_number: index + 1,
                record: ActuationRecord::from_profile(record),
            })
            .collect();
        Ok(HuntsmanActuationInspection {
            product_id: self.product_id,
            device_name: &self.device_name,
            profiles,
        })
    }

    /// Keep saved keyboard settings without assigning a physical keyboard.
    pub fn draft_huntsman_actuation_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        Ok(self.draft_huntsman_profile_report(index)?.bundle)
    }

    pub fn draft_huntsman_profile_report(&self, index: usize) -> io::Result<HuntsmanProfileImport> {
        let family = self.require_huntsman_v3_pro()?;
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let profile = payload
            .get("actuationPoint")
            .filter(|value| !value.is_null())
            .map(|pair| {
                read_pair(pair, |value| match value {
                    Value::Number(number) => Some(number.clone()),
                    _ => None,
                })
                .ok_or_else(|| invalid("Invalid saved profile actuation pair"))
            })
            .transpose()?;
        let continuous_rapid_trigger = payload
            .get("continuousRapidTrigger")
            .filter(|value| !value.is_null())
            .map(|value| {
                value
                    .as_bool()
                    .ok_or_else(|| invalid("Invalid saved Continuous Rapid Trigger value"))
            })
            .transpose()?;
        let snap_tap = payload
            .get("snapTap")
            .filter(|value| !value.is_null())
            .map(saved_snap_tap)
            .transpose()?;
        let mappings = payload
            .get("mappings")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("Invalid saved keyboard mappings"))?;
        let mut keys = Vec::new();
        let mut skipped_key_assignments = 0;
        for (index, row) in mappings.iter().enumerate() {
            if row.get("inputType").and_then(Value::as_str) != Some("AnalogInput") {
                continue;
            }
            if row
                .get("inputID")
                .and_then(Value::as_str)
                .is_some_and(|input| !family.admits_input(input))
            {
                skipped_key_assignments += 1;
                continue;
            }
            if let Some(key) = saved_key(row)
                .map_err(|error| invalid(format!("Keyboard mapping row {}: {error}", index + 1)))?
            {
                keys.push(key);
            }
        }
        let mut keyboard = ImportedKeyboardProfile::HuntsmanV3Pro {
            family,
            actuation: SavedKeyboardActuation {
                profile,
                continuous_rapid_trigger,
                keys,
            },
            snap_tap,
            brightness: profile_brightness(payload, "brightness")?,
            quick_effect: profile_effect_for(payload, family.saved_effect_limits()),
            game_mode: family
                .supports_saved_game_mode()
                .then(|| {
                    let value = payload.get("gamingMode")?;
                    let mut mode = saved_game_mode(value)?;
                    if family.supports_saved_alt_space() {
                        mode.alt_space_disabled =
                            value.get("isAltSpaceDisabled").and_then(Value::as_bool);
                        mode.custom_combinations = custom_game_mode_combos(value);
                    }
                    Some(mode)
                })
                .flatten(),
        };
        let macro_assignments = keyboard.macro_ids().count();
        let macros = self.link_keyboard_macros(&mut keyboard)?;
        let skipped_macro_assignments = macro_assignments - keyboard.macro_ids().count();
        let mut bundle = ProfileBundle::unbound_keyboard(name.clone(), keyboard);
        bundle.macros = macros;
        bundle.validate().map_err(invalid)?;
        Ok(HuntsmanProfileImport {
            bundle,
            skipped_macro_assignments,
            skipped_key_assignments,
        })
    }

    fn require_huntsman_v3_pro(&self) -> io::Result<AnalogKeyboardModel> {
        AnalogKeyboardModel::from_product(self.product_id)
            .filter(|_| self.category == "KEYBOARD")
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Expected a supported Huntsman analogue keyboard export",
                )
            })
    }
}

fn saved_snap_tap(value: &Value) -> io::Result<SavedSnapTap> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Settings {
        is_enabled: bool,
        key_list: [Pair; 1],
    }

    #[derive(Deserialize)]
    struct Pair {
        key1: String,
        key2: String,
        id: u32,
        mode: Option<String>,
    }

    let Settings {
        is_enabled,
        key_list: [pair],
    } = Settings::deserialize(value)
        .map_err(|error| invalid(format!("Invalid saved Snap Tap settings: {error}")))?;
    let mode = match pair.mode.as_deref() {
        None => None,
        Some("LAST_INPUT") => Some(SavedSnapTapMode::LastInput),
        Some(_) => return Err(invalid("Unsupported saved Snap Tap priority")),
    };
    Ok(SavedSnapTap {
        enabled: is_enabled,
        first_key: pair.key1,
        second_key: pair.key2,
        id: pair.id,
        mode,
    })
}

fn saved_key(row: &Value) -> io::Result<Option<SavedKeyActuation>> {
    let entries = row
        .get("mapping")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("Invalid keyboard mapping entries"))?;
    let thresholds = entries
        .iter()
        .map(|entry| {
            if !entry.is_object() {
                return Err(invalid("Invalid keyboard mapping entry"));
            }
            entry
                .get("actuationPoint")
                .filter(|value| !value.is_null())
                .map(|pair| {
                    read_pair(pair, raw_threshold)
                        .ok_or_else(|| invalid("Invalid raw keyboard threshold"))
                })
                .transpose()
        })
        .collect::<io::Result<Vec<_>>>()?;
    let rapid_trigger = entries
        .first()
        .and_then(|entry| entry.get("rapidTrigger"))
        .filter(|value| !value.is_null())
        .map(saved_rapid_trigger)
        .transpose()?;
    let mut stage_assignments = entries
        .iter()
        .map(saved_stage_assignment)
        .collect::<io::Result<Vec<_>>>()?;
    if stage_assignments.iter().all(Option::is_none) {
        stage_assignments.clear();
    }
    if rapid_trigger.is_none()
        && thresholds.iter().all(Option::is_none)
        && stage_assignments.is_empty()
    {
        return Ok(None);
    }
    let (input_id, layer) =
        key_identity(row).ok_or_else(|| invalid("Invalid key identity or layer"))?;
    Ok(Some(SavedKeyActuation {
        input_id: input_id.to_owned(),
        layer: match layer {
            Layer::Normal => SavedKeyboardLayer::Base,
            Layer::Hypershift => SavedKeyboardLayer::Second,
        },
        thresholds,
        stage_assignments,
        rapid_trigger,
    }))
}

fn saved_stage_assignment(entry: &Value) -> io::Result<Option<SavedKeyboardAction>> {
    match entry.get("outputType").and_then(Value::as_str) {
        Some("disableGroup") => Ok(Some(SavedKeyboardAction::Disabled)),
        Some("macroGroup") => Ok(decode_macro_output(&entry["macroGroup"])),
        Some("keyboardGroup") => {
            let group = entry
                .get("keyboardGroup")
                .ok_or_else(|| invalid("Missing saved keyboard output"))?;
            if group.as_object().is_some_and(serde_json::Map::is_empty) {
                return Ok(None);
            }
            decode_key_output(group)
        }
        _ => Ok(None),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RapidTriggerMapping {
    make_sensitivity: serde_json::Number,
    break_sensitivity: serde_json::Number,
    is_enable_up_stroke: Option<bool>,
    continuous: Option<bool>,
}

fn saved_rapid_trigger(value: &Value) -> io::Result<SavedRapidTrigger> {
    let source = RapidTriggerMapping::deserialize(value).map_err(invalid)?;
    let mapping = SavedRapidTrigger {
        make_sensitivity: source.make_sensitivity,
        break_sensitivity: source.break_sensitivity,
        separate_release: source.is_enable_up_stroke,
        continuous: source.continuous,
    };
    if !mapping.is_valid() {
        return Err(invalid("Invalid saved Rapid Trigger sensitivity"));
    }
    Ok(mapping)
}

impl<'a> ActuationRecord<'a> {
    fn from_profile(record: &'a Record) -> Self {
        match record {
            Record::Rejected { name, reason } => Self::Rejected {
                name: name.as_deref(),
                reason,
            },
            Record::Decoded { name, payload, .. } => {
                let profile_actuation = payload
                    .get("actuationPoint")
                    .and_then(|value| read_pair(value, Value::as_f64));
                let mappings = payload.get("mappings").and_then(Value::as_array);
                let mut key_actuation = Vec::new();
                let mut unreadable_analog_rows = Vec::new();
                for (index, row) in mappings.into_iter().flatten().enumerate() {
                    if row.get("inputType").and_then(Value::as_str) != Some("AnalogInput") {
                        continue;
                    }
                    match KeyActuation::from_mapping(index + 1, row) {
                        Some(value) => key_actuation.push(value),
                        None => unreadable_analog_rows.push(index + 1),
                    }
                }
                Self::Decoded {
                    name,
                    profile_actuation,
                    key_actuation,
                    unreadable_mappings: mappings.is_none(),
                    unreadable_analog_rows,
                }
            }
        }
    }
}

impl<'a> KeyActuation<'a> {
    fn from_mapping(source_row: usize, row: &'a Value) -> Option<Self> {
        let (input_id, layer) = key_identity(row)?;
        // The pinned on-board collector reads the first entry. The raw
        // inspector remains available for the other mapping entries.
        let entry = row.get("mapping")?.as_array()?.first()?;
        let raw = read_pair(entry.get("actuationPoint")?, raw_threshold)?;
        Some(Self {
            source_row,
            input_id,
            layer,
            raw,
        })
    }
}

fn key_identity(row: &Value) -> Option<(&str, Layer)> {
    let input_id = row.get("inputID")?.as_str().filter(|id| !id.is_empty())?;
    let layer = match row.get("isHyperShift") {
        Some(Value::Bool(true)) => Layer::Hypershift,
        Some(Value::Bool(false)) | None => Layer::Normal,
        _ => return None,
    };
    Some((input_id, layer))
}

fn raw_threshold(value: &Value) -> Option<u16> {
    u16::try_from(value.as_u64()?).ok()
}

fn read_pair<T>(
    value: &Value,
    read_number: impl Fn(&Value) -> Option<T>,
) -> Option<ActuationPair<T>> {
    let (actuation, release) = match value {
        Value::Array(values) => (values.first()?, values.get(1)?),
        _ => (value.get("0")?, value.get("1")?),
    };
    Some(ActuationPair {
        actuation: read_number(actuation)?,
        release: read_number(release)?,
    })
}

fn custom_game_mode_combos(value: &Value) -> Option<[SavedGameModeCombo; 3]> {
    let rows = value
        .get("customGameMode")
        .and_then(|mode| mode.get("combos"))
        .or_else(|| value.get("combos"))?
        .as_array()?;
    if rows.len() != 3 {
        return None;
    }
    rows.iter()
        .enumerate()
        .map(|(index, row)| {
            if row.get("id")?.as_u64()? != index as u64 {
                return None;
            }
            let key = |name| -> Option<Option<String>> {
                let value = row.get(name)?.as_str()?;
                if value.is_empty() {
                    Some(None)
                } else if SavedGameModeCombo::choices().contains(&value) {
                    Some(Some(value.to_owned()))
                } else {
                    None
                }
            };
            let first_key = key("key1")?;
            let second_key = key("key2")?;
            if first_key.is_none() && second_key.is_some() {
                return None;
            }
            Some(SavedGameModeCombo {
                enabled: row.get("enabled")?.as_bool()?,
                first_key,
                second_key,
            })
        })
        .collect::<Option<Vec<_>>>()?
        .try_into()
        .ok()
}
