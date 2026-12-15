//! Naga Pro uniform Audio Meter at the measured 25 frames per second.
//!
//! The input is one normalised endpoint peak per render tick. This lab module
//! starts after the effect's startup blend and excludes automatic gain,
//! directional patterns, audio capture and scheduling.

const MAX_LEVEL: u16 = 1024;
const TICK_MS: u16 = 40;

pub struct UniformAudioMeter {
    colours: [[u8; 3]; 3],
    middle_index: u16,
    gain: f32,
    decay: f32,
    level: u16,
}

impl UniformAudioMeter {
    /// Use the three RGB stops at 0%, the given middle position and 100%.
    /// Gain is in quarter steps, and decay must span at least one render tick.
    pub fn new(
        colours: [[u8; 3]; 3],
        middle_percent: u8,
        gain_quarters: u8,
        decay_ms: u16,
    ) -> Option<Self> {
        if !(1..100).contains(&middle_percent)
            || !(1..=16).contains(&gain_quarters)
            || decay_ms < TICK_MS
        {
            return None;
        }
        let middle_index = (u32::from(MAX_LEVEL + 1) * u32::from(middle_percent) / 100) as u16;
        Some(Self {
            colours,
            middle_index,
            gain: f32::from(gain_quarters) / 4.0,
            decay: f32::from(MAX_LEVEL) / f32::from(decay_ms / TICK_MS),
            level: 0,
        })
    }

    /// Render one tick. An invalid peak leaves the envelope unchanged.
    pub fn tick(&mut self, peak: f32) -> Option<[u8; 3]> {
        if !(0.0..=1.0).contains(&peak) {
            return None;
        }

        let sample = (peak * self.gain * f32::from(MAX_LEVEL)) as u16;
        self.level = self.level.max(sample.min(MAX_LEVEL));
        if self.level == 0 {
            return Some([0; 3]);
        }

        let (start, end, lower, upper) = if self.level < self.middle_index {
            (0, self.middle_index - 1, self.colours[0], self.colours[1])
        } else {
            (
                self.middle_index,
                MAX_LEVEL,
                self.colours[1],
                self.colours[2],
            )
        };
        let offset = f32::from(self.level - start);
        let width = f32::from(end - start);
        let colour = std::array::from_fn(|channel| {
            let from = f32::from(lower[channel]);
            let slope = (f32::from(upper[channel]) - from) / width;
            (from + slope * offset) as u8
        });
        self.level = (f32::from(self.level) - self.decay).max(0.0) as u16;
        Some(colour)
    }
}
