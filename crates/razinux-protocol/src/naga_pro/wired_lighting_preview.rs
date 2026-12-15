//! Bounded lighting previews in the USB lab, with independent checks after cleanup.
use super::{
    Error as CommandError, Query, Response, effects, lighting,
    wired_edit::{ExchangeError, query},
    wired_lighting_edit::require_context,
    wired_lighting_frame::{FrameError, encode_render_frame},
};
use crate::{
    frame25::{Protocol25Encoder, decode_reply},
    protocol25::CommandStatus,
};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReactiveDuration {
    Short,
    Medium,
    Long,
}

impl ReactiveDuration {
    pub const FRAME_INTERVAL: Duration = Duration::from_millis(40);

    fn fade_steps(self) -> u16 {
        match self {
            Self::Short => 11,
            Self::Medium => 36,
            Self::Long => 49,
        }
    }
}

/// One pinned connection. The transport must retain ownership until the
/// cleanup observation has finished.
pub trait PreviewTransport {
    type Error;

    fn exchange(&mut self, request: &[u8; 90]) -> Result<Vec<u8>, Self::Error>;
    fn send_frame(&mut self, frame: &[u8; 90]) -> Result<(), Self::Error>;
    fn hold_frame(&mut self);
}

#[derive(Debug, PartialEq, Eq)]
pub enum PreviewError<E> {
    Exchange(ExchangeError<E>),
    Brightness(lighting::ReadError<ExchangeError<E>>),
    Effects(effects::ReadError<ExchangeError<E>>),
    Frame(FrameError),
    LightingObservationChanged,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PreviewAttempt<E> {
    /// Software mode was observed, custom-frame setup acknowledged and the requested rows sent.
    pub stream: Result<(), PreviewError<E>>,
    pub reset: Result<(), PreviewError<E>>,
    /// Mode and lighting settings matched the initial independent observations.
    pub restored: Result<(), PreviewError<E>>,
}

#[derive(Debug, PartialEq, Eq)]
struct LightingBaseline {
    brightness: lighting::Observation,
    effects: Vec<effects::RegionEffects>,
}

/// Enter software mode, send one host-rendered static frame and restore mode
/// zero. Always attempt cleanup after an attempted mode change. Its verification
/// is separate from the reset acknowledgement and checks both lighting getters.
pub fn preview_static<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    colour: [u8; 3],
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    preview_colours(encoder, transport, [colour])
}

/// Replay one already-triggered pulse. The lab transport holds every row for
/// `ReactiveDuration::FRAME_INTERVAL`. The last frame is black.
pub fn preview_reactive_pulse<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    colour: [u8; 3],
    duration: ReactiveDuration,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    let steps = duration.fade_steps();
    let colours = (0..=steps)
        .rev()
        .map(|remaining| colour.map(|channel| (u16::from(channel) * remaining / steps) as u8));
    preview_colours(encoder, transport, colours)
}

fn preview_colours<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    colours: impl IntoIterator<Item = [u8; 3]>,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    let baseline = observe(encoder, transport)?;
    let stream = stream_colours(encoder, transport, colours);
    let reset = set(encoder, transport, [2, 0, 0x04], &[0, 0]);
    let restored = observe(encoder, transport).and_then(|current| {
        (current == baseline)
            .then_some(())
            .ok_or(PreviewError::LightingObservationChanged)
    });
    Ok(PreviewAttempt {
        stream,
        reset,
        restored,
    })
}

fn stream_colours<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    colours: impl IntoIterator<Item = [u8; 3]>,
) -> Result<(), PreviewError<T::Error>> {
    set(encoder, transport, [2, 0, 0x04], &[3, 0])?;
    let require_software_mode = |encoder: &mut Protocol25Encoder, transport: &mut T| {
        require(
            encoder,
            transport,
            Query::DeviceMode {},
            Response::DeviceMode {
                mode: 3,
                parameter: 0,
            },
        )
    };
    require_software_mode(encoder, transport)?;
    set(encoder, transport, [6, 0x0f, 0x02], &[0, 0, 8, 0, 0, 0])?;
    require_software_mode(encoder, transport)?;
    for colour in colours {
        let frames =
            encode_render_frame(encoder, 0, 3, &[colour; 3]).map_err(PreviewError::Frame)?;
        for frame in frames {
            transport
                .send_frame(&frame)
                .map_err(|error| PreviewError::Exchange(ExchangeError::Transport(error)))?;
        }
        transport.hold_frame();
    }
    require_software_mode(encoder, transport)
}

fn observe<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
) -> Result<LightingBaseline, PreviewError<T::Error>> {
    require(
        encoder,
        transport,
        Query::FirmwareVersion {},
        Response::Firmware { major: 2, minor: 1 },
    )?;
    let mut exchange = |report: &[u8; 90]| transport.exchange(report);
    require_context(encoder, &mut exchange).map_err(PreviewError::Exchange)?;
    let brightness = lighting::read_slot_one(|request| query(request, encoder, &mut exchange))
        .map_err(PreviewError::Brightness)?;
    let effects = effects::read(|request| query(request, encoder, &mut exchange))
        .map_err(PreviewError::Effects)?;
    require_context(encoder, &mut exchange).map_err(PreviewError::Exchange)?;
    let brightness_regions = brightness.samples.iter().map(|sample| sample.region);
    let effect_regions = effects.iter().map(|sample| sample.region);
    if brightness.samples.is_empty() || !brightness_regions.eq(effect_regions) {
        return Err(PreviewError::LightingObservationChanged);
    }
    Ok(LightingBaseline {
        brightness,
        effects,
    })
}

fn require<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    request: Query,
    expected: Response,
) -> Result<(), PreviewError<T::Error>> {
    let response = query(request, encoder, &mut |report| transport.exchange(report))
        .map_err(PreviewError::Exchange)?;
    (response == expected)
        .then_some(())
        .ok_or(PreviewError::Exchange(ExchangeError::UnexpectedDeviceState))
}

fn set<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    header: [u8; 3],
    payload: &[u8],
) -> Result<(), PreviewError<T::Error>> {
    let request = encoder.encode(header, payload, None).map_err(|error| {
        PreviewError::Exchange(ExchangeError::Command(CommandError::Frame(error)))
    })?;
    let reply = transport
        .exchange(&request)
        .map_err(|error| PreviewError::Exchange(ExchangeError::Transport(error)))?;
    let reply = decode_reply(&reply, &request)
        .map_err(|error| PreviewError::Exchange(ExchangeError::Reply(error)))?;
    if reply.status != CommandStatus::Success {
        return Err(PreviewError::Exchange(ExchangeError::Rejected(
            reply.status,
        )));
    }
    Ok(())
}
