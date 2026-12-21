use crate::leviathan_reference::{EMBEDDED_CONFIGURATION_BYTES, EMBEDDED_CONFIGURATION_SHA256};
use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const GAINS: usize = 31;
pub const SAMPLE_RATE: u32 = 48_000;
pub(super) const CONFIGURATION_BYTES: usize = 184_586;
pub(super) const LEVIATHAN_CONFIGURATION_BYTES: usize = 161_980;

const TARGETS: usize = 2 * GAINS - 1;
const MIN_GAIN: f32 = -12.0;
const MAX_GAIN: f32 = 12.0;
const CONFIGURATION_SHA256: [u8; 32] = [
    0xdc, 0xa3, 0x1b, 0xfc, 0x18, 0x6a, 0xce, 0xf5, 0x08, 0xfd, 0x17, 0x76, 0xea, 0xfb, 0x59, 0x6d,
    0xcb, 0xed, 0x8c, 0x33, 0xea, 0x80, 0xf7, 0x6f, 0x87, 0x11, 0xec, 0x6f, 0xa6, 0x97, 0x30, 0xe6,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqError {
    UnsupportedConfiguration,
    UnsupportedLeviathanConfiguration,
    InvalidConfiguration,
    UnsupportedSampleRate,
    InvalidGain { band: usize },
    UnstableSection { band: usize },
}

impl std::fmt::Display for EqError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedConfiguration => {
                formatter.write_str("Unverified BlackShark playback configuration")
            }
            Self::UnsupportedLeviathanConfiguration => {
                formatter.write_str("Unverified Leviathan playback configuration")
            }
            Self::InvalidConfiguration => formatter.write_str("Invalid playback EQ tables"),
            Self::UnsupportedSampleRate => formatter.write_str("Playback EQ requires 48 kHz"),
            Self::InvalidGain { band } => write!(
                formatter,
                "EQ gain for band {} must be finite and within ±12 dB",
                band + 1
            ),
            Self::UnstableSection { band } => {
                write!(formatter, "EQ filter for band {} is unstable", band + 1)
            }
        }
    }
}

impl std::error::Error for EqError {}

/// Locally supplied headphone section of the verified Windows driver configuration.
pub struct BlackSharkEqConfig(FastEqConfig);

/// Locally supplied speaker section of either verified Leviathan V2 driver configuration.
pub struct LeviathanEqConfig(FastEqConfig);

struct FastEqConfig {
    bands: [Band; GAINS],
}

struct Band {
    low_hz: f32,
    high_hz: f32,
    weights: [f32; TARGETS],
    q: [f32; 3],
}

#[derive(Deserialize)]
struct ProductConfiguration {
    #[serde(rename = "HeadphonePath")]
    headphones: EqPath,
}

#[derive(Deserialize)]
struct SpeakerConfiguration {
    #[serde(rename = "SpeakerPath")]
    speakers: EqPath,
}

#[derive(Deserialize)]
struct EqPath {
    #[serde(rename = "FastEqualizer")]
    equalizer: Equalizer,
}

#[derive(Deserialize)]
struct Equalizer {
    #[serde(rename = "THIRD_OCTAVE_EQ")]
    edges: [BandEdges; GAINS],
    #[serde(rename = "FASTEQ_MATRIX")]
    weights: [Vec<f32>; GAINS],
    #[serde(rename = "Q_QuadraticCoefficients")]
    per_band_q: Vec<BandQ>,
    #[serde(rename = "Q_QuadraticCoefficientsDefault")]
    default_q: [f32; 3],
}

#[derive(Deserialize)]
struct BandEdges {
    #[serde(rename = "fl")]
    low_hz: f32,
    #[serde(rename = "fh")]
    high_hz: f32,
}

#[derive(Deserialize)]
struct BandQ {
    level: usize,
    values: [f32; 3],
}

