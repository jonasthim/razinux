//! Selector identities and assignment templates observed in the pinned engines.

use super::{
    ObservedLayout,
    catalogue_keys::{BLACKWIDOW_KEYS, HUNTSMAN_STOCK_KEYS, HUNTSMAN_UK_KEYS},
};
use crate::keyboard25::onboard_edit::snapshot::mapping::MappingLayout;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogueKey {
    pub selector: u8,
    pub input_id: &'static str,
    pub default_usage: u8,
}

impl CatalogueKey {
    pub(super) const fn new(selector: u8, input_id: &'static str, default_usage: u8) -> Self {
        Self {
            selector,
            input_id,
            default_usage,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KeyboardKeyCatalogue {
    pub keys: &'static [CatalogueKey],
    layout: ObservedLayout,
}

impl KeyboardKeyCatalogue {
    pub(super) fn for_layout(layout: ObservedLayout) -> Self {
        let keys = match layout {
            ObservedLayout::BlackWidow => BLACKWIDOW_KEYS,
            ObservedLayout::HuntsmanStock => HUNTSMAN_STOCK_KEYS,
            ObservedLayout::HuntsmanUk => HUNTSMAN_UK_KEYS,
        };
        Self { keys, layout }
    }

    pub fn assignment_mapping(self) -> MappingLayout {
        let (hypershift, omitted_hypershift) = match self.layout {
            ObservedLayout::BlackWidow => (BLACKWIDOW_HYPERSHIFT_RANGES, &[][..]),
            ObservedLayout::HuntsmanStock => (HUNTSMAN_HYPERSHIFT_RANGES, &[][..]),
            ObservedLayout::HuntsmanUk => (HUNTSMAN_HYPERSHIFT_RANGES, HUNTSMAN_UK_HASH_OMISSIONS),
        };
        MappingLayout {
            input_ids: self
                .keys
                .iter()
                .map(|key| (key.selector, key.input_id.to_owned()))
                .collect(),
            normal_keys: key_templates(NORMAL_RANGES),
            hypershift_keys: key_templates(hypershift),
            omitted_hypershift,
        }
    }
}

/// The pinned engines use the same keyboard group wire-to-JSON shape for
/// these usages. Extended keys add two ordered fields to the plain shape.
fn key_templates(ranges: &[(u8, u8)]) -> BTreeMap<u8, Value> {
    ranges
        .iter()
        .flat_map(|&(first, last)| first..=last)
        .map(|usage| {
            let key = json!({"HID": usage.to_string(), "flag": 0, "pageID": "7"});
            let group = if EXTENDED_USAGES.contains(&usage) {
                json!({"key": key, "modifiers": ["Extended_Key"], "extendedKey": "Extended_00"})
            } else {
                json!({"key": key, "modifiers": []})
            };
            (usage, group)
        })
        .collect()
}

const NORMAL_RANGES: &[(u8, u8)] = &[(4, 101), (103, 115), (135, 139), (144, 145), (224, 231)];
const BLACKWIDOW_HYPERSHIFT_RANGES: &[(u8, u8)] = &[
    (4, 65),
    (70, 71),
    (73, 100),
    (103, 115),
    (135, 139),
    (144, 145),
    (224, 231),
];
const HUNTSMAN_HYPERSHIFT_RANGES: &[(u8, u8)] = &[
    (4, 42),
    (44, 56),
    (58, 64),
    (70, 71),
    (79, 101),
    (103, 115),
    (135, 139),
    (144, 145),
    (224, 224),
    (226, 231),
];
const EXTENDED_USAGES: &[u8] = &[
    70, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 88, 101, 227, 228, 230, 231,
];

// The Huntsman collector stores selector 120 and then fails while comparing
// its absent default Fn template. Its catch ends the current eight-row batch.
const HUNTSMAN_UK_HASH_OMISSIONS: &[u8] = &[121, 122, 123, 124, 125, 126];
