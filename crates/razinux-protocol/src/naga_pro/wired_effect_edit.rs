//! Firmware effect transactions checked against complete wired Naga Pro observations.
#[cfg(feature = "naga-wired-wheel-lighting-trial")]
use super::wired_lighting_edit::WiredBrightnessEdit;
use super::{
    Error as CommandError, Query, Response,
    effects::{EffectReport, RegionEffects},
    lighting::Observation,
    wired_edit::{ApplyError, ExchangeError, query},
    wired_lighting_edit::{BrightnessReadback, BrightnessTarget, read_in_context},
};
use crate::{
    frame25::{Protocol25Encoder, decode_reply},
    protocol25::CommandStatus,
};
use std::num::NonZeroU8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirmwareEffect {
    Off,
    Static([u8; 3]),
    Spectrum,
}

impl FirmwareEffect {
    pub(super) fn parse(report: &EffectReport) -> Option<Self> {
        if [report.returned_profile, report.flags, report.rate] != [0, 0, 0] {
            return None;
        }
        match (
            report.effect_id,
            report.colour_count,
            report.trailing_bytes.as_slice(),
        ) {
            (0, 0, [0, 0, 0, 0, 0, 0]) => Some(Self::Off),
            (1, 1, [r, g, b, 0, 0, 0]) => Some(Self::Static([*r, *g, *b])),
            (3, 0, [0, 0, 0, 0, 0, 0]) => Some(Self::Spectrum),
            _ => None,
        }
    }

    fn components(self) -> (u8, Option<[u8; 3]>) {
        match self {
            Self::Off => (0, None),
            Self::Static(colour) => (1, Some(colour)),
            Self::Spectrum => (3, None),
        }
    }

    fn report(self) -> EffectReport {
        let (effect_id, colour) = self.components();
        let [r, g, b] = colour.unwrap_or_default();
        EffectReport {
            returned_profile: 0,
            effect_id,
            flags: 0,
            rate: 0,
            colour_count: u8::from(colour.is_some()),
            trailing_bytes: vec![r, g, b, 0, 0, 0],
        }
    }

    fn encode(
        self,
        region: NonZeroU8,
        encoder: &mut Protocol25Encoder,
    ) -> Result<[u8; 90], crate::frame25::EncodeError> {
        let (effect_id, colour) = self.components();
        let [r, g, b] = colour.unwrap_or_default();
        let count = u8::from(colour.is_some());
        let payload = [1, region.get(), effect_id, 0, 0, count, r, g, b];
        encoder.encode([80, 0x0f, 0x02], &payload, Some(6 + 3 * count))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    UnknownRegion,
    UnsupportedEffect,
    UnsupportedBaseline,
    Unchanged,
    ChangedAfterApply,
}

/// The brightness and effect observations share the measured operating context.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "naga-wired-wheel-lighting-trial",
    derive(serde::Serialize, serde::Deserialize)
)]
#[cfg_attr(
    feature = "naga-wired-wheel-lighting-trial",
    serde(deny_unknown_fields)
)]
pub struct WiredEffectSnapshot {
    brightness: Observation,
    effects: Vec<RegionEffects>,
}

