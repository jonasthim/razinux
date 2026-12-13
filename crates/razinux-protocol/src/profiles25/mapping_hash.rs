//! Mapping hash used by the pinned BlackWidow V4 and Huntsman V3 Pro engines.
//! The caller supplies the complete observed button list and assignments.

use md5::{Digest, Md5};
use serde_json::{Map, Value};
use std::cmp::Ordering;

#[derive(Debug)]
pub enum MappingHashError {
    Json(serde_json::Error),
    ExpectedAssignmentsObject,
    InvalidMapping { button: u8, layer: &'static str },
}

/// Compute the six ASCII bytes the engine stores. An empty button list has
/// the engine's special zero-byte result.
pub fn compute(
    button_ids: &[u8],
    button_assignments_json: &str,
) -> Result<[u8; 6], MappingHashError> {
    if button_ids.is_empty() {
        return Ok([0; 6]);
    }
    compute_from_assignments(button_ids, &parse_assignments(button_assignments_json)?)
}

pub(crate) fn compute_from_assignments(
    button_ids: &[u8],
    assignments: &Map<String, Value>,
) -> Result<[u8; 6], MappingHashError> {
    if button_ids.is_empty() {
        return Ok([0; 6]);
    }
    let json = normalize_assignments(button_ids, assignments)?;
    let digest = Md5::digest(json.as_bytes());
    const HEX: &[u8; 16] = b"0123456789abcdef";
    Ok(std::array::from_fn(|index| {
        let shift = if index % 2 == 0 { 4 } else { 0 };
        HEX[usize::from((digest[index / 2] >> shift) & 0x0f)]
    }))
}

/// Produce the exact JSON text consumed by the hash, for comparison with a
/// reference capture. A missing button list yields no mapping document.
pub fn normalized_json(
    button_ids: &[u8],
    button_assignments_json: &str,
) -> Result<Option<String>, MappingHashError> {
    if button_ids.is_empty() {
        return Ok(None);
    }
    normalize_assignments(button_ids, &parse_assignments(button_assignments_json)?).map(Some)
}

pub(crate) fn parse_assignments(json: &str) -> Result<Map<String, Value>, MappingHashError> {
    match serde_json::from_str(json).map_err(MappingHashError::Json)? {
        Value::Object(map) => Ok(map),
        _ => Err(MappingHashError::ExpectedAssignmentsObject),
    }
}

fn normalize_assignments(
    button_ids: &[u8],
    assignments: &Map<String, Value>,
) -> Result<String, MappingHashError> {
    let mut rows = Vec::new();
    for &button in button_ids {
        let Some(assignment) = assignments.get(&button.to_string()) else {
            continue;
        };
        for (layer, alternate) in [("NormalMode", false), ("HypershiftMode", true)] {
            let Some(mapping) = assignment.get(layer).and_then(|row| row.get("mapping")) else {
                continue;
            };
            let Some(kind) = mapping.get("outputType").filter(|value| {
                !value.is_null() && value.as_str() != Some("") && value.as_bool() != Some(false)
            }) else {
                continue;
            };
            let invalid = || MappingHashError::InvalidMapping { button, layer };
            let kind = kind.as_str().ok_or_else(invalid)?;
            let input_id = mapping
                .get("inputID")
                .and_then(Value::as_str)
                .ok_or_else(invalid)?;
            if matches!(kind, "inputID" | "isHyperShift" | "outputType") {
                return Err(invalid());
            }
            let mut fields = Map::new();
            fields.insert("inputID".into(), Value::from(input_id));
            fields.insert("isHyperShift".into(), Value::from(alternate));
            fields.insert("outputType".into(), Value::from(kind));
            if let Some(value) = mapping.get(kind) {
                let data = if kind == "keyboardGroup" && !value.is_null() {
                    normalize_keyboard_group(value).ok_or_else(invalid)?
                } else {
                    value.clone()
                };
                fields.insert(kind.into(), data);
            }
            let sort_key = format!("{input_id}_{}", u8::from(alternate));
            rows.push((sort_key, Value::Object(fields)));
        }
    }
    rows.sort_by(|(left, _), (right, _)| left.encode_utf16().cmp(right.encode_utf16()));
    let projected = Value::Object(Map::from_iter([(
        "mappings".into(),
        Value::Array(rows.into_iter().map(|(_, row)| row).collect()),
    )]));
    let mut json = String::new();
    append_json(&mut json, &projected);
    Ok(json)
}

fn normalize_keyboard_group(value: &Value) -> Option<Value> {
    let group = value.as_object()?;
    let mut fields = Map::new();
    if let Some(key) = group.get("key") {
        fields.insert("key".into(), key.clone());
    }
    let modifiers = group
        .get("modifiers")
        .filter(|value| !value.is_null())
        .cloned()
        .unwrap_or_else(|| Value::Array(Vec::new()));
    fields.insert("modifiers".into(), modifiers);
    if let Some(key) = group.get("extendedKey") {
        fields.insert("extendedKey".into(), key.clone());
    }
    Some(Value::Object(fields))
}

fn append_json(json: &mut String, value: &Value) {
    match value {
        Value::Object(fields) => {
            let mut fields: Vec<_> = fields.iter().collect();
            fields.sort_by(
                |(left, _), (right, _)| match (array_index(left), array_index(right)) {
                    (Some(left), Some(right)) => left.cmp(&right),
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => Ordering::Equal,
                },
            );
            json.push('{');
            for (index, (key, value)) in fields.into_iter().enumerate() {
                if index > 0 {
                    json.push(',');
                }
                json.push_str(&serde_json::to_string(key).expect("JSON string serialisation"));
                json.push(':');
                append_json(json, value);
            }
            json.push('}');
        }
        Value::Array(values) => {
            json.push('[');
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    json.push(',');
                }
                append_json(json, value);
            }
            json.push(']');
        }
        Value::Number(number) => {
            // JSON numbers are doubles in the engine, even when the input
            // expression contains an integer.
            let number = number.as_f64().expect("parsed JSON number is finite");
            json.push_str(ryu_js::Buffer::new().format_finite(number));
        }
        other => json.push_str(&other.to_string()),
    }
}

fn array_index(key: &str) -> Option<u32> {
    let index: u32 = key.parse().ok()?;
    (index != u32::MAX && index.to_string() == key).then_some(index)
}
