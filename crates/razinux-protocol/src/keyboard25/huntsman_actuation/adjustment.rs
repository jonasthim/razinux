//! Huntsman V3 Pro adjustment-mode control reports for the lab.

use super::COMMAND_CLASS;
use crate::{
    frame25::{EncodeError, Protocol25Encoder, ReplyError, decode_reply},
    protocol25::CommandStatus,
};

pub mod notification;

const GET: u8 = 0x9f;
const SET: u8 = 0x1f;
const CONTROL_SELECTOR: u8 = 1;
const PAYLOAD_SIZE: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Disabled,
    Enabled,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReportError<E> {
    Encode(EncodeError),
    Transport(E),
    WireReply(ReplyError),
    DeviceStatus(CommandStatus),
    PayloadLength(usize),
    UnexpectedSelector(u8),
    UnknownMode(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError<E> {
    Unchanged,
    BaselineRead(ReportError<E>),
    BaselineChanged(Mode),
    SetterUnconfirmed(ReportError<E>),
    UnexpectedAcknowledgement(Mode),
    Readback(ReportError<E>),
    ReadbackMismatch(Mode),
}

pub fn read_with_transport<E>(
    encoder: &mut Protocol25Encoder,
    mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Mode, ReportError<E>> {
    report(encoder, &mut exchange, GET, 0)
}

/// Recheck the observed mode on a pinned, exclusively held transport.
/// Once SET has been attempted, failures require a new observation.
pub fn apply_with_transport<E>(
    expected: Mode,
    target: Mode,
    encoder: &mut Protocol25Encoder,
    mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Mode, ApplyError<E>> {
    if expected == target {
        return Err(ApplyError::Unchanged);
    }
    let before = read_with_transport(encoder, &mut exchange).map_err(ApplyError::BaselineRead)?;
    if before != expected {
        return Err(ApplyError::BaselineChanged(before));
    }
    let value = match target {
        Mode::Disabled => 0,
        Mode::Enabled => 1,
    };
    let acknowledgement =
        report(encoder, &mut exchange, SET, value).map_err(ApplyError::SetterUnconfirmed)?;
    if acknowledgement != target {
        return Err(ApplyError::UnexpectedAcknowledgement(acknowledgement));
    }
    let after = read_with_transport(encoder, exchange).map_err(ApplyError::Readback)?;
    if after != target {
        return Err(ApplyError::ReadbackMismatch(after));
    }
    Ok(after)
}

fn report<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    command: u8,
    value: u8,
) -> Result<Mode, ReportError<E>> {
    let request = encoder
        .encode(
            [PAYLOAD_SIZE, COMMAND_CLASS, command],
            &[CONTROL_SELECTOR, value],
            None,
        )
        .map_err(ReportError::Encode)?;
    let raw = exchange(&request).map_err(ReportError::Transport)?;
    let reply = decode_reply(&raw, &request).map_err(ReportError::WireReply)?;
    if reply.status != CommandStatus::Success {
        return Err(ReportError::DeviceStatus(reply.status));
    }
    let [selector, mode] = reply.payload else {
        return Err(ReportError::PayloadLength(reply.payload.len()));
    };
    if *selector != CONTROL_SELECTOR {
        return Err(ReportError::UnexpectedSelector(*selector));
    }
    match *mode {
        0 => Ok(Mode::Disabled),
        1 => Ok(Mode::Enabled),
        value => Err(ReportError::UnknownMode(value)),
    }
}
