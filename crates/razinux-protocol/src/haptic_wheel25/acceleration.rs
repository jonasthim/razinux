use super::{Error, Observation, Request, valid_slot};
use crate::frame25::Protocol25Encoder;

const DEFAULT_SLOT: u8 = 1;

#[derive(Debug, PartialEq, Eq)]
pub enum AccelerationExchangeError<E> {
    InvalidSlot(u8),
    Protocol { slot: u8, error: Error },
    Transport { slot: u8, error: E },
}

#[derive(Debug, PartialEq, Eq)]
pub enum AccelerationApplyError<E> {
    BeforeWrite(AccelerationExchangeError<E>),
    BaselineChanged(AccelerationObservation),
    WriteUnconfirmed(AccelerationExchangeError<E>),
    ReadbackUnconfirmed(AccelerationExchangeError<E>),
    ReadbackMismatch(AccelerationObservation),
}

/// Scroll acceleration in the default slot and, when distinct, the admitted onboard slot.
#[derive(Debug, PartialEq, Eq)]
pub struct AccelerationObservation {
    states: Vec<(u8, bool)>,
}

impl AccelerationObservation {
    pub fn states(&self) -> &[(u8, bool)] {
        &self.states
    }

    /// The caller resolves the active onboard slot from its device and profile context.
    /// A reported zero represents no onboard assignment. Slot one is always read first.
    pub fn read_with_transport<E>(
        active_onboard: Option<u8>,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<Self, AccelerationExchangeError<E>> {
        let onboard = match active_onboard {
            None | Some(0 | DEFAULT_SLOT) => None,
            Some(slot) if valid_slot(slot) => Some(slot),
            Some(slot) => return Err(AccelerationExchangeError::InvalidSlot(slot)),
        };
        let mut states = Vec::with_capacity(1 + usize::from(onboard.is_some()));
        for slot in [Some(DEFAULT_SLOT), onboard].into_iter().flatten() {
            let Observation::Acceleration(enabled) = report(
                slot,
                Request::ReadAcceleration(slot),
                encoder,
                &mut exchange,
            )?
            else {
                return Err(AccelerationExchangeError::Protocol {
                    slot,
                    error: Error::Correspondence,
                });
            };
            states.push((slot, enabled));
        }
        Ok(Self { states })
    }

    /// Apply to the same pinned device generation and profile context under exclusive transport.
    /// Send each supplied report once. Read both slots after any acknowledged writes.
    /// A failure after a write requires a fresh observation before retrying.
    pub fn apply_with_transport<E>(
        &self,
        enabled: bool,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<Self, AccelerationApplyError<E>> {
        let active_onboard = self.states.get(1).map(|&(slot, _)| slot);
        let current = Self::read_with_transport(active_onboard, encoder, &mut exchange)
            .map_err(AccelerationApplyError::BeforeWrite)?;
        if &current != self {
            return Err(AccelerationApplyError::BaselineChanged(current));
        }
        let mut changed = false;
        for &(slot, state) in &current.states {
            if state == enabled {
                continue;
            }
            report(
                slot,
                Request::SetAcceleration { slot, enabled },
                encoder,
                &mut exchange,
            )
            .map_err(AccelerationApplyError::WriteUnconfirmed)?;
            changed = true;
        }
        if !changed {
            return Ok(current);
        }
        let observed = Self::read_with_transport(active_onboard, encoder, &mut exchange)
            .map_err(AccelerationApplyError::ReadbackUnconfirmed)?;
        if observed.states.iter().any(|&(_, state)| state != enabled) {
            return Err(AccelerationApplyError::ReadbackMismatch(observed));
        }
        Ok(observed)
    }
}

fn report<E>(
    slot: u8,
    request: Request<'_>,
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Observation, AccelerationExchangeError<E>> {
    let sent = request
        .encode(encoder)
        .map_err(|error| AccelerationExchangeError::Protocol { slot, error })?;
    let received =
        exchange(&sent).map_err(|error| AccelerationExchangeError::Transport { slot, error })?;
    request
        .decode(&sent, &received)
        .map_err(|error| AccelerationExchangeError::Protocol { slot, error })
}
