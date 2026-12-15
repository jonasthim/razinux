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
use std::{num::NonZeroU8, time::Duration};

/// The render interval measured for the wired Basic engine at 25 frames per second.
pub const FRAME_INTERVAL: Duration = Duration::from_millis(40);

type WiredRow = [[u8; 3]; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreathingColours {
    Single([u8; 3]),
    Dual([u8; 3], [u8; 3]),
    Random { state: u32 },
}

impl BreathingColours {
    /// Seed the native colour sequence from the effect's creation time.
    pub const fn random_at(unix_seconds: u64) -> Self {
        const SEED_INTERVAL_SECS: u64 = 1_800_000;
        let interval_start = unix_seconds / SEED_INTERVAL_SECS * SEED_INTERVAL_SECS;
        Self::Random {
            state: interval_start as u32 | 31,
        }
    }

    fn cycle(&mut self) -> Vec<[u8; 3]> {
        const OFF: [u8; 3] = [0; 3];
        let first = match self {
            Self::Single(first) => *first,
            Self::Random { state } => draw_colour(state),
            Self::Dual(first, second) => {
                return colour_gradient(
                    350,
                    &[
                        (0, OFF),
                        (12, OFF),
                        (25, *first),
                        (38, *first),
                        (50, OFF),
                        (62, OFF),
                        (75, *second),
                        (88, *second),
                        (100, OFF),
                    ],
                );
            }
        };
        colour_gradient(
            175,
            &[(0, OFF), (25, OFF), (50, first), (75, first), (100, OFF)],
        )
    }
}

fn draw_colour(state: &mut u32) -> [u8; 3] {
    loop {
        let colour = std::array::from_fn(|_| {
            *state = state.wrapping_mul(214_013).wrapping_add(2_531_011);
            match ((*state >> 16) ^ *state) % 255 {
                0..=85 => 0,
                86..=170 => 128,
                _ => 255,
            }
        });
        if colour[0] != colour[1] || colour[1] != colour[2] {
            return colour;
        }
    }
}

fn colour_gradient(frame_count: usize, stops: &[(usize, [u8; 3])]) -> Vec<[u8; 3]> {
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
    fn cancelled(&self) -> bool {
        false
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PreviewError<E> {
    Exchange(ExchangeError<E>),
    Brightness(lighting::ReadError<ExchangeError<E>>),
    Effects(effects::ReadError<ExchangeError<E>>),
    Frame(FrameError),
    LightingObservationChanged,
    Cancelled,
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

/// Preview the first Breathing cycle and restore the original state.
pub fn preview_breathing_cycle<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    colours: BreathingColours,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    preview_breathing_cycles(encoder, transport, colours, NonZeroU8::MIN)
}

/// Render consecutive cycles in one preview, retaining the colour generator
/// state and applying the startup blend only once.
pub fn preview_breathing_cycles<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    mut colours: BreathingColours,
    count: NonZeroU8,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    let frames = (0..count.get()).flat_map(|_| colours.cycle());
    preview_started_colours(encoder, transport, frames)
}

/// Preview complete Spectrum cycles with the wired Quick Effects palette.
pub fn preview_spectrum_cycles<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    count: NonZeroU8,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    const CYCLE_FRAMES: usize = 37_740 / FRAME_INTERVAL.as_millis() as usize;
    const STOPS: [(usize, [u8; 3]); 10] = [
        (0, [255, 24, 255]),
        (18, [255, 16, 16]),
        (28, [255, 128, 0]),
        (35, [239, 255, 0]),
        (42, [223, 255, 0]),
        (49, [0, 255, 0]),
        (52, [0, 255, 255]),
        (64, [24, 88, 255]),
        (77, [24, 88, 255]),
        (100, [255, 24, 255]),
    ];
    let palette = colour_gradient(CYCLE_FRAMES, &STOPS);
    let frames = (0..count.get()).flat_map(|_| palette.iter().copied());
    preview_started_colours(encoder, transport, frames)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TidalDirection {
    Inward,
    Outward,
}

/// Render the wired Quick Effects Tidal wave with two fixed colours.
pub fn preview_tidal_cycles<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    first: [u8; 3],
    second: [u8; 3],
    direction: TidalDirection,
    count: NonZeroU8,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    preview_tidal(
        encoder,
        transport,
        TidalColours::Fixed([first, second]),
        direction,
        count,
    )
}

/// Render the wired Quick Effects Tidal wave with native random colours.
pub fn preview_random_tidal_cycles<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    direction: TidalDirection,
    count: NonZeroU8,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    preview_tidal(encoder, transport, TidalColours::Random, direction, count)
}

const TIDAL_CYCLE_FRAMES: i32 = 5_000 / FRAME_INTERVAL.as_millis() as i32;

#[derive(Clone, Copy)]
enum TidalColours {
    Fixed([[u8; 3]; 2]),
    Random,
}

impl TidalColours {
    fn palette(self, state: &mut u32) -> Vec<[u8; 3]> {
        const OFF: [u8; 3] = [0; 3];
        let (first, second, stops) = match self {
            Self::Fixed([first, second]) => (first, second, [10, 25, 60, 75]),
            Self::Random => (draw_colour(state), draw_colour(state), [15, 30, 65, 70]),
        };
        colour_gradient(
            TIDAL_CYCLE_FRAMES as usize,
            &[
                (0, OFF),
                (stops[0], OFF),
                (stops[1], first),
                (40, OFF),
                (stops[2], OFF),
                (stops[3], second),
                (90, OFF),
                (100, OFF),
            ],
        )
    }
}

