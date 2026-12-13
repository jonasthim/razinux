//! Convert known keyboard assignment reports into the mapping hash inputs.

use super::{ObservedAssignment, SlotSnapshot};
use crate::keyboard25::onboard_edit::{Layer, ObservedMappingError, OnboardKeyEdit};
use serde::{Deserialize, Deserializer, Serialize, de};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// Mapping data from the same model and layout as the slot read. Each HID
/// template carries the keyboard group, including any base modifiers or
/// extended key supplied by that layout.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct MappingLayout {
    #[serde(deserialize_with = "numeric_layout_keys")]
    pub input_ids: BTreeMap<u8, String>,
    #[serde(deserialize_with = "numeric_layout_keys")]
    pub normal_keys: BTreeMap<u8, Value>,
    #[serde(deserialize_with = "numeric_layout_keys")]
    pub hypershift_keys: BTreeMap<u8, Value>,
    /// Pinned hash projection policy. External mapping templates always retain
    /// every observed row.
    #[serde(skip)]
    pub(crate) omitted_hypershift: &'static [u8],
}

fn numeric_layout_keys<'de, D, V>(input: D) -> Result<BTreeMap<u8, V>, D::Error>
where
    D: Deserializer<'de>,
    V: Deserialize<'de>,
{
    BTreeMap::<String, V>::deserialize(input)?
        .into_iter()
        .map(|(key, value)| {
            // JSON object keys stay strings inside buffered worker messages.
            let id = key.parse::<u8>().map_err(de::Error::custom)?;
            if id.to_string() != key {
                return Err(de::Error::custom("Non-canonical keyboard layout key"));
            }
            Ok((id, value))
        })
        .collect()
}

#[derive(Debug)]
pub enum SnapshotMappingError {
    MissingInput(u8),
    MissingOmittedHypershift(u8),
    UnrepresentedKey(u8),
    UnexpectedRow {
        key_id: u8,
        layer: Layer,
    },
    Unsupported {
        key_id: u8,
        layer: Layer,
        function_id: u8,
    },
    UnsupportedTarget(u8),
    Edit(ObservedMappingError),
}

impl MappingLayout {
    /// Recover the fields used for slot hashing. Require every row covered by
    /// the selected projection, including the raw rows it excludes.
    pub fn mapping_json(
        &self,
        button_ids: &[u8],
        rows: &[ObservedAssignment],
    ) -> Result<String, SnapshotMappingError> {
        let mut assignments = Map::new();
        let mut omitted_present = [false; 256];
        for row in rows {
            let unexpected = || SnapshotMappingError::UnexpectedRow {
                key_id: row.key_id,
                layer: row.layer,
            };
            if !button_ids.contains(&row.key_id) {
                return Err(unexpected());
            }
            if row.layer == Layer::Hypershift && self.omitted_hypershift.contains(&row.key_id) {
                if std::mem::replace(&mut omitted_present[usize::from(row.key_id)], true) {
                    return Err(unexpected());
                }
                continue;
            }
            let input_id = self
                .input_ids
                .get(&row.key_id)
                .ok_or(SnapshotMappingError::MissingInput(row.key_id))?;
            let (output, group) =
                assignment_group(row, self).ok_or(SnapshotMappingError::Unsupported {
                    key_id: row.key_id,
                    layer: row.layer,
                    function_id: row.function_id,
                })?;
            let mut mapping = Map::from_iter([
                ("inputID".into(), Value::from(input_id.as_str())),
                ("outputType".into(), Value::from(output)),
            ]);
            if let Some(group) = group {
                mapping.insert(output.into(), group);
            }
            let rows = assignments
                .entry(row.key_id.to_string())
                .or_insert_with(|| Value::Object(Map::new()))
                .as_object_mut()
                .expect("assigned button layers are objects");
            let layer = match row.layer {
                Layer::Normal => "NormalMode",
                Layer::Hypershift => "HypershiftMode",
            };
            if rows
                .insert(layer.into(), json!({ "mapping": mapping }))
                .is_some()
            {
                return Err(unexpected());
            }
        }
        for &selector in self.omitted_hypershift {
            if !omitted_present[usize::from(selector)] {
                return Err(SnapshotMappingError::MissingOmittedHypershift(selector));
            }
        }
        Ok(Value::Object(assignments).to_string())
    }

    pub fn represents_both_layers(&self, selector: u8) -> bool {
        !self.omitted_hypershift.contains(&selector)
    }

    pub fn supports_plain_key_change(&self, layer: Layer, from: u8, to: u8) -> bool {
        let Some(mut predicted) = keyboard_group(self, layer, 0, from) else {
            return false;
        };
        let Some(key) = predicted["key"].as_object_mut() else {
            return false;
        };
        key.insert("HID".into(), Value::from(to.to_string()));
        keyboard_group(self, layer, 0, to).is_some_and(|target| {
            // Field order inside the key contributes to the hash.
            serde_json::to_vec(&predicted).expect("serialise keyboard group")
                == serde_json::to_vec(&target).expect("serialise keyboard group")
        })
    }
}

