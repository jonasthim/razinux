use razinux_protocol::haptic_wheel25::{
    CompiledCustomMode, Curve, Error as WheelProtocolError, Modes, Preset,
};
use serde::{Deserialize, Serialize};
use serde_json::Number;
use std::collections::BTreeSet;

const MAX_BROWSING_APPS: usize = 512;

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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub browsing_window_classes: Vec<String>,
    pub custom: SavedNagaV2WheelCustom,
}

/// Events accepted by the imported Synapse browsing-mode policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NagaV2BrowserEvent<'a> {
    /// A reported Windows executable name. A Linux window class is a separate identity.
    ForegroundProcess(&'a str),
    /// A Linux window class sampled by the desktop observer. An empty sample means no active class.
    ForegroundWindowClass(Option<&'a str>),
    /// The browsing-mode preference has been saved.
    PreferenceSaved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NagaV2BrowserAppError {
    InvalidExecutable,
    InvalidWindowClass,
    AlreadyListed,
    ListFull,
}

impl SavedNagaV2Wheel {
    /// Add one executable to the saved vendor list. Application resolution on
    /// Linux is independent of these imported Windows identities.
    pub fn add_browsing_app(&mut self, path: &str) -> Result<(), NagaV2BrowserAppError> {
        let file_name = path.rsplit('\\').next().unwrap_or_default();
        let name = file_name.replacen(".exe", "", 1);
        let app = SavedNagaV2WheelApp {
            name,
            path: path.into(),
        };
        if !app.is_valid()
            || path.contains(['\n', '\r'])
            || !file_name.rsplit_once('.').is_some_and(|(stem, extension)| {
                !stem.trim().is_empty() && extension.eq_ignore_ascii_case("exe")
            })
        {
            return Err(NagaV2BrowserAppError::InvalidExecutable);
        }
        let path_key = browser_app_key(&app.path);
        let name_key = browser_app_key(&app.name);
        if self.browsing_apps.iter().any(|existing| {
            browser_app_key(&existing.path) == path_key
                || browser_app_key(&existing.name) == name_key
        }) {
            return Err(NagaV2BrowserAppError::AlreadyListed);
        }
        if self.browsing_apps.len() >= MAX_BROWSING_APPS {
            return Err(NagaV2BrowserAppError::ListFull);
        }
        self.browsing_apps.push(app);
        Ok(())
    }

    /// Store the literal class reported by the Linux window system.
    pub fn add_browsing_window_class(&mut self, class: &str) -> Result<(), NagaV2BrowserAppError> {
        if !valid_window_class(class) {
            return Err(NagaV2BrowserAppError::InvalidWindowClass);
        }
        if self
            .browsing_window_classes
            .iter()
            .any(|entry| entry == class)
        {
            return Err(NagaV2BrowserAppError::AlreadyListed);
        }
        if self.browsing_window_classes.len() >= MAX_BROWSING_APPS {
            return Err(NagaV2BrowserAppError::ListFull);
        }
        self.browsing_window_classes.push(class.into());
        Ok(())
    }

    /// Prepare the enabled rotation in its saved order for a device apply.
    pub fn device_modes(&self) -> Result<Modes, WheelProtocolError> {
        Modes::new(
            self.active_mode.into(),
            self.modes
                .iter()
                .filter(|stage| stage.enabled)
                .map(|stage| stage.mode.into())
                .collect(),
        )
    }

    /// Return the desired device flag when this event calls for an update.
    pub fn browser_mode_target(&self, event: NagaV2BrowserEvent<'_>) -> Option<bool> {
        match event {
            NagaV2BrowserEvent::PreferenceSaved => (!self.browser_detection).then_some(false),
            NagaV2BrowserEvent::ForegroundProcess(name) if self.browser_detection => {
                let process = name.to_lowercase();
                Some(self.browsing_apps.iter().any(|app| {
                    let path = browser_app_key(&app.path);
                    path.rsplit('\\').next() == Some(process.as_str())
                }))
            }
            NagaV2BrowserEvent::ForegroundWindowClass(class) if self.browser_detection => {
                Some(class.is_some_and(|class| {
                    self.browsing_window_classes
                        .iter()
                        .any(|entry| entry == class)
                }))
            }
            NagaV2BrowserEvent::ForegroundProcess(_)
            | NagaV2BrowserEvent::ForegroundWindowClass(_) => None,
        }
    }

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
            && self.browsing_apps.len() <= MAX_BROWSING_APPS
            && self.browsing_apps.iter().all(SavedNagaV2WheelApp::is_valid)
            && self.browsing_window_classes.len() <= MAX_BROWSING_APPS
            && self
                .browsing_window_classes
                .iter()
                .all(|class| valid_window_class(class))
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

impl From<NagaV2WheelMode> for Preset {
    fn from(mode: NagaV2WheelMode) -> Self {
        match mode {
            NagaV2WheelMode::Standard => Self::Standard,
            NagaV2WheelMode::Distinct => Self::Distinct,
            NagaV2WheelMode::Fine => Self::Fine,
            NagaV2WheelMode::Adaptive => Self::Adaptive,
            NagaV2WheelMode::Smooth => Self::Smooth,
            NagaV2WheelMode::Custom => Self::Custom,
        }
    }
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

impl SavedNagaV2WheelApp {
    fn is_valid(&self) -> bool {
        !self.name.is_empty()
            && self.name.len() <= 1024
            && !self.name.contains('\0')
            && !self.path.is_empty()
            && self.path.len() <= 32768
            && !self.path.contains('\0')
    }
}

fn valid_window_class(class: &str) -> bool {
    super::validation::text(class, 512, false)
}

fn browser_app_key(value: &str) -> String {
    value.replace(' ', "").to_lowercase()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedNagaV2WheelCustom {
    pub linked: bool,
    pub up: SavedNagaV2WheelDirection,
    pub down: SavedNagaV2WheelDirection,
}

impl SavedNagaV2WheelCustom {
    /// Compile both saved canvas curves for the device's custom stage.
    pub fn compile_device_mode(&self) -> Result<CompiledCustomMode, WheelProtocolError> {
        CompiledCustomMode::compile(self.up.curve()?, self.down.curve()?, self.linked)
    }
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
    pub const MAX_TENSION: u8 = 100;
    pub const MIN_STEPS: u8 = 8;
    pub const MAX_STEPS: u8 = 96;

    fn curve(&self) -> Result<Curve, WheelProtocolError> {
        let saved = &self.coordinates;
        let points = [
            &saved.left,
            &saved.mid_left,
            &saved.middle,
            &saved.mid_right,
            &saved.right,
        ];
        let mut coordinates = [[0.0; 2]; 5];
        for (point, output) in points.into_iter().zip(&mut coordinates) {
            *output = [
                point.x.as_f64().ok_or(WheelProtocolError::Value)?,
                point.y.as_f64().ok_or(WheelProtocolError::Value)?,
            ];
        }
        Ok(Curve {
            steps: self.steps,
            tension: self.tension,
            coordinates,
        })
    }

    fn is_valid(&self) -> bool {
        self.tension <= Self::MAX_TENSION
            && (Self::MIN_STEPS..=Self::MAX_STEPS).contains(&self.steps)
            && self.coordinates.is_valid()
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NagaV2WheelDirection {
    Up,
    Down,
}

impl SavedNagaV2Wheel {
    pub fn select_mode(&mut self, mode: NagaV2WheelMode) {
        if self
            .modes
            .iter()
            .any(|entry| entry.mode == mode && entry.enabled)
        {
            self.active_mode = mode;
        }
    }

    pub fn enable_mode(&mut self, index: usize, enabled: bool) {
        let Some(stage) = self.modes.get(index) else {
            return;
        };
        if !enabled && stage.mode == self.active_mode {
            let Some(next) = self.modes[index + 1..]
                .iter()
                .chain(&self.modes[..index])
                .find(|other| other.enabled)
            else {
                return;
            };
            self.active_mode = next.mode;
        }
        self.modes[index].enabled = enabled;
    }

    pub fn move_mode(&mut self, from: usize, to: usize) {
        if from < self.modes.len() && to < self.modes.len() {
            let mode = self.modes.remove(from);
            self.modes.insert(to, mode);
        }
    }
}

impl SavedNagaV2WheelCustom {
    pub fn direction(&self, direction: NagaV2WheelDirection) -> &SavedNagaV2WheelDirection {
        match direction {
            NagaV2WheelDirection::Up => &self.up,
            NagaV2WheelDirection::Down => &self.down,
        }
    }

    pub fn set_linked(&mut self, linked: bool, baseline: &Self) {
        if linked && !self.linked {
            self.down.tension = baseline.up.tension;
            self.down.steps = baseline.up.steps;
            self.down.coordinates = self.up.coordinates.mirrored();
        }
        self.linked = linked;
    }

    pub fn set_tension(&mut self, direction: NagaV2WheelDirection, tension: u8) {
        if tension <= SavedNagaV2WheelDirection::MAX_TENSION {
            self.edit_direction(direction, |wheel| wheel.tension = tension);
        }
    }

    pub fn set_steps(&mut self, direction: NagaV2WheelDirection, steps: u8) {
        if (SavedNagaV2WheelDirection::MIN_STEPS..=SavedNagaV2WheelDirection::MAX_STEPS)
            .contains(&steps)
        {
            self.edit_direction(direction, |wheel| wheel.steps = steps);
        }
    }

    fn edit_direction(
        &mut self,
        direction: NagaV2WheelDirection,
        edit: impl Fn(&mut SavedNagaV2WheelDirection),
    ) {
        if self.linked || direction == NagaV2WheelDirection::Up {
            edit(&mut self.up);
        }
        if self.linked || direction == NagaV2WheelDirection::Down {
            edit(&mut self.down);
        }
    }

    pub fn move_point(
        &mut self,
        direction: NagaV2WheelDirection,
        point: NagaV2WheelPointId,
        x: f64,
        y: f64,
    ) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        if self.linked {
            self.up.coordinates.move_point(point, x, y);
            self.down.coordinates = self.up.coordinates.mirrored();
        } else {
            match direction {
                NagaV2WheelDirection::Up => self.up.coordinates.move_point(point, x, y),
                NagaV2WheelDirection::Down => self.down.coordinates.move_point(point, x, y),
            }
        }
    }
}

impl NagaV2WheelPointId {
    pub const POINTS: [(Self, &'static str); 5] = [
        (Self::Left, "Start"),
        (Self::MidLeft, "Start handle"),
        (Self::Middle, "Middle"),
        (Self::MidRight, "End handle"),
        (Self::Right, "End"),
    ];

    pub const fn x_range(self) -> Option<std::ops::RangeInclusive<f64>> {
        match self {
            Self::Left | Self::Right => None,
            Self::MidLeft => Some(0.0..=514.8),
            Self::Middle | Self::MidRight => Some(5.2..=514.8),
        }
    }

    pub const fn y_range(self) -> std::ops::RangeInclusive<f64> {
        match self {
            Self::Left | Self::Right => 16.5..=330.0,
            Self::MidLeft | Self::MidRight => 3.3..=316.8,
            Self::Middle => 0.0..=313.5,
        }
    }
}

impl SavedNagaV2WheelCoordinates {
    pub const WIDTH: f64 = 520.0;
    pub const HEIGHT: f64 = 330.0;

    pub fn point(&self, id: NagaV2WheelPointId) -> &SavedNagaV2WheelPoint {
        match id {
            NagaV2WheelPointId::Left => &self.left,
            NagaV2WheelPointId::MidLeft => &self.mid_left,
            NagaV2WheelPointId::Middle => &self.middle,
            NagaV2WheelPointId::MidRight => &self.mid_right,
            NagaV2WheelPointId::Right => &self.right,
        }
    }

    fn mirrored(&self) -> Self {
        use NagaV2WheelPointId::{Left, MidLeft, MidRight, Middle, Right};
        let flip = |point: &SavedNagaV2WheelPoint, id| {
            let mut next = point.clone();
            next.x = point_number(Self::WIDTH - point.position()[0]);
            next.id = Some(id);
            next
        };
        Self {
            left: flip(&self.right, Left),
            mid_left: flip(&self.mid_right, MidLeft),
            middle: flip(&self.middle, Middle),
            mid_right: flip(&self.mid_left, MidRight),
            right: flip(&self.left, Right),
        }
    }

    fn move_point(&mut self, id: NagaV2WheelPointId, x: f64, y: f64) {
        use NagaV2WheelPointId::{Left, MidLeft, MidRight, Middle, Right};
        let [
            [x0, mut y0],
            [mut x1, mut y1],
            [mut x2, mut y2],
            [mut x3, mut y3],
            [x4, mut y4],
        ] = NagaV2WheelPointId::POINTS.map(|(point, _)| self.point(point).position());
        let y_limits = id.y_range();
        let y = y.clamp(*y_limits.start(), *y_limits.end());
        let x = id
            .x_range()
            .filter(|_| self.point(id).fixed != Some(true))
            .map_or(self.point(id).position()[0], |range| {
                x.clamp(*range.start(), *range.end())
            });
        match id {
            Left => {
                y0 = y;
                y1 = y1.min(y);
                y2 = y2.min(y);
            }
            MidLeft => {
                x1 = x;
                x2 = x2.max(x);
                x3 = x3.max(x);
                y1 = y;
                y2 = y2.min(y);
                y0 = y0.max(y);
            }
            Middle => {
                x1 = x1.min(x);
                x2 = x;
                x3 = x3.max(x);
                y0 = y0.max(y);
                y1 = y1.max(y);
                y2 = y;
                y3 = y3.max(y);
                y4 = y4.max(y);
            }
            MidRight => {
                x1 = x1.min(x);
                x2 = x2.min(x);
                x3 = x;
                y2 = y2.min(y);
                y3 = y;
                y4 = y4.max(y);
            }
            Right => {
                y2 = y2.min(y);
                y3 = y3.min(y);
                y4 = y;
            }
        }
        for (point, id, x, y) in [
            (&mut self.left, Left, x0, y0),
            (&mut self.mid_left, MidLeft, x1, y1),
            (&mut self.middle, Middle, x2, y2),
            (&mut self.mid_right, MidRight, x3, y3),
            (&mut self.right, Right, x4, y4),
        ] {
            point.x = point_number(x);
            point.y = point_number(y);
            point.id = Some(id);
        }
    }
}

impl SavedNagaV2WheelPoint {
    pub fn position(&self) -> [f64; 2] {
        [
            self.x.as_f64().expect("finite JSON coordinate"),
            self.y.as_f64().expect("finite JSON coordinate"),
        ]
    }
}

fn point_number(value: f64) -> Number {
    Number::from_f64(value).expect("finite wheel coordinate")
}
