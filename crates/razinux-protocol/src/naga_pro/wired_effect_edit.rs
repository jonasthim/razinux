//! Candidate firmware effect edits for the wired Naga Pro USB lab.
use super::{
    Error as CommandError, Query, Response,
    effects::{EffectReport, RegionEffects},
    lighting::Observation,
    wired_edit::{ApplyError, ExchangeError, query},
    wired_lighting_edit::{BrightnessTarget, read_in_context},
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
    fn parse(report: &EffectReport) -> Option<Self> {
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
pub struct WiredEffectSnapshot {
    brightness: Observation,
    effects: Vec<RegionEffects>,
}

impl WiredEffectSnapshot {
    pub fn read<E>(
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<Self, ExchangeError<E>> {
        if query(Query::FirmwareVersion {}, encoder, &mut exchange)?
            != (Response::Firmware { major: 2, minor: 1 })
        {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
        let state = read_in_context(BrightnessTarget::NagaPro, true, encoder, &mut exchange)?;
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
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<WiredEffectSnapshot, ApplyError<E>> {
        let current =
            WiredEffectSnapshot::read(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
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
        let observed =
            WiredEffectSnapshot::read(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        if observed != self.expected {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(observed)
    }
}
