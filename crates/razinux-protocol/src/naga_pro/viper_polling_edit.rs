//! Recovered Viper Mini device-wide polling edit for USB lab replay.
use super::{
    Error as CommandError, PollingRate, Query, Response,
    wired_edit::{ApplyError, ExchangeError, query, require_mode},
};
use crate::{
    frame25::{Protocol25Encoder, decode_reply},
    protocol25::CommandStatus,
};

#[derive(Debug, PartialEq, Eq)]
pub struct ViperPollingEdit {
    baseline: PollingRate,
    target: PollingRate,
}

impl ViperPollingEdit {
    pub fn new(baseline: PollingRate, target: PollingRate) -> Option<Self> {
        (baseline != target).then_some(Self { baseline, target })
    }

    /// The caller pins a wired Viper Mini interface 0 on the dummy USB controller.
    /// Send at most one SET and require independent readback in the measured mode.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<PollingRate, ApplyError<E>> {
        let firmware = query(Query::FirmwareVersion {}, encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?;
        if firmware != (Response::Firmware { major: 1, minor: 3 }) {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        require_mode(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        let baseline = read_in_mode(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        if baseline != self.baseline {
            return Err(ApplyError::BaselineChanged);
        }

        let request = encoder
            .encode([1, 0, 0x05], &[self.target.period()], None)
            .map_err(|error| {
                ApplyError::BeforeWrite(ExchangeError::Command(CommandError::Frame(error)))
            })?;
        let raw_reply = exchange(&request)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Transport(error)))?;
        let reply = decode_reply(&raw_reply, &request)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Reply(error)))?;
        if reply.status != CommandStatus::Success {
            return Err(ApplyError::Unconfirmed(ExchangeError::Rejected(
                reply.status,
            )));
        }

        let observed = read_in_mode(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        if observed != self.target {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(observed)
    }
}

fn read_in_mode<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<PollingRate, ExchangeError<E>> {
    let response = query(Query::Polling {}, encoder, exchange)?;
    require_mode(encoder, exchange)?;
    match response {
        Response::Polling { rate } => Ok(rate),
        _ => Err(ExchangeError::UnexpectedDeviceState),
    }
}
