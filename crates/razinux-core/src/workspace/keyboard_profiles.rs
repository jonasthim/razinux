use super::{ProfileBundle, WorkspaceError, validation::text};
use crate::device::DeviceId;
use serde::{Deserialize, Serialize};
use serde_json::Number;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedKeyboardModel {
    HuntsmanV3Pro,
}

impl SavedKeyboardModel {
    pub fn name(self) -> &'static str {
        match self {
            Self::HuntsmanV3Pro => "Razer Huntsman V3 Pro",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportedKeyboardProfile {
    pub model: SavedKeyboardModel,
    pub actuation: SavedKeyboardActuation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedKeyboardActuation {
    /// The profile values have a different representation from the per-key raw words.
    pub profile: Option<ActuationPair<Number>>,
    pub keys: Vec<SavedKeyActuation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActuationPair<T> {
    pub actuation: T,
    pub release: T,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardActuationLayer {
    Base,
    Second,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedKeyActuation {
    pub input_id: String,
    pub layer: KeyboardActuationLayer,
    /// Preserve the source mapping indices, including entries without thresholds.
    pub thresholds: Vec<Option<ActuationPair<u16>>>,
}

impl SavedKeyboardActuation {
    pub fn key_count(&self) -> usize {
        self.keys
            .iter()
            .map(|key| key.input_id.as_str())
            .collect::<BTreeSet<_>>()
            .len()
    }

    pub(super) fn validate(&self) -> Result<(), WorkspaceError> {
        if self.keys.len() > 512 || self.keys.iter().any(|key| key.thresholds.len() > 16) {
            return Err(WorkspaceError::Limit);
        }
        let mut inputs = BTreeSet::new();
        if (self.profile.is_none() && self.keys.is_empty())
            || self.keys.iter().any(|key| {
                !text(&key.input_id, 128, false)
                    || !inputs.insert((key.input_id.as_str(), key.layer))
                    || key.thresholds.iter().all(Option::is_none)
            })
        {
            return Err(WorkspaceError::Invalid(
                "Invalid saved keyboard actuation settings".into(),
            ));
        }
        Ok(())
    }
}

impl ProfileBundle {
    pub(crate) fn unbound_keyboard(name: String, keyboard: ImportedKeyboardProfile) -> Self {
        let mut bundle = Self::empty(name);
        bundle
            .profile
            .imported_keyboards
            .insert(DeviceId::new_v4(), keyboard);
        bundle
    }
}