impl SlotSnapshot {
    pub fn mapping_json(&self, layout: &MappingLayout) -> Result<String, SnapshotMappingError> {
        layout.mapping_json(&self.button_ids, &self.assignments)
    }

    pub fn prepare_plain_key_edit(
        &self,
        layout: &MappingLayout,
        key_id: u8,
        layer: Layer,
        new_usage: u8,
    ) -> Result<OnboardKeyEdit, SnapshotMappingError> {
        if !layout.represents_both_layers(key_id) {
            return Err(SnapshotMappingError::UnrepresentedKey(key_id));
        }
        let mapping = self.mapping_json(layout)?;
        let current = self
            .assignments
            .iter()
            .find(|row| row.key_id == key_id && row.layer == layer)
            .ok_or(SnapshotMappingError::UnexpectedRow { key_id, layer })?;
        let Some(usage) = current.plain_key_usage() else {
            return Err(SnapshotMappingError::Unsupported {
                key_id,
                layer,
                function_id: current.function_id,
            });
        };
        if !layout.supports_plain_key_change(layer, usage, new_usage) {
            return Err(SnapshotMappingError::UnsupportedTarget(new_usage));
        }
        OnboardKeyEdit::from_observed_mapping(
            &self.metadata,
            &self.button_ids,
            &mapping,
            key_id,
            layer,
            new_usage,
        )
        .map_err(SnapshotMappingError::Edit)
    }
}

fn assignment_group(
    row: &ObservedAssignment,
    layout: &MappingLayout,
) -> Option<(&'static str, Option<Value>)> {
    let size = usize::from(row.reported_size);
    let data = row.data.get(..size)?;
    if row.data[size..].iter().any(|byte| *byte != 0) {
        return None;
    }
    let group = match (row.function_id, data) {
        (0, []) => return Some(("disableGroup", None)),
        (1, [code]) => {
            let name = match code {
                1 => "Click",
                2 => "Menu",
                3 => "ScrollButton",
                4 => "Previous",
                5 => "Next",
                _ => return None,
            };
            ("mouseGroup", json!({ "mouseAssignment": name }))
        }
        (2, [modifiers, usage]) => (
            "keyboardGroup",
            keyboard_group(layout, row.layer, *modifiers, *usage)?,
        ),
        (7, [3, slot]) if *slot != 0 => (
            "profileNavigationGroup",
            json!({ "profileNavigationAssignment": "Specific", "profileId": slot }),
        ),
        (7, [code]) => {
            let name = match code {
                1 => "Up",
                2 => "Down",
                4 => "CycleUp",
                5 => "CycleDown",
                _ => return None,
            };
            (
                "profileNavigationGroup",
                json!({ "profileNavigationAssignment": name }),
            )
        }
        (10, [upper, lower]) => {
            let name = match u16::from_be_bytes([*upper, *lower]) {
                181 => "NextTrack",
                182 => "PrevTrack",
                183 => "MediaStop",
                205 => "Play",
                226 => "MuteVolume",
                233 => "VolumeUp",
                234 => "VolumeDown",
                _ => return None,
            };
            ("multimediaGroup", json!({ "multimediaAssignment": name }))
        }
        (11, [1]) => ("mouseGroup", json!({ "mouseAssignment": "DoubleClick" })),
        (12, [1]) => return Some(("hyperShiftGroup", None)),
        _ => return None,
    };
    Some((group.0, Some(group.1)))
}

fn keyboard_group(
    layout: &MappingLayout,
    layer: Layer,
    modifier_mask: u8,
    usage: u8,
) -> Option<Value> {
    let (lookup_usage, modifier_mask) = if usage == 0 {
        let modifier = match modifier_mask {
            1 => 224,
            2 => 225,
            4 => 226,
            8 => 227,
            16 => 228,
            32 => 229,
            64 => 230,
            _ => return None,
        };
        (modifier, 0)
    } else {
        (usage, modifier_mask)
    };
    let template = match layer {
        Layer::Normal => layout.normal_keys.get(&lookup_usage),
        Layer::Hypershift => layout
            .hypershift_keys
            .get(&lookup_usage)
            .or_else(|| layout.normal_keys.get(&lookup_usage)),
    }?;
    let mut group = template.as_object()?.clone();
    group.get("key")?;
    let modifiers = group.get_mut("modifiers")?.as_array_mut()?;
    for (bit, name) in [
        (4, "Left_Alt"),
        (1, "Left_Ctrl"),
        (2, "Left_Shift"),
        (64, "Right_Alt"),
        (16, "Right_Ctrl"),
        (32, "Right_Shift"),
        (8, "Left_GUI"),
        (128, "Right_GUI"),
    ] {
        if modifier_mask & bit != 0 {
            modifiers.push(Value::from(name));
        }
    }
    Some(Value::Object(group))
}
