//! Selects the observed keyboard assignment collection layout.
//! The edition decoder and selector evidence is recorded in
//! docs/research/keyboard-assignment-transport.md.

use super::onboard_edit::snapshot::{ReadStrategy, SlotRead};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardModel {
    BlackWidowV4,
    HuntsmanV3Pro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct KeyboardEdition {
    pub keyboard_layout: u8,
    pub edition: u8,
    pub firmware_id: u8,
}

impl KeyboardModel {
    /// Select only layouts advertised by the pinned product configuration.
    /// An unrecognised layout never inherits a guessed button list.
    pub fn slot_read(self, keyboard_layout: u8, slot: NonZeroU8) -> Option<SlotRead<'static>> {
        let (strategy, button_ids, ignored_hypershift) = match self {
            Self::BlackWidowV4 if BLACKWIDOW_LAYOUTS.contains(&keyboard_layout) => {
                (ReadStrategy::Single, BLACKWIDOW_BUTTONS, &[][..])
            }
            Self::HuntsmanV3Pro if HUNTSMAN_STOCK_LAYOUTS.contains(&keyboard_layout) => (
                ReadStrategy::Batch,
                HUNTSMAN_STOCK_BUTTONS,
                HUNTSMAN_IGNORED_HYPERSHIFT,
            ),
            Self::HuntsmanV3Pro if HUNTSMAN_UK_LAYOUTS.contains(&keyboard_layout) => (
                ReadStrategy::Batch,
                HUNTSMAN_UK_BUTTONS,
                HUNTSMAN_IGNORED_HYPERSHIFT,
            ),
            _ => return None,
        };
        Some(SlotRead {
            slot,
            strategy,
            button_ids,
            ignored_normal: &[],
            ignored_hypershift,
        })
    }
}

const BLACKWIDOW_LAYOUTS: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 15, 16, 17, 18];

const HUNTSMAN_STOCK_LAYOUTS: &[u8] = &[1, 8, 9, 12];

const HUNTSMAN_UK_LAYOUTS: &[u8] = &[3, 4, 6, 7, 10];

const HUNTSMAN_IGNORED_HYPERSHIFT: &[u8] = &[75, 80, 85, 76, 81, 86];

const BLACKWIDOW_BUTTONS: &[u8] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
    51, 52, 53, 54, 55, 56, 57, 58, 60, 61, 62, 64, 75, 76, 79, 80, 81, 83, 84, 85, 86, 89, 90, 91,
    92, 93, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 108, 110, 112, 113, 114, 115,
    116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 129, 150, 151, 152, 153, 154,
];

const HUNTSMAN_STOCK_BUTTONS: &[u8] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
    28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 43, 44, 46, 47, 48, 49, 50, 51, 52, 53,
    54, 55, 57, 58, 60, 61, 62, 64, 75, 76, 79, 80, 81, 83, 84, 85, 86, 89, 90, 91, 92, 93, 95, 96,
    97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 108, 110, 112, 113, 114, 115, 116, 117, 118,
    124, 125, 129,
];

const HUNTSMAN_UK_BUTTONS: &[u8] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
    28, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52,
    53, 54, 55, 57, 58, 60, 61, 62, 64, 75, 76, 79, 80, 81, 83, 84, 85, 86, 89, 90, 91, 92, 93, 95,
    96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 108, 110, 112, 113, 114, 115, 116, 117, 118,
    119, 120, 121, 122, 123, 124, 125, 126, 129,
];
