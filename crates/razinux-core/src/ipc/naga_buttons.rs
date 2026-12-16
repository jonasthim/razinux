use crate::inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID};
pub use razinux_protocol::naga_pro::{
    AssignmentLayer, ButtonAssignmentReport, ButtonBankRow, NagaButton, NagaKeyModifier,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ButtonAssignmentSample {
    pub button: NagaButton,
    pub requested_layer: AssignmentLayer,
    pub report: ButtonAssignmentReport,
}

/// Slot 1 on firmware 2.1 in mode 0/0 with a verified sideplate read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaButtonObservation {
    pub sideplate_status: u8,
    pub samples: Vec<ButtonAssignmentSample>,
    /// Buttons whose reported assignments matched both complete onboard banks.
    pub bank_verified: Vec<NagaButton>,
    /// Wheel rows obtained directly from the two validated onboard banks.
    pub wheel_banks: Option<NagaWheelBanks>,
    /// Profile button in the Normal and Hypershift banks, in that order.
    pub profile_button_rows: Option<[ButtonBankRow; 2]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NagaWheelBanks([[ButtonBankRow; 4]; 2]);

impl NagaWheelBanks {
    pub fn from_banks(banks: &[Vec<ButtonBankRow>; 2]) -> Option<Self> {
        let select = |bank: &[ButtonBankRow]| {
            let rows = ButtonBankRow::WHEEL_INPUTS
                .into_iter()
                .map(|(selector, _)| {
                    let mut matches = bank.iter().filter(|row| row.selector == selector);
                    let row = matches.next()?;
                    (matches.next().is_none() && usize::from(row.data_size) <= row.data.len())
                        .then(|| row.clone())
                })
                .collect::<Option<Vec<_>>>()?;
            rows.try_into().ok()
        };
        Some(Self([select(&banks[0])?, select(&banks[1])?]))
    }

    pub fn rows(&self, layer: AssignmentLayer) -> &[ButtonBankRow] {
        &self.0[usize::from(layer.selector())]
    }

    fn is_valid(&self) -> bool {
        self.0.iter().all(|bank| {
            bank.iter()
                .zip(ButtonBankRow::WHEEL_INPUTS)
                .all(|(row, (selector, _))| {
                    row.selector == selector && usize::from(row.data_size) <= row.data.len()
                })
        })
    }
}

impl NagaButtonObservation {
    pub fn buttons_for_context(product_id: u16, sideplate_status: u8) -> Option<Vec<NagaButton>> {
        let side = match (product_id, sideplate_status) {
            (NAGA_PRO_WIRED_PID | NAGA_PRO_RECEIVER_PID, 3) => &NagaButton::TWELVE_KEY_SIDE[..],
            (NAGA_PRO_WIRED_PID, 4) => &NagaButton::SIX_KEY_SIDE[..],
            (NAGA_PRO_RECEIVER_PID, 4) => &[][..],
            _ => return None,
        };
        Some(
            NagaButton::TOP
                .into_iter()
                .chain(side.iter().copied())
                .collect(),
        )
    }

    pub fn is_valid(&self) -> bool {
        [NAGA_PRO_WIRED_PID, NAGA_PRO_RECEIVER_PID]
            .into_iter()
            .any(|product_id| self.is_valid_for(product_id))
    }

    pub fn is_valid_for(&self, product_id: u16) -> bool {
        let Some(buttons) = Self::buttons_for_context(product_id, self.sideplate_status) else {
            return false;
        };
        if !self.bank_verified.is_empty()
            && (product_id != NAGA_PRO_WIRED_PID
                || self.sideplate_status != 4
                || self.bank_verified.len()
                    != buttons
                        .iter()
                        .filter(|button| self.bank_verified.contains(button))
                        .count())
        {
            return false;
        }
        if (self.wheel_banks.is_some() || self.profile_button_rows.is_some())
            && (product_id != NAGA_PRO_WIRED_PID || self.sideplate_status != 4)
        {
            return false;
        }
        if self
            .wheel_banks
            .as_ref()
            .is_some_and(|wheel| !wheel.is_valid())
            || self
                .profile_button_rows
                .as_ref()
                .is_some_and(|rows| !rows.iter().all(ButtonBankRow::is_profile_button_row))
        {
            return false;
        }
        let count = buttons.len();
        let expected = AssignmentLayer::READBACK_ORDER
            .into_iter()
            .flat_map(|layer| buttons.iter().copied().map(move |button| (layer, button)));
        self.samples.len() == count * AssignmentLayer::READBACK_ORDER.len()
            && self
                .samples
                .iter()
                .zip(expected)
                .all(|(sample, (layer, button))| {
                    sample.requested_layer == layer
                        && sample.button == button
                        && sample.report.is_valid()
                })
            && self.samples[..count] == self.samples[2 * count..]
    }

    #[cfg(feature = "naga-side-button-write-lab")]
    pub fn verified_shared_wired_reports(
        &self,
        button: NagaButton,
    ) -> Option<[&ButtonAssignmentReport; 2]> {
        if self.sideplate_status != 4
            || !NagaButton::SIX_KEY_SIDE.contains(&button)
            || !self.bank_verified.contains(&button)
        {
            return None;
        }
        let report = |layer| {
            self.rows(layer)
                .iter()
                .find(|sample| sample.button == button && sample.requested_layer == layer)
                .map(|sample| &sample.report)
        };
        let normal = report(AssignmentLayer::Normal)?;
        let alternate = report(AssignmentLayer::Hypershift)?;
        (normal.reported_mode < 2 && normal.reported_mode == alternate.reported_mode)
            .then_some([normal, alternate])
    }

    pub fn rows(&self, layer: AssignmentLayer) -> &[ButtonAssignmentSample] {
        let count = self.samples.len() / AssignmentLayer::READBACK_ORDER.len();
        let start = usize::from(layer.selector()) * count;
        &self.samples[start..start + count]
    }

    pub fn wheel_rows(&self, layer: AssignmentLayer) -> &[ButtonBankRow] {
        self.wheel_banks
            .as_ref()
            .map_or(&[], |bank| bank.rows(layer))
    }

    pub fn profile_button(&self, layer: AssignmentLayer) -> Option<&ButtonBankRow> {
        self.profile_button_rows
            .as_ref()
            .map(|rows| &rows[usize::from(layer.selector())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_banks_keep_layer_values_and_reject_incomplete_or_duplicate_rows() {
        let rows = [
            (52, 14, 3, [9, 0, 20, 0, 0]),
            (53, 14, 3, [10, 0, 20, 0, 0]),
            (9, 1, 1, [9, 0, 0, 0, 0]),
            (10, 1, 1, [10, 0, 0, 0, 0]),
        ]
        .map(|(selector, function_id, data_size, data)| ButtonBankRow {
            selector,
            function_id,
            data_size,
            data,
        });
        let mut banks = [rows.to_vec(), rows.to_vec()];
        banks[1][0].data[0] = 10;
        let wheel = NagaWheelBanks::from_banks(&banks).unwrap();
        assert_eq!(wheel.rows(AssignmentLayer::Normal)[0].data[0], 9);
        assert_eq!(wheel.rows(AssignmentLayer::Hypershift)[0].data[0], 10);
        banks[1].pop();
        assert!(NagaWheelBanks::from_banks(&banks).is_none());
        banks[1].push(rows[3].clone());
        banks[1].push(rows[3].clone());
        assert!(NagaWheelBanks::from_banks(&banks).is_none());
    }

    #[test]
    fn readback_requires_the_full_order_and_matching_bookends() {
        let samples = AssignmentLayer::READBACK_ORDER
            .into_iter()
            .flat_map(|requested_layer| {
                NagaButton::TOP.map(|button| ButtonAssignmentSample {
                    button,
                    requested_layer,
                    report: ButtonAssignmentReport {
                        reported_mode: 1,
                        function_id: 1,
                        data_size: 1,
                        data: [button.selector(), 0, 0, 0, 0],
                    },
                })
            })
            .collect();
        let data = NagaButtonObservation {
            sideplate_status: 4,
            samples,
            bank_verified: Vec::new(),
            wheel_banks: None,
            profile_button_rows: None,
        };
        assert!(data.is_valid());

        let mut partial = data.clone();
        partial.samples.pop();
        assert!(!partial.is_valid());

        let mut misrouted = data.clone();
        misrouted.samples.swap(0, 1);
        assert!(!misrouted.is_valid());

        let mut unstable = data.clone();
        unstable.samples.last_mut().unwrap().report.reported_mode = 0;
        assert!(!unstable.is_valid());

        let mut alternate = data;
        let second_request = &mut alternate.samples[NagaButton::TOP.len()];
        second_request.report.reported_mode = 0;
        assert!(alternate.is_valid());
        alternate.samples[NagaButton::TOP.len()].report.data_size = 6;
        assert!(!alternate.is_valid());
    }
}
