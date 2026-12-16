//! Software-reference wire codec for the Naga V2 Pro haptic wheel.
use crate::{
    frame25::{Protocol25Encoder, ReplyError, decode_reply},
    protocol25::CommandStatus,
};

mod acceleration;
mod browser;
mod curve;
mod custom;
mod modes;

pub use acceleration::{
    AccelerationApplyError, AccelerationExchangeError, AccelerationObservation,
};
pub use browser::{BrowserModeApplyError, BrowserModeExchangeError, BrowserModeObservation};
pub use curve::{CompiledCustomMode, Curve};
pub use custom::{
    CustomApplyError, CustomExchangeError, CustomField, CustomObservation, CustomWrite, TableLimit,
};
pub use modes::{ModeApplyError, ModeExchangeError, ModeObservation, Modes};

const CLASS: u8 = 0x15;
const MAX_STAGES: u8 = 6;
const CHUNK_POINTS: u16 = 8;
const CUSTOM_STAGE: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Preset {
    Standard = 0x81,
    Distinct = 0x82,
    Fine = 0x83,
    Adaptive = 0x84,
    Smooth = 0x85,
    Custom = 0x86,
}

impl TryFrom<u8> for Preset {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Error> {
        match value {
            0x81 => Ok(Self::Standard),
            0x82 => Ok(Self::Distinct),
            0x83 => Ok(Self::Fine),
            0x84 => Ok(Self::Adaptive),
            0x85 => Ok(Self::Smooth),
            0x86 => Ok(Self::Custom),
            _ => Err(Error::Value),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Table {
    Clockwise = 1,
    CounterClockwise = 2,
    Velocity = 3,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Generator {
    pub enabled: bool,
    pub alternate_current: u8,
    /// Clockwise reduction and index angles, then counter-clockwise reduction and index angles.
    pub angles: [f32; 4],
    /// The advertised lengths of the clockwise, counter-clockwise and velocity tables.
    pub points: [u16; 3],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Direction {
    pub steps: u8,
    pub tension: u8,
    pub coordinates: [[u8; 2]; 5],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata {
    pub order: u8,
    pub enabled: bool,
    pub linked: bool,
    pub up: Direction,
    pub down: Direction,
}

#[derive(Debug)]
pub enum Request<'a> {
    ReadActive(u8),
    SetActive {
        slot: u8,
        ordinal: u8,
    },
    ReadOrder(u8),
    SetOrder {
        slot: u8,
        active: u8,
        presets: &'a [Preset],
    },
    ReadAcceleration(u8),
    SetAcceleration {
        slot: u8,
        enabled: bool,
    },
    ReadPointBudget,
    ReadBrowserMode,
    SetBrowserMode(bool),
    ReadMetadata(u8),
    WriteMetadata {
        slot: u8,
        metadata: &'a Metadata,
    },
    ReadGenerator {
        slot: u8,
        stage: u8,
    },
    WriteGenerator {
        slot: u8,
        stage: u8,
        generator: &'a Generator,
    },
    ReadTable {
        slot: u8,
        stage: u8,
        table: Table,
        offset: u16,
        count: u16,
    },
    WriteTable {
        slot: u8,
        stage: u8,
        table: Table,
        offset: u16,
        points: &'a [[f32; 2]],
    },
}

#[derive(Debug, PartialEq)]
pub enum Observation {
    /// The command returned success. A separate read is required to verify the setting.
    Acknowledged,
    Active(u8),
    Order {
        active: u8,
        presets: Vec<Preset>,
    },
    Acceleration(bool),
    PointBudget([u16; 3]),
    /// Global browsing mode. The device reports zero for off and nonzero for on.
    BrowserMode(bool),
    Metadata(Option<Metadata>),
    Generator(Generator),
    Table(Vec<[f32; 2]>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Value,
    InvalidPayload,
    Frame(ReplyError),
    Status(CommandStatus),
    Correspondence,
}

impl Request<'_> {
    fn header(&self) -> [u8; 3] {
        let (size, code) = match self {
            Self::ReadAcceleration(_) => return [2, 0x02, 0x96],
            Self::SetAcceleration { .. } => return [2, 0x02, 0x16],
            Self::ReadActive(_) => (2, 0x80),
            Self::SetActive { .. } => (2, 0x00),
            Self::ReadOrder(_) => (9, 0x87),
            Self::SetOrder { .. } => (9, 0x07),
            Self::ReadPointBudget => (6, 0x85),
            Self::ReadBrowserMode => (1, 0x88),
            Self::SetBrowserMode(_) => (1, 0x08),
            Self::ReadMetadata(_) => (80, 0x89),
            Self::WriteMetadata { .. } => (80, 0x09),
            Self::ReadGenerator { .. } => (80, 0x83),
            Self::WriteGenerator { .. } => (80, 0x03),
            Self::ReadTable { .. } => (80, 0x84),
            Self::WriteTable { .. } => (80, 0x04),
        };
        [size, CLASS, code]
    }

    fn slot(&self) -> Option<u8> {
        match *self {
            Self::ReadPointBudget | Self::ReadBrowserMode | Self::SetBrowserMode(_) => None,
            Self::ReadAcceleration(slot)
            | Self::ReadActive(slot)
            | Self::ReadOrder(slot)
            | Self::ReadMetadata(slot)
            | Self::SetAcceleration { slot, .. }
            | Self::SetActive { slot, .. }
            | Self::SetOrder { slot, .. }
            | Self::WriteMetadata { slot, .. }
            | Self::ReadGenerator { slot, .. }
            | Self::WriteGenerator { slot, .. }
            | Self::ReadTable { slot, .. }
            | Self::WriteTable { slot, .. } => Some(slot),
        }
    }

    pub fn encode(&self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], Error> {
        let data = self.data()?;
        encoder
            .encode(self.header(), &data, None)
            .map_err(|_| Error::Value)
    }

    fn data(&self) -> Result<[u8; 80], Error> {
        let mut data = [0; 80];
        if let Some(slot) = self.slot() {
            if !valid_slot(slot) {
                return Err(Error::Value);
            }
            data[0] = slot;
        }
        match *self {
            Self::ReadAcceleration(_)
            | Self::ReadActive(_)
            | Self::ReadOrder(_)
            | Self::ReadPointBudget
            | Self::ReadBrowserMode
            | Self::ReadMetadata(_) => {}
            Self::SetAcceleration { enabled, .. } => data[1] = enabled.into(),
            Self::SetActive { ordinal, .. } => data[1] = stage_ordinal(ordinal)?,
            Self::SetBrowserMode(enabled) => data[0] = enabled.into(),
            Self::SetOrder {
                active, presets, ..
            } => {
                if !valid_order(active, presets) {
                    return Err(Error::Value);
                }
                data[1] = active;
                data[2] = presets.len() as u8;
                for (destination, preset) in data[3..].iter_mut().zip(presets) {
                    *destination = *preset as u8;
                }
            }
            Self::WriteMetadata { metadata, .. } => {
                let order = stage_ordinal(metadata.order)?;
                data[1..9].copy_from_slice(&[
                    40,
                    order,
                    metadata.enabled.into(),
                    metadata.linked.into(),
                    metadata.up.steps,
                    metadata.up.tension,
                    metadata.down.steps,
                    metadata.down.tension,
                ]);
                write_direction(&mut data[9..21], &metadata.up)?;
                write_direction(&mut data[21..33], &metadata.down)?;
            }
            Self::ReadGenerator { stage, .. } => data[1] = stage_ordinal(stage)?,
            Self::WriteGenerator {
                stage, generator, ..
            } => {
                data[1] = stage_ordinal(stage)?;
                data[2] = generator.enabled.into();
                data[3] = generator.alternate_current;
                write_floats(&mut data[4..20], generator.angles)?;
                for (destination, points) in data[20..26].chunks_exact_mut(2).zip(generator.points)
                {
                    destination.copy_from_slice(&points.to_be_bytes());
                }
            }
            Self::ReadTable {
                stage,
                table,
                offset,
                count,
                ..
            } => {
                table_header(&mut data, stage, table, offset, count)?;
            }
            Self::WriteTable {
                stage,
                table,
                offset,
                points,
                ..
            } => {
                let count = u16::try_from(points.len()).map_err(|_| Error::Value)?;
                table_header(&mut data, stage, table, offset, count)?;
                write_floats(&mut data[7..], points.iter().flatten().copied())?;
            }
        }
        Ok(data)
    }

    pub fn decode(&self, sent: &[u8; 90], received: &[u8]) -> Result<Observation, Error> {
        let data = self.data()?;
        let header = self.header();
        let size = usize::from(header[0]);
        if sent[5..8] != header || sent[8..8 + size] != data[..size] {
            return Err(Error::Correspondence);
        }
        let reply = decode_reply(received, sent).map_err(Error::Frame)?;
        if reply.status != CommandStatus::Success {
            return Err(Error::Status(reply.status));
        }
        let bytes = reply.payload;
        match *self {
            Self::ReadAcceleration(slot) => {
                let [returned_slot, state] = prefix::<2>(bytes)?;
                selector(returned_slot, slot)?;
                flag(state).map(Observation::Acceleration)
            }
            Self::ReadActive(slot) => {
                let data = prefix::<2>(bytes)?;
                selector(data[0], slot)?;
                Ok(Observation::Active(stage_ordinal(data[1])?))
            }
            Self::ReadOrder(slot) => {
                let data = prefix::<3>(bytes)?;
                selector(data[0], slot)?;
                let count = usize::from(data[2]);
                if count > usize::from(MAX_STAGES) || !(1..=data[2]).contains(&data[1]) {
                    return Err(Error::InvalidPayload);
                }
                let presets = bytes
                    .get(3..3 + count)
                    .ok_or(Error::InvalidPayload)?
                    .iter()
                    .copied()
                    .map(Preset::try_from)
                    .collect::<Result<Vec<_>, _>>()?;
                if presets
                    .iter()
                    .enumerate()
                    .any(|(i, preset)| presets[..i].contains(preset))
                {
                    return Err(Error::InvalidPayload);
                }
                Ok(Observation::Order {
                    active: data[1],
                    presets,
                })
            }
            Self::ReadPointBudget => {
                let bytes = prefix::<6>(bytes)?;
                Ok(Observation::PointBudget([
                    read_u16(&bytes[0..2]),
                    read_u16(&bytes[2..4]),
                    read_u16(&bytes[4..6]),
                ]))
            }
            Self::ReadBrowserMode => Ok(Observation::BrowserMode(prefix::<1>(bytes)?[0] != 0)),
            Self::ReadMetadata(slot) => decode_metadata(slot, bytes).map(Observation::Metadata),
            Self::ReadGenerator { slot, stage } => {
                let bytes = prefix::<26>(bytes)?;
                selector(bytes[0], slot)?;
                selector(bytes[1], stage)?;
                Ok(Observation::Generator(Generator {
                    enabled: flag(bytes[2])?,
                    alternate_current: bytes[3],
                    angles: [
                        read_float(&bytes[4..8])?,
                        read_float(&bytes[8..12])?,
                        read_float(&bytes[12..16])?,
                        read_float(&bytes[16..20])?,
                    ],
                    points: [
                        read_u16(&bytes[20..22]),
                        read_u16(&bytes[22..24]),
                        read_u16(&bytes[24..26]),
                    ],
                }))
            }
            Self::ReadTable { count, .. } => {
                if prefix::<7>(bytes)? != data[..7] {
                    return Err(Error::Correspondence);
                }
                let points = bytes
                    .get(7..7 + 8 * usize::from(count))
                    .ok_or(Error::InvalidPayload)?;
                points
                    .chunks_exact(8)
                    .map(|point| Ok([read_float(&point[..4])?, read_float(&point[4..])?]))
                    .collect::<Result<_, _>>()
                    .map(Observation::Table)
            }
            _ => Ok(Observation::Acknowledged),
        }
    }
}

fn prefix<const N: usize>(bytes: &[u8]) -> Result<[u8; N], Error> {
    bytes.first_chunk().copied().ok_or(Error::InvalidPayload)
}

fn selector(actual: u8, expected: u8) -> Result<(), Error> {
    if actual == expected {
        Ok(())
    } else {
        Err(Error::Correspondence)
    }
}

fn flag(value: u8) -> Result<bool, Error> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Error::InvalidPayload),
    }
}

fn valid_slot(slot: u8) -> bool {
    (1..=5).contains(&slot)
}

fn valid_order(active: u8, presets: &[Preset]) -> bool {
    presets.len() <= usize::from(MAX_STAGES)
        && (1..=presets.len()).contains(&usize::from(active))
        && presets
            .iter()
            .enumerate()
            .all(|(index, preset)| !presets[..index].contains(preset))
}

fn stage_ordinal(stage: u8) -> Result<u8, Error> {
    if (1..=MAX_STAGES).contains(&stage) {
        Ok(stage)
    } else {
        Err(Error::Value)
    }
}

fn table_header(
    data: &mut [u8; 80],
    stage: u8,
    table: Table,
    offset: u16,
    count: u16,
) -> Result<(), Error> {
    if !(1..=CHUNK_POINTS).contains(&count) || offset.checked_add(count).is_none() {
        return Err(Error::Value);
    }
    data[1] = stage_ordinal(stage)?;
    data[2] = table as u8;
    data[3..5].copy_from_slice(&offset.to_be_bytes());
    data[5..7].copy_from_slice(&count.to_be_bytes());
    Ok(())
}

fn write_floats(data: &mut [u8], values: impl IntoIterator<Item = f32>) -> Result<(), Error> {
    for (bytes, value) in data.chunks_exact_mut(4).zip(values) {
        if !value.is_finite() {
            return Err(Error::Value);
        }
        bytes.copy_from_slice(&value.to_le_bytes());
    }
    Ok(())
}

fn read_float(bytes: &[u8]) -> Result<f32, Error> {
    let value = f32::from_le_bytes(prefix(bytes)?);
    value
        .is_finite()
        .then_some(value)
        .ok_or(Error::InvalidPayload)
}

fn read_u16(bytes: &[u8]) -> u16 {
    u16::from_be_bytes([bytes[0], bytes[1]])
}

fn write_direction(data: &mut [u8], direction: &Direction) -> Result<(), Error> {
    if !(8..=96).contains(&direction.steps)
        || direction.tension > 100
        || direction
            .coordinates
            .iter()
            .flatten()
            .any(|&value| value > 100)
    {
        return Err(Error::Value);
    }
    for (cell, value) in data
        .iter_mut()
        .zip(direction.coordinates.iter().flatten().copied())
    {
        *cell = value;
    }
    data[10..].fill(0xff);
    Ok(())
}

fn decode_metadata(slot: u8, bytes: &[u8]) -> Result<Option<Metadata>, Error> {
    let [profile, size] = prefix::<2>(bytes)?;
    selector(profile, slot)?;
    if size == 0 {
        return Ok(None);
    }
    if size != 40 {
        return Err(Error::InvalidPayload);
    }
    let bytes = prefix::<40>(bytes)?;
    let direction = |steps, tension, points: &[u8]| Direction {
        steps,
        tension,
        coordinates: std::array::from_fn(|index| [points[2 * index], points[2 * index + 1]]),
    };
    Ok(Some(Metadata {
        order: stage_ordinal(bytes[2])?,
        enabled: flag(bytes[3])?,
        linked: flag(bytes[4])?,
        up: direction(bytes[5], bytes[6], &bytes[9..19]),
        down: direction(bytes[7], bytes[8], &bytes[21..31]),
    }))
}
