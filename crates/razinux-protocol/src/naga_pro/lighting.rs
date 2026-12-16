//! Slot 1 brightness and raw lighting region descriptors from the wired Naga.
use super::{Error, Query, Response};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;

pub const MAX_REGIONS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub id: NonZeroU8,
    pub update_rate: u8,
    pub data_type: u8,
    pub array_x: u8,
    pub array_y: u8,
}

impl Region {
    pub fn label(self) -> Option<&'static str> {
        match self.id.get() {
            1 => Some("Scroll wheel"),
            4 => Some("Logo"),
            5 => Some("Backlight"),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrightnessSample {
    pub region: Region,
    pub raw: u8,
}

/// Stored region brightness for the observed wired Naga context and slot 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub samples: Vec<BrightnessSample>,
}

impl Observation {
    pub fn is_valid(&self) -> bool {
        valid_ids(self.samples.iter().map(|sample| sample.region.id))
    }
}

pub const WIRED_SLOT_ONE_CONTEXT: [(Query, Response); 3] = [
    (
        Query::DeviceMode {},
        Response::DeviceMode {
            mode: 0,
            parameter: 0,
        },
    ),
    (
        Query::ActiveProfile {},
        Response::ActiveProfile { profile_id: 1 },
    ),
    (Query::Sideplate {}, Response::Sideplate { status: 4 }),
];

pub(super) fn valid_ids(mut ids: impl ExactSizeIterator<Item = NonZeroU8>) -> bool {
    let mut seen = [false; 256];
    ids.len() <= MAX_REGIONS
        && ids.all(|id| !std::mem::replace(&mut seen[usize::from(id.get())], true))
}

pub(super) fn valid_regions(regions: &[Region]) -> bool {
    valid_ids(regions.iter().map(|region| region.id))
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError<E> {
    Query(E),
    InvalidRegions,
    UnexpectedBrightness,
    RegionsChanged,
}

impl<E: std::fmt::Display> std::fmt::Display for ReadError<E> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Query(error) => error.fmt(out),
            Self::InvalidRegions => out.write_str("Invalid lighting region response"),
            Self::UnexpectedBrightness => {
                out.write_str("The brightness response did not match the requested region")
            }
            Self::RegionsChanged => {
                out.write_str("Lighting regions changed during the observation")
            }
        }
    }
}

/// Raw brightness from each of the measured selectors for a single region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrightnessSelectors {
    pub region: Region,
    pub live: u8,
    pub slot_one: u8,
}

/// Read each reported region precisely once, with a matching region list
/// before and after the batch. The caller verifies the wired slot context.
pub fn read_slot_one<E>(
    mut query: impl FnMut(Query) -> Result<Response, E>,
) -> Result<Observation, ReadError<E>> {
    let samples = read_stable_regions(&mut query, |region, query| {
        let raw = read_stored_brightness(region.id, query)?;
        Ok(BrightnessSample { region, raw })
    })?;
    Ok(Observation { samples })
}

/// Read live and slot 1 brightness for each reported region. The caller must
/// admit the observed firmware and verify the operating context around this batch.
pub fn read_brightness_selectors<E>(
    mut query: impl FnMut(Query) -> Result<Response, E>,
) -> Result<Vec<BrightnessSelectors>, ReadError<E>> {
    read_stable_regions(&mut query, |region, query| {
        let Response::LiveBrightness {
            region: returned,
            raw: live,
        } = query(Query::LiveBrightness { region: region.id }).map_err(ReadError::Query)?
        else {
            return Err(ReadError::UnexpectedBrightness);
        };
        if returned != region.id {
            return Err(ReadError::UnexpectedBrightness);
        }
        let slot_one = read_stored_brightness(region.id, query)?;
        Ok(BrightnessSelectors {
            region,
            live,
            slot_one,
        })
    })
}

fn read_stored_brightness<E>(
    region: NonZeroU8,
    query: &mut impl FnMut(Query) -> Result<Response, E>,
) -> Result<u8, ReadError<E>> {
    match query(Query::SlotOneBrightness { region }).map_err(ReadError::Query)? {
        Response::SlotOneBrightness {
            region: returned,
            raw,
        } if returned == region => Ok(raw),
        _ => Err(ReadError::UnexpectedBrightness),
    }
}

fn read_stable_regions<T, E, F>(
    query: &mut F,
    mut read: impl FnMut(Region, &mut F) -> Result<T, ReadError<E>>,
) -> Result<Vec<T>, ReadError<E>>
where
    F: FnMut(Query) -> Result<Response, E>,
{
    let Response::LightingRegions { regions } =
        query(Query::LightingRegions {}).map_err(ReadError::Query)?
    else {
        return Err(ReadError::InvalidRegions);
    };
    if !valid_regions(&regions) {
        return Err(ReadError::InvalidRegions);
    }
    let samples = regions
        .iter()
        .copied()
        .map(|region| read(region, query))
        .collect::<Result<_, _>>()?;
    if query(Query::LightingRegions {}).map_err(ReadError::Query)?
        != (Response::LightingRegions { regions })
    {
        return Err(ReadError::RegionsChanged);
    }
    Ok(samples)
}

pub(super) fn decode_regions(payload: &[u8]) -> Result<Vec<Region>, Error> {
    let rows = payload.chunks_exact(5);
    if !rows.remainder().is_empty() || rows.len() > MAX_REGIONS {
        return Err(Error::LightingRegions);
    }
    let regions: Vec<_> = rows
        .map(|row| {
            Ok(Region {
                id: NonZeroU8::new(row[0]).ok_or(Error::LightingRegions)?,
                update_rate: row[1],
                data_type: row[2],
                array_x: row[3],
                array_y: row[4],
            })
        })
        .collect::<Result<_, Error>>()?;
    if !valid_regions(&regions) {
        return Err(Error::LightingRegions);
    }
    Ok(regions)
}

/// Matches the reference getter's ceiling conversion from its raw byte.
pub fn brightness_percent(raw: u8) -> u8 {
    (u16::from(raw) * 100).div_ceil(255) as u8
}
