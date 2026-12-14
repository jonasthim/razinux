use super::{AssignmentLayer, ButtonAssignmentReport, Error, Query, Response};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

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
    pub fn matches_assignment(&self, selector: u8, report: &ButtonAssignmentReport) -> bool {
        self.selector == selector
            && self.function_id == report.function_id
            && self.data_size == report.data_size
            && self.data == report.data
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
