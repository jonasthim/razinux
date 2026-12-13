use super::{Record, Rejection, Synapse4File};
use serde::Serialize;
use serde_json::Value;
use std::io;

const HUNTSMAN_V3_PRO: u32 = 678;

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
struct ActuationPair<T> {
    actuation: T,
    release: T,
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
        if self.product_id != HUNTSMAN_V3_PRO || self.category != "KEYBOARD" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected a Huntsman V3 Pro keyboard export (Synapse product 678)",
            ));
        }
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
        let input_id = row.get("inputID")?.as_str().filter(|id| !id.is_empty())?;
        let layer = match row.get("isHyperShift") {
            Some(Value::Bool(true)) => Layer::Hypershift,
            Some(Value::Bool(false)) | None => Layer::Normal,
            _ => return None,
        };
        // The pinned on-board collector reads the first entry. The raw
        // inspector remains available for the other mapping entries.
        let entry = row.get("mapping")?.as_array()?.first()?;
        let raw = read_pair(entry.get("actuationPoint")?, |value| {
            u16::try_from(value.as_u64()?).ok()
        })?;
        Some(Self {
            source_row,
            input_id,
            layer,
            raw,
        })
    }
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
