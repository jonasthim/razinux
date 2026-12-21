use crate::{EqError, GAINS, LeviathanEqConfig, equalizer::PlaybackEq};
use std::f64::consts::PI;

/// The sample rates measured against both Leviathan V2 native render drivers.
const SAMPLE_RATES: [u32; 2] = [44_100, 48_000];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogEnhanceError {
    UnsupportedSampleRate,
    InvalidLevel,
}

impl std::fmt::Display for DialogEnhanceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedSampleRate => {
                formatter.write_str("Leviathan dialogue enhancement requires 44.1 or 48 kHz")
            }
            Self::InvalidLevel => {
                formatter.write_str("Dialogue enhancement level must be between 0 and 100")
            }
        }
    }
}

impl std::error::Error for DialogEnhanceError {}

/// The variable dialogue-enhancement filter measured inside both Leviathan V2 APOs.
/// Keep a separate instance per channel. This processor covers the filter component
/// only. The speaker signal flow decides when and where to invoke it.
pub struct LeviathanDialogEnhance {
    high_pass: DialogBiquad,
    presence: DialogBiquad,
    output_gain: f64,
}

impl LeviathanDialogEnhance {
    /// Prepare a channel's filter at a measured sample rate and native level.
    pub fn new(sample_rate: u32, level: u8) -> Result<Self, DialogEnhanceError> {
        if !SAMPLE_RATES.contains(&sample_rate) {
            return Err(DialogEnhanceError::UnsupportedSampleRate);
        }
        if level > 100 {
            return Err(DialogEnhanceError::InvalidLevel);
        }
        let level = f64::from(level);
        let rate = f64::from(sample_rate);
        let high_pass_hz = 100.0 + 2.0 * level;
        let tangent = (PI * high_pass_hz / rate).tan();
        let squared = tangent * tangent;
        let high_pass = DialogBiquad::new(
            [1.0, -2.0, 1.0],
            [
                1.0 + tangent + squared,
                2.0 * (squared - 1.0),
                1.0 - tangent + squared,
            ],
        );

        let q = 0.89 + 0.0052 * level;
        let peak_gain = db_to_magnitude(0.567 + 0.0906 * level);
        let tangent = (PI * 2500.0 / rate).tan();
        let squared = tangent * tangent;
        let bandwidth = tangent / q;
        let amplified_bandwidth = tangent * peak_gain / q;
        let middle = 2.0 * (squared - 1.0);
        let presence = DialogBiquad::new(
            [
                1.0 + amplified_bandwidth + squared,
                middle,
                1.0 - amplified_bandwidth + squared,
            ],
            [1.0 + bandwidth + squared, middle, 1.0 - bandwidth + squared],
        );

        Ok(Self {
            high_pass,
            presence,
            output_gain: db_to_magnitude((level - 80.0).max(0.0) * 0.0675),
        })
    }

    /// Reset the two filter histories before starting a new stream.
    pub fn reset(&mut self) {
        self.high_pass.delay = [0.0; 2];
        self.presence.delay = [0.0; 2];
    }

    /// Process one floating-point PCM sample without allocation or I/O.
    /// Nonfinite input is treated as silence.
    pub fn sample(&mut self, input: f32) -> f32 {
        let input = if input.is_finite() {
            f64::from(input)
        } else {
            0.0
        };
        let high_passed = self.high_pass.sample(input);
        let enhanced = self.presence.sample(high_passed);
        (enhanced * self.output_gain) as f32
    }
}

fn db_to_magnitude(db: f64) -> f64 {
    10.0_f64.powf(db / 20.0)
}

struct DialogBiquad {
    numerator: [f64; 3],
    denominator: [f64; 2],
    delay: [f64; 2],
}

impl DialogBiquad {
    fn new(numerator: [f64; 3], denominator: [f64; 3]) -> Self {
        let norm = denominator[0];
        Self {
            numerator: numerator.map(|value| value / norm),
            denominator: [denominator[1] / norm, denominator[2] / norm],
            delay: [0.0; 2],
        }
    }