impl WiredEffectSnapshot {
    pub fn read<E>(
        encoder: &mut Protocol25Encoder,
        exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<Self, ExchangeError<E>> {
        Self::read_with_brightness(BrightnessReadback::Stored, encoder, exchange)
    }

    fn read_with_brightness<E>(
        brightness_readback: BrightnessReadback,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<Self, ExchangeError<E>> {
        if query(Query::FirmwareVersion {}, encoder, &mut exchange)?
            != (Response::Firmware { major: 2, minor: 1 })
        {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
        let state = read_in_context(
            BrightnessTarget::NagaPro,
            true,
            brightness_readback,
            encoder,
            &mut exchange,
        )?;
        if state
            .live_brightness
            .as_ref()
            .is_some_and(|live| live != &state.brightness)
        {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
        let effects = state.effects.ok_or(ExchangeError::UnexpectedDeviceState)?;
        if effects.is_empty() {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
        Ok(Self {
            brightness: state.brightness,
            effects,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct WiredEffectEdit {
    region: NonZeroU8,
    original: FirmwareEffect,
    replacement: FirmwareEffect,
    baseline: WiredEffectSnapshot,
    expected: WiredEffectSnapshot,
}

impl WiredEffectEdit {
    pub fn new(
        baseline: &WiredEffectSnapshot,
        region: NonZeroU8,
        replacement: FirmwareEffect,
    ) -> Result<Self, PlanError> {
        let mut expected = baseline.clone();
        let sample = expected
            .effects
            .iter_mut()
            .find(|sample| sample.region.id == region)
            .ok_or(PlanError::UnknownRegion)?;
        if sample.selector_zero != sample.selector_one {
            return Err(PlanError::UnsupportedBaseline);
        }
        let original =
            FirmwareEffect::parse(&sample.selector_one).ok_or(PlanError::UnsupportedBaseline)?;
        let report = replacement.report();
        if !sample.available_ids.contains(&report.effect_id)
            || !sample
                .available_ids
                .contains(&sample.selector_one.effect_id)
        {
            return Err(PlanError::UnsupportedEffect);
        }
        if replacement == original {
            return Err(PlanError::Unchanged);
        }
        sample.selector_zero = report.clone();
        sample.selector_one = report;
        Ok(Self {
            region,
            original,
            replacement,
            baseline: baseline.clone(),
            expected,
        })
    }

    pub fn restoration(&self, applied: &WiredEffectSnapshot) -> Result<Self, PlanError> {
        if *applied != self.expected {
            return Err(PlanError::ChangedAfterApply);
        }
        Self::new(applied, self.region, self.original)
    }

    /// Attempt one SET and require fresh complete readback to confirm it.
    /// Both observed selectors, all other regions and brightness must agree.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<WiredEffectSnapshot, ApplyError<E>> {
        self.apply_after_read(encoder, exchange, |encoder, exchange| {
            WiredEffectSnapshot::read(encoder, exchange)
        })
    }

    fn apply_after_read<E, T>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: T,
        read: impl Fn(&mut Protocol25Encoder, &mut T) -> Result<WiredEffectSnapshot, ExchangeError<E>>,
    ) -> Result<WiredEffectSnapshot, ApplyError<E>>
    where
        T: FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    {
        let current = read(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        if current != self.baseline {
            return Err(ApplyError::BaselineChanged);
        }
        let request = self
            .replacement
            .encode(self.region, encoder)
            .map_err(|error| {
                ApplyError::BeforeWrite(ExchangeError::Command(CommandError::Frame(error)))
            })?;
        let bytes = exchange(&request)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Transport(error)))?;
        let reply = decode_reply(&bytes, &request)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Reply(error)))?;
        if reply.status != CommandStatus::Success {
            return Err(ApplyError::Unconfirmed(ExchangeError::Rejected(
                reply.status,
            )));
        }
        let observed = read(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        if observed != self.expected {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(observed)
    }
}

/// The two states selected for wired wheel lighting acceptance.
#[cfg(feature = "naga-wired-wheel-lighting-trial")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WheelTrialEffect {
    Off,
    Static([u8; 3]),
}

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
impl WheelTrialEffect {
    pub const fn colour(self) -> Option<[u8; 3]> {
        match self {
            Self::Off => None,
            Self::Static(colour) => Some(colour),
        }
    }

    const fn firmware_effect(self) -> FirmwareEffect {
        match self.colour() {
            None => FirmwareEffect::Off,
            Some(colour) => FirmwareEffect::Static(colour),
        }
    }
}

/// A reversible change of only the wheel effect in the observed lighting bank.
#[cfg(feature = "naga-wired-wheel-lighting-trial")]
#[derive(Debug, PartialEq, Eq)]
pub struct WiredWheelEffectTrial(WiredEffectEdit);

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
impl WiredWheelEffectTrial {
    /// Recognise the initial or edited state without accepting an unrelated change.
    pub fn current(snapshot: &WiredEffectSnapshot) -> Result<WheelTrialEffect, PlanError> {
        let [wheel, logo, backlight] = snapshot.effects.as_slice() else {
            return Err(PlanError::UnsupportedBaseline);
        };
        if !WiredBrightnessEdit::supports_wired_wheel_baseline(&snapshot.brightness) {
            return Err(PlanError::UnsupportedBaseline);
        }
        if !snapshot
            .brightness
            .samples
            .iter()
            .map(|sample| sample.region)
            .eq(snapshot.effects.iter().map(|sample| sample.region))
        {
            return Err(PlanError::UnsupportedBaseline);
        }
        let reports = [(wheel, 1), (logo, 4), (backlight, 5)];
        if reports.into_iter().any(|(sample, region)| {
            sample.region.id.get() != region
                || sample.available_ids != [0, 1, 2, 3, 5, 8]
                || sample.selector_zero != sample.selector_one
        }) || FirmwareEffect::parse(&logo.selector_one) != Some(FirmwareEffect::Off)
            || FirmwareEffect::parse(&backlight.selector_one) != Some(FirmwareEffect::Spectrum)
        {
            return Err(PlanError::UnsupportedBaseline);
        }
        match FirmwareEffect::parse(&wheel.selector_one) {
            Some(FirmwareEffect::Off) => Ok(WheelTrialEffect::Off),
            Some(FirmwareEffect::Static(colour)) => Ok(WheelTrialEffect::Static(colour)),
            _ => Err(PlanError::UnsupportedBaseline),
        }
    }

    pub fn new(
        snapshot: &WiredEffectSnapshot,
        replacement: WheelTrialEffect,
    ) -> Result<Self, PlanError> {
        Self::current(snapshot)?;
        WiredEffectEdit::new(snapshot, NonZeroU8::MIN, replacement.firmware_effect()).map(Self)
    }

    pub fn read<E>(
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<WiredEffectSnapshot, ExchangeError<E>> {
        let expected = Response::ExtendedFirmware {
            major: 2,
            minor: 1,
            internal: 0,
            reserved: 0,
        };
        if query(Query::ExtendedFirmwareVersion {}, encoder, &mut exchange)? != expected {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
        let snapshot = WiredEffectSnapshot::read_with_brightness(
            BrightnessReadback::LiveAndStored,
            encoder,
            &mut exchange,
        )?;
        if query(Query::ExtendedFirmwareVersion {}, encoder, &mut exchange)? != expected {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
        Ok(snapshot)
    }

    pub fn confirms(&self, snapshot: &WiredEffectSnapshot) -> bool {
        self.0.expected == *snapshot
    }

    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<WiredEffectSnapshot, ApplyError<E>> {
        self.0
            .apply_after_read(encoder, exchange, |encoder, exchange| {
                Self::read(encoder, exchange)
            })
    }
}
