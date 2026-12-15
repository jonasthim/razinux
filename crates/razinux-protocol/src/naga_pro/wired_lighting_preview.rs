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

/// The render interval measured for the wired Basic engine at 25 frames per second.
pub const FRAME_INTERVAL: Duration = Duration::from_millis(40);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreathingColours {
    Single([u8; 3]),
    Dual([u8; 3], [u8; 3]),
}

impl BreathingColours {
    fn cycle(self) -> Vec<[u8; 3]> {
        const OFF: [u8; 3] = [0; 3];
        match self {
            Self::Single(first) => breathing_gradient(
                175,
                &[(0, OFF), (25, OFF), (50, first), (75, first), (100, OFF)],
            ),
            Self::Dual(first, second) => breathing_gradient(
                350,
                &[
                    (0, OFF),
                    (12, OFF),
                    (25, first),
                    (38, first),
                    (50, OFF),
                    (62, OFF),
                    (75, second),
                    (88, second),
                    (100, OFF),
                ],
            ),
        }
    }
}

fn breathing_gradient(frame_count: usize, stops: &[(usize, [u8; 3])]) -> Vec<[u8; 3]> {
    let mut frames = vec![[0; 3]; frame_count];
    for (&(start, from), &(end, to)) in stops.iter().zip(stops.iter().skip(1)) {
        let start = start * frame_count / 100;
        let end = end * frame_count / 100 - 1;
        frames[start] = from;
        frames[end] = to;

        let mut current = from.map(f32::from);
        let width = (end - start) as f32;
        let slopes: [f32; 3] =
            std::array::from_fn(|channel| (f32::from(to[channel]) - current[channel]) / width);
        // Accumulate at the observed precision before truncating to an RGB byte.
        for pixel in &mut frames[start + 1..end] {
            for ((value, slope), channel) in current.iter_mut().zip(slopes).zip(pixel) {
                *value += slope;
                *channel = *value as u8;
            }
        }
    }
    frames
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReactiveDuration {
    Short,
    Medium,
    Long,
}

impl ReactiveDuration {
    pub const FRAME_INTERVAL: Duration = FRAME_INTERVAL;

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

/// Preview the first fixed-colour cycle and restore the original state.
pub fn preview_breathing_cycle<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    colours: BreathingColours,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    const STARTUP_TICKS: usize = 75;
    let mut frames = colours.cycle();
    let mut opacity = 0.0_f32;
    // The Basic engine sends a black frame before the first effect tick.
    // It advances opacity before each subsequent render and snaps to full
    // opacity on the last startup tick.
    for colour in frames.iter_mut().take(STARTUP_TICKS - 2) {
        opacity += 1.0 / STARTUP_TICKS as f32;
        // Match the native percentage scale before truncating the channels.
        let alpha = (100.0 * opacity) / 100.0;
        *colour = colour.map(|channel| (f32::from(channel) * alpha) as u8);
    }
    preview_colours(encoder, transport, std::iter::once([0; 3]).chain(frames))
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
