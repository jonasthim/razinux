use super::{MacroBindingPlayback, ProfileBundle, WorkspaceError, validation::text};
use crate::device::DeviceId;
use serde::{Deserialize, Serialize};
use serde_json::Number;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "model", rename_all = "snake_case", deny_unknown_fields)]
pub enum ImportedKeyboardProfile {
    HuntsmanV3Pro {
        actuation: SavedKeyboardActuation,
    },
    BlackWidowV4 {
        assignments: Vec<SavedKeyboardAssignment>,
    },
}

impl ImportedKeyboardProfile {
    pub fn name(&self) -> &'static str {
        match self {
            Self::HuntsmanV3Pro { .. } => "Razer Huntsman V3 Pro",
            Self::BlackWidowV4 { .. } => "Razer BlackWidow V4",
        }
    }

    pub fn assignments(&self) -> &[SavedKeyboardAssignment] {
        match self {
            Self::BlackWidowV4 { assignments } => assignments,
            Self::HuntsmanV3Pro { .. } => &[],
        }
    }

    pub(super) fn validate(&self) -> Result<(), WorkspaceError> {
        let assignments = match self {
            Self::HuntsmanV3Pro { actuation } => return actuation.validate(),
            Self::BlackWidowV4 { assignments } => assignments,
        };
        if assignments.len() > MAX_KEYBOARD_ROWS {
            return Err(WorkspaceError::Limit);
        }
        let mut keys = BTreeSet::new();
        let mut usages = BTreeSet::new();
        let mut source_usages = BTreeMap::new();
        let invalid = assignments.iter().any(|entry| {
            let code = source_usages
                .entry(entry.input_id.as_str())
                .or_insert(entry.input_usage);
            !text(&entry.input_id, 128, false)
                || entry.input_usage < FIRST_KEYBOARD_USAGE
                || *code != entry.input_usage
                || !keys.insert((entry.input_id.as_str(), entry.layer))
                || !usages.insert((entry.input_usage, entry.layer))
                || !entry.action.is_valid()
        });
        if invalid {
            return Err(WorkspaceError::Invalid(
                "Invalid saved keyboard assignments".into(),
            ));
        }
        Ok(())
    }
}

pub(crate) const MAX_KEYBOARD_ROWS: usize = 512;
pub(crate) const FIRST_KEYBOARD_USAGE: u8 = 4;
pub(crate) const MAX_KEYBOARD_REPEAT_RATE: u8 = 20;
pub(crate) const KEYBOARD_MODIFIER_USAGES: std::ops::RangeInclusive<u8> = 224..=231;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedKeyboardAssignment {
    pub input_id: String,
    /// Usage on the HID keyboard page.
    pub input_usage: u8,
    pub layer: SavedKeyboardLayer,
    pub action: SavedKeyboardAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SavedKeyboardAction {
    /// Usage on the same HID keyboard page.
    Key {
        usage: u8,
        /// Modifier usages on the keyboard page, in the order saved in the profile.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        modifiers: Vec<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        repeat_per_second: Option<u8>,
    },
    Disabled,
    Macro {
        macro_id: uuid::Uuid,
        playback: MacroBindingPlayback,
    },
}

impl SavedKeyboardAction {
    pub fn macro_id(&self) -> Option<uuid::Uuid> {
        match self {
            Self::Macro { macro_id, .. } => Some(*macro_id),
            _ => None,
        }
    }

    pub(crate) fn supports_macro_playback(playback: MacroBindingPlayback) -> bool {
        use MacroBindingPlayback::*;
        match playback {
            Once | WhileHeld | Toggle | Queue => true,
            Repeat(count) => count.get() <= 99,
            Sequence | PhasedMacro | Phased => false,
        }
    }

    fn is_valid(&self) -> bool {
        let (usage, modifiers, repeat_per_second) = match self {
            Self::Disabled => return true,
            Self::Macro { macro_id, playback } => {
                return !macro_id.is_nil() && Self::supports_macro_playback(*playback);
            }
            Self::Key {
                usage,
                modifiers,
                repeat_per_second,
            } => (usage, modifiers, repeat_per_second),
        };
        let mut unique = BTreeSet::new();
        *usage >= FIRST_KEYBOARD_USAGE
            && modifiers.iter().all(|modifier| {
                KEYBOARD_MODIFIER_USAGES.contains(modifier) && unique.insert(modifier)
            })
            && repeat_per_second.is_none_or(|rate| (1..=MAX_KEYBOARD_REPEAT_RATE).contains(&rate))
    }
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
pub enum SavedKeyboardLayer {
    Base,
    Second,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedKeyActuation {
    pub input_id: String,
    pub layer: SavedKeyboardLayer,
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
        if self.keys.len() > MAX_KEYBOARD_ROWS
            || self.keys.iter().any(|key| key.thresholds.len() > 16)
        {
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
