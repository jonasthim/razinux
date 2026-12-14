//! Read-only Viper Mini reference capture. See docs/research/viper-mini-assignment-capture.md.
use crate::{
    frame25::{EncodeError, Protocol25Encoder, Reply, ReplyError, decode_reply},
    naga_pro::{AssignmentLayer, ButtonAssignmentReport, Command, Error, Response},
    protocol25::CommandStatus,
};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;

#[cfg(feature = "viper-button-write-lab")]
pub mod edit;

pub const SELECTORS: [u8; 8] = [1, 2, 3, 4, 5, 9, 10, 96];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    pub selector: u8,
    pub requested_layer: AssignmentLayer,
    pub report: ButtonAssignmentReport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub active_profile: NonZeroU8,
    pub samples: Vec<Sample>,
}

impl Observation {
    pub fn is_valid(&self) -> bool {
        self.samples.len() == SELECTORS.len() * AssignmentLayer::READBACK_ORDER.len()
            && self
                .samples
                .iter()
                .zip(
                    AssignmentLayer::READBACK_ORDER
                        .into_iter()
                        .flat_map(|layer| SELECTORS.map(|selector| (layer, selector))),
                )
                .all(|(sample, (layer, selector))| {
                    sample.requested_layer == layer
                        && sample.selector == selector
                        && sample.report.is_valid()
                })
            && normal_bookends_match(&self.samples)
    }

    pub fn rows(&self, layer: AssignmentLayer) -> &[Sample] {
        let start = usize::from(layer.selector()) * SELECTORS.len();
        self.samples
            .get(start..start + SELECTORS.len())
            .unwrap_or_default()
    }
}

fn normal_bookends_match(samples: &[Sample]) -> bool {
    samples[..SELECTORS.len()]
        .iter()
        .zip(&samples[2 * SELECTORS.len()..])
        .all(|(before, after)| before.report == after.report)
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError<E> {
    Transport(E),
    Encode(EncodeError),
    Reply(ReplyError),
    Command(Error),
    UnsupportedContext,
    ContextChanged,
    BaseLayerChanged,
    #[cfg(feature = "viper-button-write-lab")]
    AssignmentLayerMismatch,
    RejectedAssignment(CommandStatus),
    UnexpectedAssignmentReply,
}

/// Capture the active profile before and after the assignment sweep.
/// Requested and reported modes are retained independently.
pub fn observe<E>(
    encoder: &mut Protocol25Encoder,
    mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Observation, ReadError<E>> {
    let firmware = context(encoder, &mut exchange, Command::FirmwareVersion)?;
    let mode = context(encoder, &mut exchange, Command::DeviceMode)?;
    if firmware != (Response::Firmware { major: 1, minor: 3 })
        || mode
            != (Response::DeviceMode {
                mode: 0,
                parameter: 0,
            })
    {
        return Err(ReadError::UnsupportedContext);
    }
    let profile = context(encoder, &mut exchange, Command::ActiveProfile)?;
    let Response::ActiveProfile { profile_id } = profile else {
        return Err(ReadError::UnsupportedContext);
    };
    let active_profile = NonZeroU8::new(profile_id).ok_or(ReadError::UnsupportedContext)?;

    let mut samples = Vec::with_capacity(SELECTORS.len() * AssignmentLayer::READBACK_ORDER.len());
    for layer in AssignmentLayer::READBACK_ORDER {
        for selector in SELECTORS {
            let report = read_assignment(encoder, &mut exchange, profile_id, selector, layer)?;
            samples.push(Sample {
                selector,
                requested_layer: layer,
                report,
            });
        }
    }

    if context(encoder, &mut exchange, Command::DeviceMode)? != mode
        || context(encoder, &mut exchange, Command::ActiveProfile)? != profile
    {
        return Err(ReadError::ContextChanged);
    }
    if !normal_bookends_match(&samples) {
        return Err(ReadError::BaseLayerChanged);
    }
    Ok(Observation {
        active_profile,
        samples,
    })
}

fn context<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    command: Command,
) -> Result<Response, ReadError<E>> {
    let frame = command.encode(encoder).map_err(ReadError::Command)?;
    request(exchange, &frame, |reply| {
        command.decode(reply).map_err(ReadError::Command)
    })
}

fn request<E, T>(
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    frame: &[u8; 90],
    parse: impl FnOnce(Reply<'_>) -> Result<T, ReadError<E>>,
) -> Result<T, ReadError<E>> {
    let raw = exchange(frame).map_err(ReadError::Transport)?;
    parse(decode_reply(&raw, frame).map_err(ReadError::Reply)?)
}

fn read_assignment<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    profile: u8,
    selector: u8,
    layer: AssignmentLayer,
) -> Result<ButtonAssignmentReport, ReadError<E>> {
    let frame = encoder
        .encode([10, 2, 0x8c], &[profile, selector, layer.selector()], None)
        .map_err(ReadError::Encode)?;
    request(exchange, &frame, |reply| {
        assignment(reply, profile, selector)
    })
}

fn assignment<E>(
    reply: Reply<'_>,
    profile: u8,
    button: u8,
) -> Result<ButtonAssignmentReport, ReadError<E>> {
    if reply.status != CommandStatus::Success {
        return Err(ReadError::RejectedAssignment(reply.status));
    }
    let [
        profile_id,
        selector,
        reported_mode,
        function_id,
        data_size,
        data @ ..,
    ] = reply.payload
    else {
        return Err(ReadError::UnexpectedAssignmentReply);
    };
    let data: [u8; 5] = data
        .try_into()
        .map_err(|_| ReadError::UnexpectedAssignmentReply)?;
    let report = ButtonAssignmentReport {
        reported_mode: *reported_mode,
        function_id: *function_id,
        data_size: *data_size,
        data,
    };
    if *profile_id != profile || *selector != button || !report.is_valid() {
        return Err(ReadError::UnexpectedAssignmentReply);
    }
    Ok(report)
}
