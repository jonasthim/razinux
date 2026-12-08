//! Multi-device workspace intent. Pre-1.0 data shapes are not compatibility guarantees.
use crate::{
    device::DeviceId,
    settings::{DeviceSettings, MouseAction},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedProfile {
    pub id: uuid::Uuid,
    pub name: String,
    pub description: String,
    pub devices: BTreeMap<DeviceId, DeviceSettings>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppRule {
    pub label: String,
    pub window_class: String,
    pub profile: uuid::Uuid,
    pub enabled: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunMode {
    Once,
    WhileHeld,
    Toggle,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepAction {
    KeyDown(String),
    KeyUp(String),
    MouseDown(MouseAction),
    MouseUp(MouseAction),
    Delay(u32),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroStep {
    pub at_ms: u32,
    pub action: StepAction,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Macro {
    pub id: uuid::Uuid,
    pub name: String,
    pub steps: Vec<MacroStep>,
    pub run: RunMode,
    pub speed_pct: u16,
    pub keep_delays: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportDirection {
    ToDevice,
    FromDevice,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub at_ms: u64,
    pub direction: ReportDirection,
    pub bytes: Vec<u8>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub at_ms: u64,
    pub label: String,
    pub report_indices: Vec<usize>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capture {
    pub device: DeviceId,
    pub reports: Vec<Report>,
    pub marks: Vec<Mark>,
}
