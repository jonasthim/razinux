//! Slot 1 Viper Mini click edit from the isolated Synapse replay.
use super::{Observation, ReadError, assignment, observe, request};
use crate::{
    frame25::Protocol25Encoder,
    naga_pro::{AssignmentLayer, ButtonAssignmentReport},
};

use serde::{Deserialize, Serialize};

const SLOT: u8 = 1;
const BACK_BUTTON: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViperButtonEdit {
    Apply,
    Restore,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError<E> {
    BeforeWrite(ReadError<E>),
    BaselineChanged,
    Unconfirmed(ReadError<E>),
}

impl ViperButtonEdit {
    pub const BUTTON: u8 = BACK_BUTTON;

    /// Which edit the complete, current readback supports in slot 1.
    pub fn from_observation(observation: &Observation) -> Option<Self> {
        if observation.active_profile.get() != SLOT
            || !observation.is_valid()
            || !layers_match_requests(observation)
        {
            return None;
        }
        let base = observation
            .rows(AssignmentLayer::Normal)
            .iter()
            .find(|sample| sample.selector == Self::BUTTON)?;
        let alternate = observation
            .rows(AssignmentLayer::Hypershift)
            .iter()
            .find(|sample| sample.selector == Self::BUTTON)?;
        if base.report != click(AssignmentLayer::Normal, 4) {
            return None;
        }
        [Self::Apply, Self::Restore]
            .into_iter()
            .find(|edit| alternate.report == click(AssignmentLayer::Hypershift, edit.selectors().0))
    }

    /// Keep the rest of the guarded observation after the independent verification.
    pub fn record_verified(
        self,
        observation: &mut Observation,
        report: &ButtonAssignmentReport,
    ) -> bool {
        self.verifies(report) && self.replace_assignment(observation, report)
    }

    fn replace_assignment(
        self,
        observation: &mut Observation,
        report: &ButtonAssignmentReport,
    ) -> bool {
        if Self::from_observation(observation) != Some(self) {
            return false;
        }
        let Some(sample) = observation.samples.iter_mut().find(|sample| {
            sample.requested_layer == AssignmentLayer::Hypershift && sample.selector == Self::BUTTON
        }) else {
            return false;
        };
        sample.report = report.clone();
        true
    }

    fn selectors(self) -> (u8, u8) {
        match self {
            Self::Apply => (5, 3),
            Self::Restore => (3, 5),
        }
    }

    pub fn verifies(self, report: &ButtonAssignmentReport) -> bool {
        *report == click(AssignmentLayer::Hypershift, self.selectors().1)
    }

    /// Stage the observed Forward-to-wheel edit, or restore Forward from the
    /// exact edited baseline. The platform admits only simulated USB.
    pub fn apply_with_transport<E>(
        self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<ButtonAssignmentReport, ApplyError<E>> {
        let mut expected =
            observe_for_edit(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        let target = self.selectors().1;
        let changed = click(AssignmentLayer::Hypershift, target);
        if !self.replace_assignment(&mut expected, &changed) {
            return Err(ApplyError::BaselineChanged);
        }

        let frame = encoder
            .encode(
                [10, 2, 0x0c],
                &[
                    SLOT,
                    BACK_BUTTON,
                    changed.reported_mode,
                    changed.function_id,
                    changed.data_size,
                    target,
                ],
                None,
            )
            .map_err(|error| ApplyError::BeforeWrite(ReadError::Encode(error)))?;
        let acknowledged = request(&mut exchange, &frame, |reply| {
            assignment(reply, SLOT, BACK_BUTTON)
        })
        .map_err(ApplyError::Unconfirmed)?;
        if acknowledged != changed {
            return Err(ApplyError::Unconfirmed(
                ReadError::UnexpectedAssignmentReply,
            ));
        }

        let after = observe_for_edit(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        if after != expected {
            return Err(ApplyError::Unconfirmed(
                ReadError::UnexpectedAssignmentReply,
            ));
        }
        Ok(changed)
    }
}

fn click(layer: AssignmentLayer, selector: u8) -> ButtonAssignmentReport {
    ButtonAssignmentReport {
        reported_mode: layer.selector(),
        function_id: 1,
        data_size: 1,
        data: [selector, 0, 0, 0, 0],
    }
}

fn layers_match_requests(observation: &Observation) -> bool {
    observation
        .samples
        .iter()
        .all(|sample| sample.report.reported_mode == sample.requested_layer.selector())
}

fn observe_for_edit<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Observation, ReadError<E>> {
    let observation = observe(encoder, exchange)?;
    if observation.active_profile.get() != SLOT {
        return Err(ReadError::ContextChanged);
    }
    if !layers_match_requests(&observation) {
        return Err(ReadError::AssignmentLayerMismatch);
    }
    Ok(observation)
}
