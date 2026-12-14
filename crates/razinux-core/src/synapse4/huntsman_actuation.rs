use super::{Record, Rejection, Synapse4File, naga::invalid};
use crate::workspace::{
    ActuationPair, ImportedKeyboardProfile, KeyboardActuationLayer, ProfileBundle,
    SavedKeyActuation, SavedKeyboardActuation, SavedKeyboardModel,
};
use serde::Serialize;
use serde_json::Value;
use std::io;

pub const HUNTSMAN_V3_PRO_PROFILE_PRODUCT: u32 = 678;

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

    /// Keep the saved threshold values without assigning a physical keyboard.
    pub fn draft_huntsman_actuation_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        self.require_huntsman_v3_pro()?;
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
        let mappings = payload
            .get("mappings")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("Invalid saved keyboard mappings"))?;
        let mut keys = Vec::new();
        for (index, row) in mappings.iter().enumerate() {
            if row.get("inputType").and_then(Value::as_str) != Some("AnalogInput") {
                continue;
            }
            if let Some(key) = saved_key(row)
                .map_err(|error| invalid(format!("Keyboard mapping row {}: {error}", index + 1)))?
            {
                keys.push(key);
            }
        }
        let bundle = ProfileBundle::unbound_keyboard(
            name.clone(),
            ImportedKeyboardProfile {
                model: SavedKeyboardModel::HuntsmanV3Pro,
                actuation: SavedKeyboardActuation { profile, keys },
            },
        );
        bundle.validate().map_err(invalid)?;
        Ok(bundle)
    }

    fn require_huntsman_v3_pro(&self) -> io::Result<()> {
        if self.product_id != HUNTSMAN_V3_PRO_PROFILE_PRODUCT || self.category != "KEYBOARD" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected a Huntsman V3 Pro keyboard export (Synapse product 678)",
            ));
        }
        Ok(())
    }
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
    if thresholds.iter().all(Option::is_none) {
        return Ok(None);
    }
    let (input_id, layer) =
        key_identity(row).ok_or_else(|| invalid("Invalid key identity or layer"))?;
    Ok(Some(SavedKeyActuation {
        input_id: input_id.to_owned(),
        layer: match layer {
            Layer::Normal => KeyboardActuationLayer::Base,
            Layer::Hypershift => KeyboardActuationLayer::Second,
        },
        thresholds,
    }))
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
