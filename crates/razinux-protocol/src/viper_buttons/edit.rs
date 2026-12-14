//! Slot 1 Viper Mini click edit from the isolated Synapse replay.
use super::{Observation, ReadError, assignment, context, read_assignment, request};
use crate::{
    frame25::Protocol25Encoder,
    naga_pro::{AssignmentLayer, ButtonAssignmentReport, Command, Response},
};

use serde::{Deserialize, Serialize};

const SLOT: u8 = 1;
const BACK_BUTTON: u8 = 4;
const MODE: Response = Response::DeviceMode {
    mode: 0,
    parameter: 0,
};
const PROFILE: Response = Response::ActiveProfile { profile_id: SLOT };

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
        if observation.active_profile.get() != SLOT || !observation.is_valid() {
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
        if !self.verifies(report) || Self::from_observation(observation) != Some(self) {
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
        let firmware = context(encoder, &mut exchange, Command::FirmwareVersion)
            .map_err(ApplyError::BeforeWrite)?;
        if firmware != (Response::Firmware { major: 1, minor: 3 }) {
            return Err(ApplyError::BeforeWrite(ReadError::UnsupportedContext));
        }
        let (baseline, target) = self.selectors();
        let normal = click(AssignmentLayer::Normal, 4);
        let before = read_both_layers(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        if before != [normal.clone(), click(AssignmentLayer::Hypershift, baseline)] {
            return Err(ApplyError::BaselineChanged);
        }

        let expected = click(AssignmentLayer::Hypershift, target);
        let frame = encoder
            .encode(
                [10, 2, 0x0c],
                &[
                    SLOT,
                    BACK_BUTTON,
                    expected.reported_mode,
                    expected.function_id,
                    expected.data_size,
                    target,
                ],
                None,
            )
            .map_err(|error| ApplyError::BeforeWrite(ReadError::Encode(error)))?;
        let acknowledged = request(&mut exchange, &frame, |reply| {
            assignment(reply, SLOT, BACK_BUTTON)
        })
        .map_err(ApplyError::Unconfirmed)?;
        if acknowledged != expected {
            return Err(ApplyError::Unconfirmed(
                ReadError::UnexpectedAssignmentReply,
            ));
        }

        let [base, alternate] =
            read_both_layers(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        if base != normal || alternate != expected {
            return Err(ApplyError::Unconfirmed(
                ReadError::UnexpectedAssignmentReply,
            ));
        }
        Ok(alternate)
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

fn require_slot_one<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<(), ReadError<E>> {
    if context(encoder, exchange, Command::DeviceMode)? != MODE
        || context(encoder, exchange, Command::ActiveProfile)? != PROFILE
    {
        return Err(ReadError::ContextChanged);
    }
    Ok(())
}

fn read_both_layers<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<[ButtonAssignmentReport; 2], ReadError<E>> {
    require_slot_one(encoder, exchange)?;
    let normal = read_assignment(
        encoder,
        exchange,
        SLOT,
        BACK_BUTTON,
        AssignmentLayer::Normal,
    )?;
    let alternate = read_assignment(
        encoder,
        exchange,
        SLOT,
        BACK_BUTTON,
        AssignmentLayer::Hypershift,
    )?;
    let normal_again = read_assignment(
        encoder,
        exchange,
        SLOT,
        BACK_BUTTON,
        AssignmentLayer::Normal,
    )?;
    require_slot_one(encoder, exchange)?;
    if normal != normal_again {
        return Err(ReadError::BaseLayerChanged);
    }
    if normal.reported_mode != AssignmentLayer::Normal.selector()
        || alternate.reported_mode != AssignmentLayer::Hypershift.selector()
    {
        return Err(ReadError::AssignmentLayerMismatch);
    }
    Ok([normal, alternate])
}
