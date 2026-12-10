//! Source-qualified Linux report intent. Relative values are raw signed counts.
use super::{MAX_DURATION_US, WorkspaceError};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{self, MapAccess, Visitor},
};
use std::{fmt, marker::PhantomData};

pub const MAX_LINUX_FRAME_SAMPLES: usize = 4096;
pub const MAX_INPUT_SAMPLES: usize = 65_536;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinuxRelativeAxis {
    X,
    Y,
    Wheel,
    HWheel,
    WheelHighResolution,
    HWheelHighResolution,
}
impl<'de> Deserialize<'de> for LinuxRelativeAxis {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let label = String::deserialize(d)?;
        match label.as_str() {
            "x" => Ok(Self::X),
            "y" => Ok(Self::Y),
            "wheel" => Ok(Self::Wheel),
            "h_wheel" => Ok(Self::HWheel),
            "wheel_high_resolution" => Ok(Self::WheelHighResolution),
            "h_wheel_high_resolution" => Ok(Self::HWheelHighResolution),
            _ => Err(de::Error::unknown_variant(
                &label,
                &[
                    "x",
                    "y",
                    "wheel",
                    "h_wheel",
                    "wheel_high_resolution",
                    "h_wheel_high_resolution",
                ],
            )),
        }
    }
}
impl LinuxRelativeAxis {
    pub fn linux_code(self) -> u16 {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Wheel => 8,
            Self::HWheel => 6,
            Self::WheelHighResolution => 11,
            Self::HWheelHighResolution => 12,
        }
    }
    pub fn from_linux_code(code: u16) -> Option<Self> {
        Some(match code {
            0 => Self::X,
            1 => Self::Y,
            8 => Self::Wheel,
            6 => Self::HWheel,
            11 => Self::WheelHighResolution,
            12 => Self::HWheelHighResolution,
            _ => return None,
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LinuxInputEvent {
    Key { code: u16, down: bool },
    Relative { axis: LinuxRelativeAxis, value: i32 },
}
impl<'de> Deserialize<'de> for LinuxInputEvent {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
        enum Fields {
            Key { code: u16, down: bool },
            Relative { axis: LinuxRelativeAxis, value: i32 },
        }
        let fields: Fields = map_only(d)?;
        Ok(match fields {
            Fields::Key { code, down } => Self::Key { code, down },
            Fields::Relative { axis, value } => Self::Relative { axis, value },
        })
    }
}
impl LinuxInputEvent {
    pub(crate) fn valid(&self) -> bool {
        match self {
            Self::Key { code, .. } => (1..=0x2ff).contains(code),
            Self::Relative { .. } => true,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinuxInputSample {
    pub at_us: u64,
    pub event: LinuxInputEvent,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinuxInputFrame {
    pub samples: Vec<LinuxInputSample>,
}

// Derived struct visitors also accept positional arrays. Public frame objects
// use only named maps, retaining derived duplicate/unknown-field checks inside.
pub(super) fn map_only<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<T, D::Error> {
    struct Object<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Object<T> {
        type Value = T;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a named input object")
        }
        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            T::deserialize(de::value::MapAccessDeserializer::new(map))
        }
    }
    d.deserialize_map(Object(PhantomData))
}
impl<'de> Deserialize<'de> for LinuxInputSample {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            at_us: u64,
            event: LinuxInputEvent,
        }
        let x: Fields = map_only(d)?;
        if x.at_us > MAX_DURATION_US || !x.event.valid() {
            return Err(de::Error::custom("Invalid Linux input sample"));
        }
        Ok(Self {
            at_us: x.at_us,
            event: x.event,
        })
    }
}
impl<'de> Deserialize<'de> for LinuxInputFrame {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            samples: Vec<LinuxInputSample>,
        }
        let fields: Fields = map_only(d)?;
        let frame = Self {
            samples: fields.samples,
        };
        frame
            .validate(MAX_DURATION_US, 0)
            .map_err(de::Error::custom)?;
        Ok(frame)
    }
}
impl LinuxInputFrame {
    pub fn validate(&self, report_at_us: u64, earliest_us: u64) -> Result<(), WorkspaceError> {
        if self.samples.is_empty()
            || self.samples.len() > MAX_LINUX_FRAME_SAMPLES
            || report_at_us > MAX_DURATION_US
        {
            return Err(WorkspaceError::Invalid(
                "Invalid Linux input frame size or report time".into(),
            ));
        }
        let mut last = earliest_us;
        for sample in &self.samples {
            if sample.at_us < last || sample.at_us > report_at_us || !sample.event.valid() {
                return Err(WorkspaceError::Invalid(
                    "Invalid Linux input frame sample or time".into(),
                ));
            }
            last = sample.at_us;
        }
        Ok(())
    }
}