impl BlackSharkEqConfig {
    /// Admit the exact configuration captured from the verified driver archive.
    /// No driver code or configuration is embedded in Razinux.
    pub fn from_reference_json(bytes: &[u8]) -> Result<Self, EqError> {
        if bytes.len() != CONFIGURATION_BYTES || Sha256::digest(bytes)[..] != CONFIGURATION_SHA256 {
            return Err(EqError::UnsupportedConfiguration);
        }
        let product: ProductConfiguration =
            serde_json::from_slice(bytes).map_err(|_| EqError::InvalidConfiguration)?;
        FastEqConfig::from_tables(product.headphones.equalizer).map(Self)
    }

    /// Build a mono processor. Each channel has independent delay state.
    pub fn prepare(
        &self,
        gains_db: [f32; GAINS],
        sample_rate: u32,
    ) -> Result<BlackSharkEq, EqError> {
        self.0.prepare(gains_db, sample_rate)
    }
}

impl LeviathanEqConfig {
    /// Accept either exact, locally generated product configuration without bundling vendor data.
    pub fn from_reference_json(bytes: &[u8]) -> Result<Self, EqError> {
        let expected = match bytes.len() {
            EMBEDDED_CONFIGURATION_BYTES => EMBEDDED_CONFIGURATION_SHA256,
            LEVIATHAN_CONFIGURATION_BYTES => {
                "fdd7279b9cbf82855f6a8ba8e148a7f4c0082151731aa66fa23f5093220812eb"
            }
            161_879 => "143e0043e93d27c8ee94206cadbd5bb8f1eb393583a740a61e8ef57f06d2e536",
            _ => return Err(EqError::UnsupportedLeviathanConfiguration),
        };
        if format!("{:x}", Sha256::digest(bytes)) != expected {
            return Err(EqError::UnsupportedLeviathanConfiguration);
        }
        let product: SpeakerConfiguration =
            serde_json::from_slice(bytes).map_err(|_| EqError::InvalidConfiguration)?;
        FastEqConfig::from_tables(product.speakers.equalizer).map(Self)
    }

    pub(crate) fn prepare(&self, gains_db: [f32; GAINS]) -> Result<PlaybackEq, EqError> {
        self.0.prepare(gains_db, SAMPLE_RATE)
    }
}

