use super::{Error, Observation, Preset, Request, valid_order};
use crate::frame25::Protocol25Encoder;

/// Enabled presets in cycling order, with the selected preset stored as a one-based ordinal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modes {
    active: u8,
    presets: Vec<Preset>,
}

impl Modes {
    pub fn new(active: Preset, presets: Vec<Preset>) -> Result<Self, Error> {
        let active = presets
            .iter()
            .position(|preset| *preset == active)
            .and_then(|index| u8::try_from(index + 1).ok())
            .ok_or(Error::Value)?;
        if !valid_order(active, &presets) {
            return Err(Error::Value);
        }
        Ok(Self { active, presets })
    }

    pub fn active(&self) -> Preset {
        self.presets[usize::from(self.active) - 1]
    }

    pub fn presets(&self) -> &[Preset] {
        &self.presets
    }
}

/// Cycle order and the actual active ordinal observed for one onboard slot.
#[derive(Debug, PartialEq, Eq)]
pub struct ModeObservation {
    slot: u8,
    modes: Modes,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ModeExchangeError<E> {
    Protocol(Error),
    Transport(E),
    ActiveOutsideOrder { ordinal: u8, available: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub enum ModeApplyError<E> {
    BeforeWrite(ModeExchangeError<E>),
    BaselineChanged(ModeObservation),
    WriteUnconfirmed(ModeExchangeError<E>),
    ReadbackUnconfirmed(ModeExchangeError<E>),
    ReadbackMismatch(ModeObservation),
}

impl ModeObservation {
    pub fn slot(&self) -> u8 {
        self.slot
    }

    pub fn modes(&self) -> &Modes {
        &self.modes
    }

    /// The order reply can carry a cached ordinal. The active-stage getter
    /// provides the current selection.
    pub fn read_with_transport<E>(
        slot: u8,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<Self, ModeExchangeError<E>> {
        let Observation::Order { presets, .. } =
            report(Request::ReadOrder(slot), encoder, &mut exchange)?
        else {
            return Err(ModeExchangeError::Protocol(Error::Correspondence));
        };
        let Observation::Active(active) =
            report(Request::ReadActive(slot), encoder, &mut exchange)?
        else {
            return Err(ModeExchangeError::Protocol(Error::Correspondence));
        };
        if usize::from(active) > presets.len() {
            return Err(ModeExchangeError::ActiveOutsideOrder {
                ordinal: active,
                available: presets.len(),
            });
        }
        Ok(Self {
            slot,
            modes: Modes { active, presets },
        })
    }

    /// Apply to the same admitted device and slot held under exclusive transport.
    /// The caller sends each supplied request once and pins the device generation.
    /// After any attempted write, fresh readback is required before reporting success.
    pub fn apply_with_transport<E>(
        &self,
        target: &Modes,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<Self, ModeApplyError<E>> {
        let current = Self::read_with_transport(self.slot, encoder, &mut exchange)
            .map_err(ModeApplyError::BeforeWrite)?;
        if &current != self {
            return Err(ModeApplyError::BaselineChanged(current));
        }
        let request = if target.presets != self.modes.presets {
            Request::SetOrder {
                slot: self.slot,
                active: target.active,
                presets: &target.presets,
            }
        } else if target.active != self.modes.active {
            Request::SetActive {
                slot: self.slot,
                ordinal: target.active,
            }
        } else {
            return Ok(current);
        };
        report(request, encoder, &mut exchange).map_err(ModeApplyError::WriteUnconfirmed)?;

        let observed = Self::read_with_transport(self.slot, encoder, &mut exchange)
            .map_err(ModeApplyError::ReadbackUnconfirmed)?;
        if observed.modes != *target {
            return Err(ModeApplyError::ReadbackMismatch(observed));
        }
        Ok(observed)
    }
}

fn report<E>(
    request: Request<'_>,
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Observation, ModeExchangeError<E>> {
    let sent = request
        .encode(encoder)
        .map_err(ModeExchangeError::Protocol)?;
    let received = exchange(&sent).map_err(ModeExchangeError::Transport)?;
    request
        .decode(&sent, &received)
        .map_err(ModeExchangeError::Protocol)
}
