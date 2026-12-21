//! Shared Basic engine colour palettes and startup composition.

pub(crate) mod tidal;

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

    pub(crate) fn cycle(&mut self) -> Vec<[u8; 3]> {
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

pub(crate) fn draw_colour(state: &mut u32) -> [u8; 3] {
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

pub(crate) fn colour_gradient(frame_count: usize, stops: &[(usize, [u8; 3])]) -> Vec<[u8; 3]> {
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

pub(crate) fn spectrum_palette() -> Vec<[u8; 3]> {
    const CYCLE_FRAMES: usize = 37_740 / 40;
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
    colour_gradient(CYCLE_FRAMES, &STOPS)
}

/// The recovered Basic engine's 3-second startup composition at 25 Hz.
#[derive(Default)]
pub(crate) struct StartupBlend {
    opacity: f32,
    ticks: usize,
}

impl StartupBlend {
    /// Advance once per effect tick and return the shared RGB opacity.
    pub(crate) fn next_opacity(&mut self) -> f32 {
        const STARTUP_TICKS: usize = 75;
        if self.ticks >= STARTUP_TICKS - 2 {
            return 1.0;
        }
        self.opacity += 1.0 / STARTUP_TICKS as f32;
        self.ticks += 1;
        (100.0 * self.opacity) / 100.0
    }
}

pub(crate) fn blend_rgb(colour: [u8; 3], opacity: f32) -> [u8; 3] {
    colour.map(|channel| (f32::from(channel) * opacity) as u8)
}
