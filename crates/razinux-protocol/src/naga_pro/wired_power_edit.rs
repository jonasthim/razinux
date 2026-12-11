//! Candidate power edit for the isolated wired Naga Pro lab.
//! A future transport must hold the same verified 1532:008f generation across
//! every exchange. This module has no physical-device entry point.

use super::{
    Error, Query, Response,
    wired_edit::{ApplyError, ExchangeError, query, require_mode},
};
use crate::{
    frame25::{Protocol25Encoder, decode_reply},
    protocol25::CommandStatus,
};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "setting",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum PowerSetting {
    IdleTimeout(u16),
    CriticalThreshold(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub struct WiredPowerEdit {
    baseline: PowerSetting,
    target: PowerSetting,
}

impl WiredPowerEdit {
    pub const IDLE_MINUTES: std::ops::RangeInclusive<u8> = 1..=15;
    pub const THRESHOLD_PERCENT: std::ops::RangeInclusive<u8> = 5..=100;
    pub const THRESHOLD_STEP: u8 = 5;

    /// Stage an idle timeout within the recovered UI's 1–15 minute range.
    pub fn idle_timeout(baseline_seconds: u16, target_minutes: u8) -> Option<Self> {
        let target_seconds = u16::from(target_minutes) * 60;
        (Self::IDLE_MINUTES.contains(&target_minutes) && baseline_seconds != target_seconds)
            .then_some(Self {
                baseline: PowerSetting::IdleTimeout(baseline_seconds),
                target: PowerSetting::IdleTimeout(target_seconds),
            })
    }

    /// Keep the observed byte for exact comparison and explicit restoration.
    pub fn critical_threshold(baseline_raw: u8, target_percent: u8) -> Option<Self> {
        let scaled = (u16::from(target_percent) * 255).div_ceil(100);
        let target_raw = u8::try_from(scaled).ok()?;
        (Self::THRESHOLD_PERCENT.contains(&target_percent)
            && target_percent % Self::THRESHOLD_STEP == 0
            && baseline_raw != target_raw)
            .then_some(Self {
                baseline: PowerSetting::CriticalThreshold(baseline_raw),
                target: PowerSetting::CriticalThreshold(target_raw),
            })
    }

    /// Plan a separate guarded write of the observed baseline.
    pub fn restoration(&self) -> Self {
        Self {
            baseline: self.target,
            target: self.baseline,
        }
    }

    pub fn target(&self) -> PowerSetting {
        self.target
    }

    /// Issue one SET at most. A failed or ambiguous result after SET requires
    /// a fresh observation before offering any retry.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<(), ApplyError<E>> {
        let firmware = query(Query::FirmwareVersion {}, encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?;
        if firmware != (Response::Firmware { major: 2, minor: 1 }) {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        require_mode(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        if self
            .baseline
            .read(encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?
            != self.baseline
        {
            return Err(ApplyError::BaselineChanged);
        }
        require_mode(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;

        let set = self
            .target
            .encode(encoder)
            .map_err(|error| ApplyError::BeforeWrite(ExchangeError::Command(error)))?;
        let answered = exchange(&set)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Transport(error)))?;
        let ack = decode_reply(&answered, &set)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Reply(error)))?;
        if ack.status != CommandStatus::Success {
            return Err(ApplyError::Unconfirmed(ExchangeError::Rejected(ack.status)));
        }

        let observed = self
            .target
            .read(encoder, &mut exchange)
            .map_err(ApplyError::Unconfirmed)?;
        require_mode(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        if observed != self.target {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(())
    }
}

impl PowerSetting {
    fn encode(self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], Error> {
        match self {
            Self::IdleTimeout(seconds) => {
                encoder.encode([2, 7, 0x03], &seconds.to_be_bytes(), None)
            }
            Self::CriticalThreshold(raw) => encoder.encode([1, 7, 0x01], &[raw], None),
        }
        .map_err(Error::Frame)
    }

    fn read<E>(
        self,
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<Self, ExchangeError<E>> {
        let request = match self {
            Self::IdleTimeout(_) => Query::IdleSleepTimeout {},
            Self::CriticalThreshold(_) => Query::CriticalBatteryThreshold {},
        };
        match query(request, encoder, exchange)? {
            Response::IdleSleepTimeout { seconds } => Ok(Self::IdleTimeout(seconds)),
            Response::CriticalBatteryThreshold { raw } => Ok(Self::CriticalThreshold(raw)),
            _ => Err(ExchangeError::UnexpectedDeviceState),
        }
    }
}
