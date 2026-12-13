use super::{Layer, OnboardKeyEdit, PlanError};
use crate::profiles25::{
    ProfileMetadata,
    mapping_hash::{MappingHashError, compute_from_assignments, parse_assignments},
};
use serde_json::Value;

#[derive(Debug)]
pub enum ObservedMappingError {
    Hash(MappingHashError),
    BaselineHashMismatch,
    MissingButton,
    UnsupportedAssignment(Layer),
    Plan(PlanError),
}

impl OnboardKeyEdit {
    /// Derive a plain key edit from one slot's complete observed mapping.
    /// The caller must collect the mapping and button list for this slot on
    /// the same connection. The stored hash alone does not establish that.
    pub fn from_observed_mapping(
        metadata: &ProfileMetadata,
        button_ids: &[u8],
        button_assignments_json: &str,
        key_id: u8,
        layer: Layer,
        new_usage: u8,
    ) -> Result<Self, ObservedMappingError> {
        if !button_ids.contains(&key_id) {
            return Err(ObservedMappingError::MissingButton);
        }
        let mut assignments =
            parse_assignments(button_assignments_json).map_err(ObservedMappingError::Hash)?;
        let observed = compute_from_assignments(button_ids, &assignments)
            .map_err(ObservedMappingError::Hash)?;
        if &observed != metadata.mapping_hash() {
            return Err(ObservedMappingError::BaselineHashMismatch);
        }
        let assignment = assignments
            .get_mut(&key_id.to_string())
            .ok_or(ObservedMappingError::MissingButton)?;
        let normal = plain_usage(assignment, Layer::Normal)?;
        let alternate = plain_usage(assignment, Layer::Hypershift)?;
        assignment[layer_name(layer)]["mapping"]["keyboardGroup"]["key"]["HID"] =
            Value::from(new_usage.to_string());
        let new_hash = compute_from_assignments(button_ids, &assignments)
            .map_err(ObservedMappingError::Hash)?;
        Self::new(
            metadata,
            key_id,
            layer,
            [[0, normal], [0, alternate]],
            new_usage,
            new_hash,
        )
        .map_err(ObservedMappingError::Plan)
    }
}

fn layer_name(layer: Layer) -> &'static str {
    match layer {
        Layer::Normal => "NormalMode",
        Layer::Hypershift => "HypershiftMode",
    }
}

fn plain_usage(assignment: &Value, layer: Layer) -> Result<u8, ObservedMappingError> {
    let mapping = &assignment[layer_name(layer)]["mapping"];
    let group = &mapping["keyboardGroup"];
    let key = &group["key"];
    let unsupported = || ObservedMappingError::UnsupportedAssignment(layer);
    if mapping["outputType"] != "keyboardGroup"
        || key["pageID"] != "7"
        || key["flag"].as_u64() != Some(0)
        || group.get("extendedKey").is_some()
        || !group["modifiers"].as_array().is_some_and(Vec::is_empty)
    {
        return Err(unsupported());
    }
    key["HID"]
        .as_str()
        .and_then(|usage| usage.parse().ok())
        .ok_or_else(unsupported)
}