impl FastEqConfig {
    fn from_tables(table: Equalizer) -> Result<Self, EqError> {
        let mut overrides = [None; GAINS];
        for entry in table.per_band_q {
            let previous = overrides
                .get_mut(entry.level)
                .ok_or(EqError::InvalidConfiguration)?;
            if previous.replace(entry.values).is_some() {
                return Err(EqError::InvalidConfiguration);
            }
        }
        let bands = table
            .edges
            .into_iter()
            .zip(table.weights)
            .zip(overrides)
            .map(|((edges, weights), q)| {
                let q = q.unwrap_or(table.default_q);
                if !(0.0 < edges.low_hz
                    && edges.low_hz < edges.high_hz
                    && f64::from(edges.high_hz) < f64::from(SAMPLE_RATE) * 0.5
                    && q.iter().chain(&weights).all(|value| value.is_finite()))
                {
                    return Err(EqError::InvalidConfiguration);
                }
                Ok(Band {
                    low_hz: edges.low_hz,
                    high_hz: edges.high_hz,
                    weights: weights
                        .try_into()
                        .map_err(|_| EqError::InvalidConfiguration)?,
                    q,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            bands: bands
                .try_into()
                .map_err(|_| EqError::InvalidConfiguration)?,
        })
    }

    fn prepare(&self, gains_db: [f32; GAINS], sample_rate: u32) -> Result<PlaybackEq, EqError> {
        if sample_rate != SAMPLE_RATE {
            return Err(EqError::UnsupportedSampleRate);
        }
        if let Some(band) = gains_db
            .iter()
            .position(|gain| !(MIN_GAIN..=MAX_GAIN).contains(gain))
        {
            return Err(EqError::InvalidGain { band });
        }
        let mut targets = [0.0; TARGETS];
        for (index, pair) in gains_db.windows(2).enumerate() {
            targets[2 * index] = f64::from(pair[0]);
            targets[2 * index + 1] = f64::from((pair[0] + pair[1]) * 0.5);
        }
        targets[TARGETS - 1] = f64::from(gains_db[GAINS - 1]);
        let mut sections = [Section::IDENTITY; GAINS];
        for (band, (section, input)) in sections.iter_mut().zip(&self.bands).enumerate() {
            *section = Section::build(input, &targets).ok_or(EqError::UnstableSection { band })?;
        }
        Ok(PlaybackEq {
            sections,
            delay: [[0.0; 2]; GAINS],
        })
    }
}

pub type BlackSharkEq = PlaybackEq;

/// A prepared equalizer. Sampling and resetting neither allocate nor perform I/O.
pub struct PlaybackEq {
    sections: [Section; GAINS],
    delay: [[f64; 2]; GAINS],
}

impl PlaybackEq {
    /// Reset filter history before starting a new stream.
    pub fn reset(&mut self) {
        self.delay.fill([0.0; 2]);
    }

    /// Process one floating-point PCM sample. Nonfinite samples are treated as silence.
    pub fn sample(&mut self, input: f32) -> f32 {
        let mut sample = if input.is_finite() {
            f64::from(input)
        } else {
            0.0
        };
        for (section, delay) in self.sections.iter().zip(&mut self.delay) {
            let [b0, b1, b2] = section.feedforward;
            let [a1, a2] = section.feedback;
            let output = b0 * sample + delay[0];
            *delay = [
                b1 * sample - a1 * output + delay[1],
                b2 * sample - a2 * output,
            ];
            sample = output;
        }
        sample as f32
    }
}

#[derive(Clone, Copy)]
struct Section {
    feedforward: [f64; 3],
    feedback: [f64; 2],
}

impl Section {
    const IDENTITY: Self = Self {
        feedforward: [1.0, 0.0, 0.0],
        feedback: [0.0; 2],
    };

    // REA recovered the target interpolation and second-order section builder.
    // See the BlackShark and Leviathan EQ comparisons in the research records.
    fn build(band: &Band, targets: &[f64; TARGETS]) -> Option<Self> {
        let gain: f64 = band
            .weights
            .iter()
            .zip(targets)
            .map(|(&weight, target)| f64::from(weight) * target)
            .sum();
        if gain == 0.0 {
            return Some(Self::IDENTITY);
        }
        let magnitude = gain.abs();
        let [a, b, c] = band.q.map(f64::from);
        let q = a * magnitude * magnitude + b * magnitude + c;
        if !q.is_finite() || q <= 0.0 {
            return None;
        }
        let centre = f64::from((band.low_hz * band.high_hz).sqrt());
        let tangent = (std::f64::consts::PI * centre / f64::from(SAMPLE_RATE)).tan();
        let squared = tangent * tangent;
        let width = tangent / q;
        let amplified_width = tangent * 10_f64.powf(magnitude / 20.0) / q;
        let unscaled = [
            width + squared + 1.0,
            2.0 * (squared - 1.0),
            1.0 - width + squared,
        ];
        let scaled = [
            amplified_width + 1.0 + squared,
            unscaled[1],
            1.0 - amplified_width + squared,
        ];
        let (numerator, denominator) = if gain < 0.0 {
            (unscaled, scaled)
        } else {
            (scaled, unscaled)
        };
        let norm = denominator[0];
        let [a1, a2] = [denominator[1] / norm, denominator[2] / norm];
        let feedforward = numerator.map(|value| value / norm);
        // Both denominator roots must lie inside the unit circle.
        (a2.abs() < 1.0
            && 1.0 + a1 + a2 > 0.0
            && 1.0 - a1 + a2 > 0.0
            && feedforward
                .iter()
                .all(|coefficient| coefficient.is_finite()))
        .then_some(Self {
            feedforward,
            feedback: [a1, a2],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_tables() -> Equalizer {
        Equalizer {
            edges: std::array::from_fn(|index| BandEdges {
                low_hz: 900.0 + index as f32 * 100.0,
                high_hz: 1100.0 + index as f32 * 100.0,
            }),
            weights: std::array::from_fn(|index| {
                let mut row = vec![0.0; TARGETS];
                row[2 * index] = 1.0;
                row
            }),
            per_band_q: vec![],
            default_q: [0.0, 0.0, 2.0],
        }
    }

    #[test]
    fn rejects_unverified_reference_and_invalid_tables() {
        assert!(matches!(
            BlackSharkEqConfig::from_reference_json(&vec![0; CONFIGURATION_BYTES]),
            Err(EqError::UnsupportedConfiguration)
        ));
        assert!(matches!(
            LeviathanEqConfig::from_reference_json(&vec![0; 161_980]),
            Err(EqError::UnsupportedLeviathanConfiguration)
        ));
        let mut table = synthetic_tables();
        table.weights[0].pop();
        assert!(matches!(
            FastEqConfig::from_tables(table),
            Err(EqError::InvalidConfiguration)
        ));
    }

    #[test]
    fn refuses_unsupported_rate_invalid_gain_and_unstable_filter() {
        let config = FastEqConfig::from_tables(synthetic_tables()).unwrap();
        assert!(matches!(
            config.prepare([0.0; GAINS], 44_100),
            Err(EqError::UnsupportedSampleRate)
        ));
        let mut bad = [0.0; GAINS];
        bad[4] = f32::NAN;
        assert!(matches!(
            config.prepare(bad, SAMPLE_RATE),
            Err(EqError::InvalidGain { band: 4 })
        ));
        bad[4] = 12.1;
        assert!(matches!(
            config.prepare(bad, SAMPLE_RATE),
            Err(EqError::InvalidGain { band: 4 })
        ));
        let mut table = synthetic_tables();
        table.per_band_q.push(BandQ {
            level: 4,
            values: [0.0; 3],
        });
        let config = FastEqConfig::from_tables(table).unwrap();
        bad[4] = 6.0;
        assert!(matches!(
            config.prepare(bad, SAMPLE_RATE),
            Err(EqError::UnstableSection { band: 4 })
        ));
    }

    #[test]
    fn flat_output_is_identity_and_nonfinite_samples_are_silent() {
        let config = FastEqConfig::from_tables(synthetic_tables()).unwrap();
        let mut eq = config.prepare([0.0; GAINS], SAMPLE_RATE).unwrap();
        for input in [0.0_f32, 0.01, -0.5, 1.5] {
            assert_eq!(eq.sample(input).to_bits(), input.to_bits());
        }
        assert_eq!(eq.sample(f32::NAN).to_bits(), 0.0_f32.to_bits());
        assert_eq!(eq.sample(f32::INFINITY).to_bits(), 0.0_f32.to_bits());
    }

    #[test]
    fn cut_and_boost_are_inverse_and_reset_clears_the_tail() {
        let config = FastEqConfig::from_tables(synthetic_tables()).unwrap();
        let mut boost = [0.0; GAINS];
        boost[0] = 6.0;
        let mut inverse = boost;
        inverse[0] = -6.0;
        let mut boost = config.prepare(boost, SAMPLE_RATE).unwrap();
        let mut cut = config.prepare(inverse, SAMPLE_RATE).unwrap();
        let first = boost.sample(0.125);
        assert!(first > 0.125);
        assert!((cut.sample(first) - 0.125).abs() <= f32::EPSILON);
        for _ in 0..4095 {
            assert!(cut.sample(boost.sample(0.0)).abs() <= f32::EPSILON);
        }
        boost.reset();
        assert_eq!(boost.sample(0.0).to_bits(), 0.0_f32.to_bits());
        assert_eq!(boost.sample(0.125).to_bits(), first.to_bits());
    }
}