fn preview_tidal<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    colours: TidalColours,
    direction: TidalDirection,
    count: NonZeroU8,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    // Locations in the measured 7-by-5 render matrix, in USB column order.
    const PIXELS: [(f64, f64); 3] = [(0.0, 2.0), (6.0, 2.0), (3.0, 0.0)];
    let cycle = TIDAL_CYCLE_FRAMES;
    let angle = 160.0_f64.to_radians() as f32;
    let horizontal = f64::from(angle.cos() * cycle as f32);
    let vertical = f64::from(angle.sin() * cycle as f32);
    let width = f64::from(cycle);
    let offsets = PIXELS.map(|(row, col)| {
        let projected = ((col - 2.0) / 5.0 * horizontal + (row - 3.0) / 7.0 * vertical).abs();
        match direction {
            TidalDirection::Inward => width - projected,
            TidalDirection::Outward => projected,
        }
    });
    // The effect starts with three phases one width apart. When recycling a
    // phase, the engine uses the positions already advanced on this tick and
    // the positions still waiting for their turn.
    let mut positions = [0, -cycle, -2 * cycle];
    let mut state = 0;
    let mut palettes = std::array::from_fn::<_, 3, _>(|_| colours.palette(&mut state));
    let rows = (0..i32::from(count.get()) * cycle).map(|_| {
        for wave in 0..positions.len() {
            positions[wave] += 1;
            if positions[wave] > 2 * cycle {
                positions[wave] = positions.into_iter().min().unwrap() - cycle;
                if matches!(colours, TidalColours::Random) {
                    palettes[wave] = colours.palette(&mut state);
                }
            }
        }
        offsets.map(|offset| {
            positions
                .iter()
                .zip(&palettes)
                .find_map(|(&position, palette)| {
                    let age = f64::from(position) - offset;
                    if age <= 0.0 || age > width {
                        return None;
                    }
                    let index = match direction {
                        TidalDirection::Inward => width - age,
                        TidalDirection::Outward => age - 1.0,
                    };
                    Some(palette[index as usize])
                })
                .unwrap_or([0; 3])
        })
    });
    preview_started_rows(encoder, transport, rows)
}

fn preview_started_colours<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    colours: impl Iterator<Item = [u8; 3]>,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    preview_started_rows(encoder, transport, colours.map(|colour| [colour; 3]))
}

fn preview_started_rows<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    rows: impl Iterator<Item = WiredRow>,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    const STARTUP_TICKS: usize = 75;
    let mut opacity = 0.0_f32;
    // The Basic engine sends a black frame before the first effect tick.
    // It advances opacity before each subsequent render and snaps to full
    // opacity on the last startup tick.
    let frames = rows.enumerate().map(|(index, row)| {
        if index < STARTUP_TICKS - 2 {
            opacity += 1.0 / STARTUP_TICKS as f32;
            // Match the native percentage scale before truncating the channels.
            let alpha = (100.0 * opacity) / 100.0;
            row.map(|colour| colour.map(|channel| (f32::from(channel) * alpha) as u8))
        } else {
            row
        }
    });
    preview_rows(
        encoder,
        transport,
        std::iter::once([[0; 3]; 3]).chain(frames),
    )
}

fn preview_colours<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    colours: impl IntoIterator<Item = [u8; 3]>,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    preview_rows(
        encoder,
        transport,
        colours.into_iter().map(|colour| [colour; 3]),
    )
}

fn preview_rows<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    rows: impl IntoIterator<Item = WiredRow>,
) -> Result<PreviewAttempt<T::Error>, PreviewError<T::Error>> {
    let baseline = observe(encoder, transport)?;
    if transport.cancelled() {
        return Err(PreviewError::Cancelled);
    }
    let stream = stream_rows(encoder, transport, rows);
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

fn stream_rows<T: PreviewTransport>(
    encoder: &mut Protocol25Encoder,
    transport: &mut T,
    rows: impl IntoIterator<Item = WiredRow>,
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
    if transport.cancelled() {
        return Err(PreviewError::Cancelled);
    }
    set(encoder, transport, [6, 0x0f, 0x02], &[0, 0, 8, 0, 0, 0])?;
    require_software_mode(encoder, transport)?;
    for row in rows {
        if transport.cancelled() {
            return Err(PreviewError::Cancelled);
        }
        let frames = encode_render_frame(encoder, 0, 3, &row).map_err(PreviewError::Frame)?;
        for frame in frames {
            transport
                .send_frame(&frame)
                .map_err(|error| PreviewError::Exchange(ExchangeError::Transport(error)))?;
        }
        transport.hold_frame();
    }
    if transport.cancelled() {
        return Err(PreviewError::Cancelled);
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

#[cfg(test)]
mod tests {
    use super::{BreathingColours, draw_colour};
    use serde::Deserialize;

    #[test]
    fn reseeds_at_unix_time_bucket_boundaries() {
        assert_eq!(
            BreathingColours::random_at(1_799_999),
            BreathingColours::Random { state: 31 },
        );
        assert_eq!(
            BreathingColours::random_at(1_800_000),
            BreathingColours::Random { state: 1_800_031 },
        );
    }

    #[test]
    fn seeded_draws_match_the_native_colour_generator() {
        #[derive(Deserialize)]
        struct Vector {
            seed: u32,
            draws: Vec<([u8; 3], u32)>,
        }

        let vectors: Vec<Vector> = serde_json::from_str(include_str!(
            "../../tests/fixtures/naga-random-colour-seeds.json"
        ))
        .unwrap();
        assert_eq!(vectors.len(), 5);
        for vector in vectors {
            let mut state = vector.seed;
            assert_eq!(vector.draws.len(), 24);
            for (colour, next_state) in vector.draws {
                assert_eq!(draw_colour(&mut state), colour, "seed {}", vector.seed);
                assert_eq!(state, next_state, "seed {}", vector.seed);
            }
        }
    }
}
