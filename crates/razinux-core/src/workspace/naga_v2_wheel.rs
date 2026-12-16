use serde::{Deserialize, Serialize};
use serde_json::Number;
use std::collections::BTreeSet;

/// The saved Naga V2 Pro scroll preferences, including presets that are out of rotation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedNagaV2Wheel {
    pub active_mode: NagaV2WheelMode,
    pub modes: Vec<SavedNagaV2WheelStage>,
    pub acceleration: bool,
    pub browser_detection: bool,
    pub high_resolution: bool,
    pub browsing_apps: Vec<SavedNagaV2WheelApp>,
    pub custom: SavedNagaV2WheelCustom,
}

impl SavedNagaV2Wheel {
    pub(super) fn is_valid(&self) -> bool {
        self.modes.len() == 6
            && self
                .modes
                .iter()
                .map(|stage| stage.mode)
                .collect::<BTreeSet<_>>()
                .len()
                == 6
            && self
                .modes
                .iter()
                .any(|stage| stage.enabled && stage.mode == self.active_mode)
            && self.custom.up.is_valid()
            && self.custom.down.is_valid()
            && self.browsing_apps.len() <= 512
            && self.browsing_apps.iter().all(|app| {
                !app.name.is_empty()
                    && app.name.len() <= 1024
                    && !app.name.contains('\0')
                    && !app.path.is_empty()
                    && app.path.len() <= 32768
                    && !app.path.contains('\0')
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NagaV2WheelMode {
    #[serde(alias = "SW_STANDARD")]
    Standard,
    #[serde(alias = "SW_DISTINCT")]
    Distinct,
    #[serde(alias = "SW_ULTRA_FINE")]
    Fine,
    #[serde(alias = "SW_ADAPTIVE")]
    Adaptive,
    #[serde(alias = "SW_SMOOTH_SCROLL")]
    Smooth,
    #[serde(alias = "SW_CUSTOM")]
    Custom,
}

impl NagaV2WheelMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Distinct => "Firm detents",
            Self::Fine => "Fine detents",
            Self::Adaptive => "Adaptive",
            Self::Smooth => "Smooth",
            Self::Custom => "Custom",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedNagaV2WheelStage {
    pub mode: NagaV2WheelMode,
    pub enabled: bool,
}

/// Windows application identity carried as profile data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedNagaV2WheelApp {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedNagaV2WheelCustom {
    pub linked: bool,
    pub up: SavedNagaV2WheelDirection,
    pub down: SavedNagaV2WheelDirection,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedNagaV2WheelDirection {
    #[serde(alias = "scrollTension")]
    pub tension: u8,
    #[serde(alias = "scrollSteps")]
    pub steps: u8,
    pub coordinates: SavedNagaV2WheelCoordinates,
}

impl SavedNagaV2WheelDirection {
    fn is_valid(&self) -> bool {
        self.tension <= 100 && (8..=96).contains(&self.steps) && self.coordinates.is_valid()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedNagaV2WheelCoordinates {
    #[serde(alias = "pLeft")]
    pub left: SavedNagaV2WheelPoint,
    #[serde(alias = "pMidLeft")]
    pub mid_left: SavedNagaV2WheelPoint,
    #[serde(alias = "pMid")]
    pub middle: SavedNagaV2WheelPoint,
    #[serde(alias = "pMidRight")]
    pub mid_right: SavedNagaV2WheelPoint,
    #[serde(alias = "pRight")]
    pub right: SavedNagaV2WheelPoint,
}

impl SavedNagaV2WheelCoordinates {
    fn is_valid(&self) -> bool {
        use NagaV2WheelPointId::{Left, MidLeft, MidRight, Middle, Right};
        [
            (&self.left, Left),
            (&self.mid_left, MidLeft),
            (&self.middle, Middle),
            (&self.mid_right, MidRight),
            (&self.right, Right),
        ]
        .into_iter()
        .all(|(point, position)| point.id.is_none_or(|id| id == position))
    }
}

/// The renderer adds these identifiers when it serialises its canvas points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NagaV2WheelPointId {
    #[serde(rename = "pLeft")]
    Left,
    #[serde(rename = "pMidLeft")]
    MidLeft,
    #[serde(rename = "pMid")]
    Middle,
    #[serde(rename = "pMidRight")]
    MidRight,
    #[serde(rename = "pRight")]
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedNagaV2WheelPoint {
    pub x: Number,
    pub y: Number,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<NagaV2WheelPointId>,
    #[serde(default, alias = "isFixed", skip_serializing_if = "Option::is_none")]
    pub fixed: Option<bool>,
    #[serde(default, alias = "isFill", skip_serializing_if = "Option::is_none")]
    pub fill: Option<bool>,
}
