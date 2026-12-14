use crate::inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID};
pub use razinux_protocol::naga_pro::{
    AssignmentLayer, ButtonAssignmentReport, NagaButton, NagaKeyModifier,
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
    pub fn verified_shared_side_six_reports(&self) -> Option<[&ButtonAssignmentReport; 2]> {
        if self.sideplate_status != 4 || !self.bank_verified.contains(&NagaButton::Side6) {
            return None;
        }
        let report = |layer| {
            self.rows(layer)
                .iter()
                .find(|sample| {
                    sample.button == NagaButton::Side6 && sample.requested_layer == layer
                })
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
}

#[cfg(test)]
mod tests {
    use super::*;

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
