use super::{Error, Observation, Request};
use crate::frame25::Protocol25Encoder;

#[derive(Debug, PartialEq, Eq)]
pub enum BrowserModeExchangeError<E> {
    Protocol(Error),
    Transport(E),
}

#[derive(Debug, PartialEq, Eq)]
pub enum BrowserModeApplyError<E> {
    BeforeWrite(BrowserModeExchangeError<E>),
    BaselineChanged(BrowserModeObservation),
    WriteUnconfirmed(BrowserModeExchangeError<E>),
    ReadbackUnconfirmed(BrowserModeExchangeError<E>),
    ReadbackMismatch(BrowserModeObservation),
}

/// The verified global device flag, independent of onboard slot selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrowserModeObservation {
    enabled: bool,
}

impl BrowserModeObservation {
    pub fn enabled(self) -> bool {
        self.enabled
    }

    pub fn read_with_transport<E>(
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<Self, BrowserModeExchangeError<E>> {
        let Observation::BrowserMode(enabled) =
            report(Request::ReadBrowserMode, encoder, &mut exchange)?
        else {
            return Err(BrowserModeExchangeError::Protocol(Error::Correspondence));
        };
        Ok(Self { enabled })
    }

    /// Apply to a pinned generation under exclusive transport. The caller must
    /// still hold the profile and foreground context that produced the target.
    /// Acknowledgement requires a fresh read before the operation can succeed.
    pub fn apply_with_transport<E>(
        self,
        enabled: bool,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<Self, BrowserModeApplyError<E>> {
        let current = Self::read_with_transport(encoder, &mut exchange)
            .map_err(BrowserModeApplyError::BeforeWrite)?;
        if current != self {
            return Err(BrowserModeApplyError::BaselineChanged(current));
        }
        if current.enabled == enabled {
            return Ok(current);
        }
        report(Request::SetBrowserMode(enabled), encoder, &mut exchange)
            .map_err(BrowserModeApplyError::WriteUnconfirmed)?;
        let observed = Self::read_with_transport(encoder, exchange)
            .map_err(BrowserModeApplyError::ReadbackUnconfirmed)?;
        if observed.enabled != enabled {
            return Err(BrowserModeApplyError::ReadbackMismatch(observed));
        }
        Ok(observed)
    }
}

fn report<E>(
    request: Request<'_>,
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Observation, BrowserModeExchangeError<E>> {
    let sent = request
        .encode(encoder)
        .map_err(BrowserModeExchangeError::Protocol)?;
    let received = exchange(&sent).map_err(BrowserModeExchangeError::Transport)?;
    request
        .decode(&sent, &received)
        .map_err(BrowserModeExchangeError::Protocol)
}
