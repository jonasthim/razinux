use super::{AssignmentLayer, ButtonAssignmentReport, Error, Query, Response};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fmt,
    num::{NonZeroU8, NonZeroU16},
};

pub(super) const PAYLOAD_LEN: usize = 80;
const ROW_LEN: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonBankPage {
    First,
    Second,
    Third,
    Fourth,
}

impl ButtonBankPage {
    pub const ALL: [Self; 4] = [Self::First, Self::Second, Self::Third, Self::Fourth];

    fn offset(self) -> u8 {
        match self {
            Self::First => 0,
            Self::Second => 9,
            Self::Third => 18,
            Self::Fourth => 27,
        }
    }

    pub(super) fn selectors(self, layer: AssignmentLayer) -> [u8; 3] {
        [1, layer.selector(), self.offset()]
    }

    fn row_count(self) -> usize {
        (30 - usize::from(self.offset())).min(9)
    }

    pub(super) fn matches_rows(self, rows: &[ButtonBankRow]) -> bool {
        rows.len() == self.row_count()
            && rows
                .iter()
                .all(|row| row.selector != 0 && row.data_size <= 5)
    }

    pub(super) fn decode(
        self,
        layer: AssignmentLayer,
        payload: &[u8],
    ) -> Result<Vec<ButtonBankRow>, Error> {
        if payload[..3] != self.selectors(layer) {
            return Err(Error::SelectorMismatch);
        }
        let rows = payload[3..3 + self.row_count() * ROW_LEN]
            .chunks_exact(ROW_LEN)
            .map(|bytes| ButtonBankRow {
                selector: bytes[0],
                function_id: bytes[1],
                data_size: bytes[2],
                data: [bytes[3], bytes[4], bytes[5], bytes[6], bytes[7]],
            })
            .collect::<Vec<_>>();
        if self.matches_rows(&rows) {
            Ok(rows)
        } else {
            Err(Error::InvalidButtonBankPage)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ButtonBankRow {
    pub selector: u8,
    pub function_id: u8,
    pub data_size: u8,
    pub data: [u8; 5],
}

impl ButtonBankRow {
    pub const PROFILE_BUTTON_SELECTOR: u8 = 14;

    /// Input selectors and labels observed in the wired six-button bank.
    pub const WHEEL_INPUTS: [(u8, &'static str); 4] = [
        (52, "Wheel tilt left"),
        (53, "Wheel tilt right"),
        (9, "Wheel scroll up"),
        (10, "Wheel scroll down"),
    ];

    pub fn matches_assignment(&self, selector: u8, report: &ButtonAssignmentReport) -> bool {
        self.selector == selector
            && self.function_id == report.function_id
            && self.data_size == report.data_size
            && self.data == report.data
    }

    pub fn wheel_input_label(&self) -> Option<&'static str> {
        Self::WHEEL_INPUTS
            .into_iter()
            .find_map(|(selector, label)| (selector == self.selector).then_some(label))
    }

    /// Decode the measured vertical scroll outputs from a stored row.
    pub fn stored_scroll(&self) -> Option<StoredScroll> {
        let repeat_interval_ms = match (self.function_id, self.data_size, self.data) {
            (1, 1, [_, 0, 0, 0, 0]) => None,
            (14, 3, [_, high, low, 0, 0]) => {
                Some(NonZeroU16::new(u16::from_be_bytes([high, low]))?)
            }
            _ => return None,
        };
        let direction = match self.data[0] {
            9 => ScrollDirection::Up,
            10 => ScrollDirection::Down,
            _ => return None,
        };
        Some(StoredScroll {
            direction,
            repeat_interval_ms,
        })
    }

    pub fn stored_profile_switch(&self) -> Option<StoredProfileSwitch> {
        match (self.function_id, self.data_size, self.data) {
            (7, 1, [1, 0, 0, 0, 0]) => Some(StoredProfileSwitch::Next),
            (7, 1, [2, 0, 0, 0, 0]) => Some(StoredProfileSwitch::Previous),
            (7, 2, [3, id, 0, 0, 0]) => NonZeroU8::new(id).map(StoredProfileSwitch::ProfileId),
            (7, 1, [4, 0, 0, 0, 0]) => Some(StoredProfileSwitch::CycleUp),
            (7, 1, [5, 0, 0, 0, 0]) => Some(StoredProfileSwitch::CycleDown),
            _ => None,
        }
    }

    /// The profile-button rows from two already validated banks.
    pub fn profile_button_pair<'a>(
        normal: &'a [Self],
        alternate: &'a [Self],
    ) -> Option<[&'a Self; 2]> {
        normal.iter().zip(alternate).find_map(|(base, second)| {
            [base, second]
                .into_iter()
                .all(Self::is_profile_button_row)
                .then_some([base, second])
        })
    }

    pub fn is_profile_button_row(&self) -> bool {
        self.selector == Self::PROFILE_BUTTON_SELECTOR
            && usize::from(self.data_size) <= self.data.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredProfileSwitch {
    Next,
    Previous,
    CycleUp,
    CycleDown,
    ProfileId(NonZeroU8),
}

impl fmt::Display for StoredProfileSwitch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Next => "Next profile",
            Self::Previous => "Previous profile",
            Self::CycleUp => "Cycle profiles forwards",
            Self::CycleDown => "Cycle profiles backwards",
            Self::ProfileId(id) => return write!(formatter, "Stored profile ID {id}"),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollDirection {
    Up,
    Down,
}

impl ScrollDirection {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Up => "Scroll up",
            Self::Down => "Scroll down",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredScroll {
    pub direction: ScrollDirection,
    pub repeat_interval_ms: Option<NonZeroU16>,
}

impl fmt::Display for StoredScroll {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.direction.label())?;
        if let Some(interval) = self.repeat_interval_ms {
            write!(formatter, " ({interval} ms repeat)")?;
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ButtonBankReadError<E> {
    Query(E),
    UnexpectedPage,
    MismatchedSelectors,
}

/// Read both banks from the same caller-owned device transaction.
pub fn read_slot_one_button_banks<E>(
    mut query_device: impl FnMut(Query) -> Result<Response, E>,
) -> Result<[Vec<ButtonBankRow>; 2], ButtonBankReadError<E>> {
    let layers = [AssignmentLayer::Normal, AssignmentLayer::Hypershift];
    let mut banks = [Vec::new(), Vec::new()];
    for page in ButtonBankPage::ALL {
        for (layer, bank) in layers.into_iter().zip(&mut banks) {
            let query = Query::SlotOneButtonBankPage { layer, page };
            let response = query_device(query).map_err(ButtonBankReadError::Query)?;
            match response {
                Response::SlotOneButtonBankPage { ref rows, .. }
                    if query.matches_response(&response) =>
                {
                    bank.extend_from_slice(rows);
                }
                _ => return Err(ButtonBankReadError::UnexpectedPage),
            }
        }
    }

    let mut selectors = HashSet::with_capacity(banks[0].len());
    if banks[0].len() != banks[1].len()
        || banks[0].iter().zip(&banks[1]).any(|(normal, alternate)| {
            normal.selector != alternate.selector || !selectors.insert(normal.selector)
        })
    {
        return Err(ButtonBankReadError::MismatchedSelectors);
    }
    Ok(banks)
}
