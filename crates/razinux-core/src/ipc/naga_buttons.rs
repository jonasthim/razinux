pub use razinux_protocol::naga_pro::{AssignmentLayer, ButtonAssignmentReport, TopButton};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ButtonAssignmentSample {
    pub button: TopButton,
    pub requested_layer: AssignmentLayer,
    pub report: ButtonAssignmentReport,
}

/// Slot 1 on wired firmware 2.1, mode 0/0 and sideplate status 4.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaButtonObservation {
    pub samples: Vec<ButtonAssignmentSample>,
}

impl NagaButtonObservation {
    pub fn is_valid(&self) -> bool {
        let count = TopButton::ALL.len();
        let expected = AssignmentLayer::READBACK_ORDER
            .into_iter()
            .flat_map(|layer| TopButton::ALL.map(|button| (layer, button)));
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readback_requires_the_full_order_and_matching_bookends() {
        let samples = AssignmentLayer::READBACK_ORDER
            .into_iter()
            .flat_map(|requested_layer| {
                TopButton::ALL.map(|button| ButtonAssignmentSample {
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
        let data = NagaButtonObservation { samples };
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
        let second_request = &mut alternate.samples[TopButton::ALL.len()];
        second_request.report.reported_mode = 0;
        assert!(alternate.is_valid());
        alternate.samples[TopButton::ALL.len()].report.data_size = 6;
        assert!(!alternate.is_valid());
    }
}
