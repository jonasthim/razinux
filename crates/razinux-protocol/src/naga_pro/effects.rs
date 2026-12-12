//! Wired Naga Chroma effect observations, preserving the returned profile byte.
use super::{Error, Query, Response, lighting};
use serde::{Deserialize, Serialize};
use std::{fmt, num::NonZeroU8};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileSelector {
    Zero,
    One,
}

impl ProfileSelector {
    pub const fn byte(self) -> u8 {
        match self {
            Self::Zero => 0,
            Self::One => 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectReport {
    pub returned_profile: u8,
    pub effect_id: u8,
    pub flags: u8,
    pub rate: u8,
    pub colour_count: u8,
    pub trailing_bytes: Vec<u8>,
}

impl EffectReport {
    pub(super) fn is_valid(&self) -> bool {
        self.trailing_bytes.len() <= 74
    }
}

pub(super) fn valid_list(ids: &[u8]) -> bool {
    ids.len() <= 79
}

pub(super) fn decode_list(region: NonZeroU8, data: &[u8]) -> Result<Response, Error> {
    let [returned_region, ids @ ..] = data else {
        return Err(Error::LightingEffectLength(data.len()));
    };
    if !valid_list(ids) {
        return Err(Error::LightingEffectLength(data.len()));
    }
    if *returned_region != region.get() {
        return Err(Error::SelectorMismatch);
    }
    Ok(Response::LightingEffectList {
        region,
        ids: ids.to_vec(),
    })
}

pub(super) fn decode_report(
    region: NonZeroU8,
    requested_profile: ProfileSelector,
    data: &[u8],
) -> Result<Response, Error> {
    let [
        returned_profile,
        returned_region,
        effect_id,
        flags,
        rate,
        colour_count,
        trailing_bytes @ ..,
    ] = data
    else {
        return Err(Error::LightingEffectLength(data.len()));
    };
    if trailing_bytes.len() > 74 {
        return Err(Error::LightingEffectLength(data.len()));
    }
    if *returned_region != region.get() {
        return Err(Error::SelectorMismatch);
    }
    Ok(Response::LightingEffect {
        region,
        requested_profile,
        report: EffectReport {
            returned_profile: *returned_profile,
            effect_id: *effect_id,
            flags: *flags,
            rate: *rate,
            colour_count: *colour_count,
            trailing_bytes: trailing_bytes.to_vec(),
        },
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionEffects {
    pub region: lighting::Region,
    pub available_ids: Vec<u8>,
    pub selector_zero: EffectReport,
    pub selector_one: EffectReport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub samples: Vec<RegionEffects>,
}

impl Observation {
    pub fn is_valid(&self) -> bool {
        lighting::valid_ids(self.samples.iter().map(|sample| sample.region.id))
            && self.samples.iter().all(|sample| {
                valid_list(&sample.available_ids)
                    && sample.selector_zero.is_valid()
                    && sample.selector_one.is_valid()
            })
    }
}

pub fn effect_label(id: u8) -> Option<&'static str> {
    match id {
        0 => Some("Off"),
        1 => Some("Static"),
        2 => Some("Breathing"),
        3 => Some("Spectrum"),
        5 => Some("Reactive"),
        8 => Some("Custom frame"),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError<E> {
    Query(E),
    InvalidRegions,
    InvalidEffectList,
    InvalidEffect,
    RegionsChanged,
}

impl<E: fmt::Display> fmt::Display for ReadError<E> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Query(error) => error.fmt(out),
            Self::InvalidRegions => out.write_str("Invalid lighting region response"),
            Self::InvalidEffectList => out.write_str("Effect list did not match the query"),
            Self::InvalidEffect => out.write_str("Effect response did not match the query"),
            Self::RegionsChanged => {
                out.write_str("Lighting regions changed during the observation")
            }
        }
    }
}

/// Read both measured selectors and retain their replies separately. The caller
/// checks the operating context, even when the requests use profile byte zero.
pub fn read<E>(
    mut query: impl FnMut(Query) -> Result<Response, E>,
) -> Result<Vec<RegionEffects>, ReadError<E>> {
    let Response::LightingRegions { regions } =
        query(Query::LightingRegions {}).map_err(ReadError::Query)?
    else {
        return Err(ReadError::InvalidRegions);
    };
    if !lighting::valid_regions(&regions) {
        return Err(ReadError::InvalidRegions);
    }
    let mut samples = Vec::with_capacity(regions.len());
    for &region in &regions {
        let list = Query::LightingEffectList { region: region.id };
        let response = query(list).map_err(ReadError::Query)?;
        let Response::LightingEffectList {
            region: returned,
            ids,
        } = response
        else {
            return Err(ReadError::InvalidEffectList);
        };
        if returned != region.id || !valid_list(&ids) {
            return Err(ReadError::InvalidEffectList);
        }
        let mut read_effect = |profile| {
            let request = Query::LightingEffect {
                region: region.id,
                profile,
            };
            let response = query(request).map_err(ReadError::Query)?;
            let matches_query = request.matches_response(&response);
            if let Response::LightingEffect { report, .. } = response
                && matches_query
            {
                Ok(report)
            } else {
                Err(ReadError::InvalidEffect)
            }
        };
        samples.push(RegionEffects {
            region,
            available_ids: ids,
            selector_zero: read_effect(ProfileSelector::Zero)?,
            selector_one: read_effect(ProfileSelector::One)?,
        });
    }
    if query(Query::LightingRegions {}).map_err(ReadError::Query)?
        != (Response::LightingRegions { regions })
    {
        return Err(ReadError::RegionsChanged);
    }
    Ok(samples)
}
