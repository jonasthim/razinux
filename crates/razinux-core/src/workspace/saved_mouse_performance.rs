use super::{
    BASILISK_V3_MODEL, DUAL_RATE_MOUSE_MAX_STAGES, ImportedMouseProfile, MOUSE_STANDARD_POLLING_HZ,
    SavedMouseModel, SavedMousePerformance, SavedMouseScrollWheel, SavedNagaV2Wheel,
    VIPER_MINI_MODEL,
};
use crate::{
    device::Range,
    settings::{LiftOff, Sensitivity, Sensor},
};
use razinux_protocol::naga_pro::stages;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedMousePerformanceLimits {
    pub dpi: Range,
    /// A separate slider increment when the reference numeric field accepts finer values.
    pub dpi_slider_step: Option<u16>,
    /// Measured range for models that have a separate single-stage mode.
    pub single_dpi_range: Option<Range>,
    pub max_stages: usize,
    pub separate_xy: bool,
    pub polling_hz: &'static [u16],
    pub wireless_polling_hz: &'static [u16],
    pub wireless_polling_optional: bool,
    pub scroll_wheel: bool,
    pub naga_v2_wheel: bool,
    pub rotation: bool,
    pub dynamic_sensitivity: bool,
    pub in_game_polling: bool,
    pub switch_dpi_stages: bool,
    pub minimum_visible_stages: Option<usize>,
    pub lift_off: &'static [LiftOff],
}

pub(crate) const NAGA_WIRED_PROFILE_LIMITS: SavedMousePerformanceLimits =
    SavedMousePerformanceLimits {
        dpi: Range {
            min: stages::DPI_MIN,
            max: stages::DPI_MAX,
            step: stages::DPI_STEP,
        },
        dpi_slider_step: None,
        single_dpi_range: None,
        max_stages: 5,
        separate_xy: true,
        polling_hz: &MOUSE_STANDARD_POLLING_HZ,
        wireless_polling_hz: &[],
        wireless_polling_optional: false,
        scroll_wheel: false,
        naga_v2_wheel: false,
        rotation: false,
        dynamic_sensitivity: false,
        in_game_polling: false,
        switch_dpi_stages: false,
        minimum_visible_stages: None,
        lift_off: &[LiftOff::Low, LiftOff::Medium, LiftOff::High],
    };
pub(crate) const VIPER_MINI_WIRED_PROFILE_LIMITS: SavedMousePerformanceLimits =
    SavedMousePerformanceLimits {
        dpi: Range {
            min: 200,
            max: 8_500,
            step: 100,
        },
        separate_xy: false,
        lift_off: &[],
        ..NAGA_WIRED_PROFILE_LIMITS
    };
pub(crate) const BASILISK_V3_WIRED_PROFILE_LIMITS: SavedMousePerformanceLimits =
    SavedMousePerformanceLimits {
        dpi: Range {
            min: 100,
            max: 26_000,
            step: 50,
        },
        scroll_wheel: true,
        lift_off: &[],
        ..NAGA_WIRED_PROFILE_LIMITS
    };

