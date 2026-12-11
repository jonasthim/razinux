//! Candidate stored polling-rate edit for the wired 2.1 Naga Pro.
//! The caller must own the same verified control generation for every exchange.
use super::{
    Command, PollingRate, Query, Response,
    wired_edit::{ApplyError, ExchangeError, query, require_mode},
};
use crate::{
    frame25::{Protocol25Encoder, decode_reply},
    protocol25::CommandStatus,
};

const PROFILE: u8 = 1;

#[derive(Debug, PartialEq, Eq)]
pub struct WiredPollingEdit {
    baseline: PollingRate,
    target: PollingRate,
}

impl WiredPollingEdit {
    /// Stage one change from the stored rate observed in profile 1.
    pub fn new(baseline: PollingRate, target: PollingRate) -> Option<Self> {
        (baseline != target).then_some(Self { baseline, target })
    }

    /// Send at most one SET and require a fresh GET in the same context.
    /// An error after attempting SET leaves the setting unconfirmed.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<PollingRate, ApplyError<E>> {
        let firmware = query(Query::FirmwareVersion {}, encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?;
        if firmware != (Response::Firmware { major: 2, minor: 1 }) {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        let baseline = read_in_context(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        if baseline != self.baseline {
            return Err(ApplyError::BaselineChanged);
        }

        let set = Command::SetProfilePolling {
            profile_id: PROFILE,
            rate: self.target,
        }
        .encode(encoder)
        .map_err(|error| ApplyError::BeforeWrite(ExchangeError::Command(error)))?;
        let answered = exchange(&set)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Transport(error)))?;
        let ack = decode_reply(&answered, &set)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Reply(error)))?;
        if ack.status != CommandStatus::Success {
            return Err(ApplyError::Unconfirmed(ExchangeError::Rejected(ack.status)));
        }

        let observed = read_in_context(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        if observed != self.target {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(observed)
    }
}

fn read_in_context<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<PollingRate, ExchangeError<E>> {
    require_context(encoder, exchange)?;
    let response = query(
        Query::ProfilePolling {
            profile_id: PROFILE,
        },
        encoder,
        exchange,
    )?;
    require_context(encoder, exchange)?;
    match response {
        Response::ProfilePolling { rate, .. } => Ok(rate),
        _ => Err(ExchangeError::UnexpectedDeviceState),
    }
}

fn require_context<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<(), ExchangeError<E>> {
    require_mode(encoder, exchange)?;
    if query(Query::ActiveProfile {}, encoder, exchange)?
        != (Response::ActiveProfile {
            profile_id: PROFILE,
        })
    {
        return Err(ExchangeError::UnexpectedDeviceState);
    }
    Ok(())
}
