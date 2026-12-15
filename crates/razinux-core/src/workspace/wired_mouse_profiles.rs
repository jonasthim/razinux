use super::{BASILISK_V3_MODEL, ImportedMouseProfile, MOUSE_STANDARD_POLLING_HZ, VIPER_MINI_MODEL};
use crate::{device::Range, settings::Sensitivity};
use razinux_protocol::naga_pro::stages;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedWiredMouseLimits {
    pub dpi: Range,
    pub max_stages: usize,
    pub separate_xy: bool,
    pub polling_hz: &'static [u16],
}

pub(crate) const NAGA_WIRED_PROFILE_LIMITS: SavedWiredMouseLimits = SavedWiredMouseLimits {
    dpi: Range {
        min: stages::DPI_MIN,
        max: stages::DPI_MAX,
        step: stages::DPI_STEP,
    },
    max_stages: 5,
    separate_xy: true,
    polling_hz: &MOUSE_STANDARD_POLLING_HZ,
};
pub(crate) const VIPER_MINI_WIRED_PROFILE_LIMITS: SavedWiredMouseLimits = SavedWiredMouseLimits {
    dpi: Range {
        min: 200,
        max: 8_500,
        step: 100,
    },
    separate_xy: false,
    ..NAGA_WIRED_PROFILE_LIMITS
};
pub(crate) const BASILISK_V3_WIRED_PROFILE_LIMITS: SavedWiredMouseLimits = SavedWiredMouseLimits {
    dpi: Range {
        min: 100,
        max: 26_000,
        step: 50,
    },
    ..NAGA_WIRED_PROFILE_LIMITS
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedWiredMousePerformance {
    pub sensitivity: Sensitivity,
    pub polling_hz: u16,
}

impl SavedWiredMousePerformance {
    pub fn valid_for(&self, limits: SavedWiredMouseLimits) -> bool {
        self.sensitivity.valid_stored()
            && self.sensitivity.stages.len() <= limits.max_stages
            && (limits.separate_xy || !self.sensitivity.separate_xy)
            && self
                .sensitivity
                .stages
                .iter()
                .flatten()
                .all(|&dpi| limits.dpi.contains(dpi))
            && limits.polling_hz.contains(&self.polling_hz)
    }
}

impl ImportedMouseProfile {
    /// A complete visible wired stage bank and its independently stored polling rate.
    pub fn editable_wired_performance(
        &self,
    ) -> Option<(SavedWiredMouseLimits, SavedWiredMousePerformance)> {
        if self.performance.is_some() {
            return None;
        }
        let limits = if self.is_naga() {
            NAGA_WIRED_PROFILE_LIMITS
        } else if self.model.eq_ignore_ascii_case(VIPER_MINI_MODEL) {
            VIPER_MINI_WIRED_PROFILE_LIMITS
        } else if self.model.eq_ignore_ascii_case(BASILISK_V3_MODEL) {
            BASILISK_V3_WIRED_PROFILE_LIMITS
        } else {
            return None;
        };
        let saved = SavedWiredMousePerformance {
            sensitivity: self.sensitivity.clone(),
            polling_hz: self.polling_hz,
        };
        saved.valid_for(limits).then_some((limits, saved))
    }
}