impl SavedMousePerformanceLimits {
    pub(super) fn for_application_mouse(product: u32) -> Option<Self> {
        let model = SavedMouseModel::application_profile_product(product)?;
        Some(Self {
            dpi: model.dpi_range(),
            single_dpi_range: Some(Range {
                min: 400,
                max: 6400,
                step: 50,
            }),
            polling_hz: model.wired_profile_rates(),
            wireless_polling_hz: model.wireless_profile_rates(),
            separate_xy: false,
            switch_dpi_stages: true,
            minimum_visible_stages: Some(2),
            lift_off: &[],
            ..NAGA_WIRED_PROFILE_LIMITS
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedMousePerformanceSettings {
    pub sensitivity: Sensitivity,
    pub polling_hz: u16,
    pub dual_rate: Option<SavedMousePerformance>,
    pub scroll_wheel: Option<SavedMouseScrollWheel>,
    pub naga_v2_wheel: Option<Box<SavedNagaV2Wheel>>,
    pub sensor: Option<Sensor>,
}

impl SavedMousePerformanceSettings {
    pub fn valid_for(&self, limits: SavedMousePerformanceLimits) -> bool {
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
            && (limits.scroll_wheel || self.scroll_wheel.is_none())
            && self
                .naga_v2_wheel
                .as_ref()
                .is_none_or(|wheel| limits.naga_v2_wheel && wheel.is_valid())
            && self
                .sensor
                .as_ref()
                .is_none_or(|sensor| limits.lift_off.contains(&sensor.lift_off))
            && match &self.dual_rate {
                None => limits.wireless_polling_hz.is_empty(),
                Some(settings) => {
                    (limits.separate_xy || settings.dpi[0] == settings.dpi[1])
                        && settings.wireless_polling_hz.map_or_else(
                            || {
                                limits.wireless_polling_hz.is_empty()
                                    || limits.wireless_polling_optional
                            },
                            |rate| limits.wireless_polling_hz.contains(&rate),
                        )
                        && settings
                            .rotation
                            .is_none_or(|rotation| limits.rotation && rotation.is_valid())
                        && settings
                            .dynamic_sensitivity
                            .as_ref()
                            .is_none_or(|curve| limits.dynamic_sensitivity && curve.is_valid())
                        && settings.in_game_polling.is_none_or(|game| {
                            limits.in_game_polling
                                && game.valid_for(limits.polling_hz, limits.wireless_polling_hz)
                        })
                        && settings.valid_dpi_bank(&self.sensitivity, limits.dpi)
                        && limits.single_dpi_range.is_none_or(|range| {
                            settings.dpi_stages_enabled
                                || self
                                    .sensitivity
                                    .stages
                                    .iter()
                                    .flatten()
                                    .all(|&dpi| range.contains(dpi))
                        })
                }
            }
    }

    /// Change the visibility of an existing stage, preserving its stored values.
    pub fn set_stage_visibility(
        &mut self,
        limits: SavedMousePerformanceLimits,
        index: usize,
        visible: bool,
    ) -> bool {
        let Some(minimum) = limits.minimum_visible_stages else {
            return false;
        };
        let Some(bank) = self
            .dual_rate
            .as_mut()
            .filter(|bank| bank.dpi_stages_enabled)
        else {
            return false;
        };
        let rows = &mut bank.visible_dpi_stages;
        if rows.get(index) != Some(&!visible)
            || (!visible && rows.iter().filter(|&&row| row).count() <= minimum.max(1))
        {
            return false;
        }
        rows[index] = visible;
        if !visible && self.sensitivity.active == index {
            self.sensitivity.active = (index + 1..rows.len())
                .chain(0..index)
                .find(|&next| rows[next])
                .expect("visible stage count checked before hiding");
        }
        true
    }

    /// Keep the standalone DPI and the stage topology on profiles without a mapped editor.
    pub fn permits_edit(&self, edited: &Self, limits: SavedMousePerformanceLimits) -> bool {
        if !edited.valid_for(limits)
            || self.scroll_wheel.is_some() != edited.scroll_wheel.is_some()
            || self.naga_v2_wheel.is_some() != edited.naga_v2_wheel.is_some()
        {
            return false;
        }
        match (&self.dual_rate, &edited.dual_rate) {
            (None, None) => true,
            (Some(saved), Some(next)) => {
                if limits.single_dpi_range.is_some() {
                    return saved.dpi == next.dpi
                        && self.sensitivity.stages.len() == edited.sensitivity.stages.len()
                        && next.visible_dpi_stages.iter().filter(|&&row| row).count() >= 2
                        && next.visible_dpi_stages.get(edited.sensitivity.active) == Some(&true)
                        && next.independent_dpi_stages.is_none()
                        && next.wireless_polling_hz.is_some();
                }
                saved.dpi == next.dpi
                    && (saved.wireless_polling_hz.is_none() || next.wireless_polling_hz.is_some())
                    && (saved.in_game_polling.is_none() || next.in_game_polling.is_some())
                    && (limits.switch_dpi_stages
                        || saved.dpi_stages_enabled == next.dpi_stages_enabled)
                    && (saved.visible_dpi_stages == next.visible_dpi_stages
                        || limits.minimum_visible_stages.is_some_and(|minimum| {
                            saved.dpi_stages_enabled
                                && next.dpi_stages_enabled
                                && saved.visible_dpi_stages.len() == next.visible_dpi_stages.len()
                                && next.visible_dpi_stages.iter().filter(|&&row| row).count()
                                    >= minimum
                        }))
                    && saved.independent_dpi_stages.is_some()
                        == next.independent_dpi_stages.is_some()
                    && if saved.dpi_stages_enabled || limits.switch_dpi_stages {
                        saved
                            .visible_dpi_stages
                            .iter()
                            .enumerate()
                            .all(|(index, visible)| {
                                *visible
                                    || (limits.minimum_visible_stages.is_some()
                                        && saved.dpi_stages_enabled)
                                    || (limits.switch_dpi_stages
                                        && !saved.dpi_stages_enabled
                                        && !next.dpi_stages_enabled
                                        && index == self.sensitivity.active
                                        && index == edited.sensitivity.active)
                                    || (self.sensitivity.stages.get(index)
                                        == edited.sensitivity.stages.get(index)
                                        && saved
                                            .independent_dpi_stages
                                            .as_ref()
                                            .and_then(|modes| modes.get(index))
                                            == next
                                                .independent_dpi_stages
                                                .as_ref()
                                                .and_then(|modes| modes.get(index)))
                            })
                    } else {
                        self.sensitivity == edited.sensitivity
                            && saved.independent_dpi_stages == next.independent_dpi_stages
                    }
            }
            _ => false,
        }
    }
}

impl SavedMousePerformance {
    pub(super) fn valid_dpi_bank(&self, sensitivity: &Sensitivity, dpi: Range) -> bool {
        self.visible_dpi_stages.len() == sensitivity.stages.len()
            && self.independent_dpi_stages.as_ref().is_none_or(|modes| {
                modes.len() == sensitivity.stages.len()
                    && sensitivity.separate_xy == modes.contains(&true)
                    && modes
                        .iter()
                        .zip(&sensitivity.stages)
                        .all(|(&independent, [x, y])| independent || x == y)
            })
            && (!self.dpi_stages_enabled
                || self.visible_dpi_stages.get(sensitivity.active) == Some(&true))
            && self.dpi.iter().all(|&value| dpi.contains(value))
    }
}

impl ImportedMouseProfile {
    pub fn displayed_dpi(&self) -> Option<[u16; 2]> {
        let performance = self.performance.as_ref()?;
        let stage_dpi = performance.dpi_stages_enabled
            || SavedMouseModel::from_profile(self)
                .is_some_and(SavedMouseModel::supports_saved_advanced_performance);
        if stage_dpi {
            self.sensitivity
                .as_ref()?
                .stages
                .get(self.sensitivity.as_ref()?.active)
                .copied()
        } else {
            Some(performance.dpi)
        }
    }

    pub fn editable_performance(
        &self,
    ) -> Option<(SavedMousePerformanceLimits, SavedMousePerformanceSettings)> {
        let limits = if self.performance.is_some() {
            let model = SavedMouseModel::from_profile(self)?;
            SavedMousePerformanceLimits {
                dpi: model.dpi_range(),
                dpi_slider_step: matches!(model, SavedMouseModel::Lancehead).then_some(100),
                separate_xy: model.supports_separate_xy(),
                max_stages: DUAL_RATE_MOUSE_MAX_STAGES,
                polling_hz: model.wired_profile_rates(),
                wireless_polling_hz: model.wireless_profile_rates(),
                wireless_polling_optional: model.wireless_rate_optional(),
                naga_v2_wheel: matches!(model, SavedMouseModel::NagaV2Pro),
                rotation: model.supports_saved_rotation_and_game_polling(),
                dynamic_sensitivity: model.supports_saved_advanced_performance(),
                in_game_polling: model.supports_saved_rotation_and_game_polling(),
                switch_dpi_stages: model.supports_saved_advanced_performance(),
                minimum_visible_stages: self.source_product_id.map(|_| 2),
                lift_off: &[],
                ..NAGA_WIRED_PROFILE_LIMITS
            }
        } else if self.is_naga() {
            NAGA_WIRED_PROFILE_LIMITS
        } else if self.model.eq_ignore_ascii_case(VIPER_MINI_MODEL) {
            VIPER_MINI_WIRED_PROFILE_LIMITS
        } else if self.model.eq_ignore_ascii_case(BASILISK_V3_MODEL) {
            BASILISK_V3_WIRED_PROFILE_LIMITS
        } else {
            return None;
        };
        let saved = SavedMousePerformanceSettings {
            sensitivity: self.sensitivity.clone()?,
            polling_hz: self.polling_hz?,
            dual_rate: self.performance.clone(),
            scroll_wheel: self.scroll_wheel,
            naga_v2_wheel: self.naga_v2_wheel.clone().map(Box::new),
            sensor: self.sensor.clone(),
        };
        saved.valid_for(limits).then_some((limits, saved))
    }
}