    // Direct form II with the two delayed internal samples, as recovered from
    // the native biquad primitive and independently tested against its output.
    fn sample(&mut self, input: f64) -> f64 {
        let [a1, a2] = self.denominator;
        let [b0, b1, b2] = self.numerator;
        let [previous, older] = self.delay;
        let state = input - a1 * previous - a2 * older;
        let output = b0 * state + b1 * previous + b2 * older;
        self.delay = [state, previous];
        output
    }
}

pub const LEVIATHAN_STEREO_SAMPLE_RATE: u32 = 48_000;
pub const LEVIATHAN_STEREO_LATENCY_FRAMES: usize = 512;

/// The verified Leviathan V2 48 kHz stereo path with a fixed equalizer, spatial
/// audio disabled and other enhancements disabled. Dialogue enhancement can
/// be disabled or applied at a native level from 0 to 100.
pub struct LeviathanStereoProcessor {
    channels: [StereoChannel; 2],
    delay: [[f32; 2]; LEVIATHAN_STEREO_LATENCY_FRAMES],
    cursor: usize,
}

impl LeviathanStereoProcessor {
    /// Prepare a stereo processor at the measured 48 kHz sample rate.
    pub fn new(dialogue_level: Option<u8>) -> Result<Self, DialogEnhanceError> {
        Ok(Self {
            channels: [
                StereoChannel::new(dialogue_level)?,
                StereoChannel::new(dialogue_level)?,
            ],
            delay: [[0.0; 2]; LEVIATHAN_STEREO_LATENCY_FRAMES],
            cursor: 0,
        })
    }

    /// Prepare a fixed non-flat equalizer from the verified speaker configuration.
    /// This begins a new stream and resets all filter history and latency.
    pub fn with_equalizer(
        mut self,
        configuration: &LeviathanEqConfig,
        gains_db: [f32; GAINS],
    ) -> Result<Self, EqError> {
        for channel in &mut self.channels {
            channel.equalizer = Some(configuration.prepare(gains_db)?);
        }
        self.reset();
        Ok(self)
    }

    /// Process one stereo frame. The first 512 frames are the measured latency.
    pub fn frame(&mut self, input: [f32; 2]) -> [f32; 2] {
        let output = [
            self.channels[0].sample(input[0]),
            self.channels[1].sample(input[1]),
        ];
        let delayed = std::mem::replace(&mut self.delay[self.cursor], output);
        self.cursor = (self.cursor + 1) % LEVIATHAN_STEREO_LATENCY_FRAMES;
        delayed
    }

    /// Clear both independent channels and the measured frame delay.
    pub fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.dc.delay = [0.0; 2];
            if let Some(equalizer) = &mut channel.equalizer {
                equalizer.reset();
            }
            if let Some(dialogue) = &mut channel.dialogue {
                dialogue.reset();
            }
        }
        self.delay.fill([0.0; 2]);
        self.cursor = 0;
    }
}

struct StereoChannel {
    dc: DialogBiquad,
    equalizer: Option<PlaybackEq>,
    dialogue: Option<LeviathanDialogEnhance>,
    output_gain: f64,
}

impl StereoChannel {
    fn new(dialogue_level: Option<u8>) -> Result<Self, DialogEnhanceError> {
        // Both independently generated speaker configurations specify these
        // same 48 kHz DC-removal coefficients and -0.5 dB stereo output gain.
        let dc = DialogBiquad::new(
            [0.999074827623903, -1.998149655247807, 0.999074827623903],
            [1.0, -1.998148799303698, 0.998150511191915],
        );
        let dialogue = dialogue_level
            .map(|level| LeviathanDialogEnhance::new(LEVIATHAN_STEREO_SAMPLE_RATE, level))
            .transpose()?;
        Ok(Self {
            dc,
            equalizer: None,
            dialogue,
            output_gain: db_to_magnitude(-0.5),
        })
    }

    fn sample(&mut self, input: f32) -> f32 {
        let input = if input.is_finite() {
            f64::from(input)
        } else {
            0.0
        };
        let mut sample = self.dc.sample(input) as f32;
        if let Some(equalizer) = &mut self.equalizer {
            sample = equalizer.sample(sample);
        }
        if let Some(dialogue) = &mut self.dialogue {
            sample = dialogue.sample(sample);
        }
        (f64::from(sample) * self.output_gain) as f32
    }
}
