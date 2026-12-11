//! Candidate normal-layer edit for the wired six-button Naga Pro lab.
//! The transport must own one checked USB generation throughout the transaction.

use super::{
    AssignmentLayer, ButtonAssignmentReport, Error, NagaButton, Query, Response,
    lighting::WIRED_SLOT_ONE_CONTEXT,
    wired_edit::{ApplyError, ExchangeError, query},
};
use crate::{
    frame25::{Protocol25Encoder, decode_reply},
    protocol25::CommandStatus,
};

const BUTTON: NagaButton = NagaButton::Side6;
const KEY_6: u8 = 0x23;
const KEY_7: u8 = 0x24;

#[derive(Debug, PartialEq, Eq)]
pub struct WiredSideButtonEdit {
    baseline_key: u8,
    target_key: u8,
}

impl WiredSideButtonEdit {
    /// Stage the edit exercised by the pinned Synapse replay.
    pub fn key_six_to_seven() -> Self {
        Self {
            baseline_key: KEY_6,
            target_key: KEY_7,
        }
    }

    pub fn restoration(&self) -> Self {
        Self {
            baseline_key: self.target_key,
            target_key: self.baseline_key,
        }
    }

    /// Match the assignment readback needed before offering this candidate.
    pub fn matches_readback(
        &self,
        normal: &ButtonAssignmentReport,
        alternate: &ButtonAssignmentReport,
    ) -> bool {
        *normal == normal_key(self.baseline_key)
            && alternate.reported_mode == AssignmentLayer::Hypershift.selector()
    }

    /// Check both layers, send one SET and require a correlated readback.
    /// A failed transaction after SET leaves the result unconfirmed.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<(), ApplyError<E>> {
        let firmware = query(Query::FirmwareVersion {}, encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?;
        if firmware != (Response::Firmware { major: 2, minor: 1 }) {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        require_slot_context(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        let (normal, alternate) =
            read_layers(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        if normal != normal_key(self.baseline_key) {
            return Err(ApplyError::BaselineChanged);
        }
        require_slot_context(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;

        let payload = [
            1,
            BUTTON.selector(),
            AssignmentLayer::Normal.selector(),
            2,
            2,
            0,
            self.target_key,
            0,
            0,
            0,
        ];
        let request = encoder
            .encode([10, 2, 0x0c], &payload, None)
            .map_err(|error| {
                ApplyError::BeforeWrite(ExchangeError::Command(Error::Frame(error)))
            })?;
        let response = exchange(&request)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Transport(error)))?;
        let acknowledgement = decode_reply(&response, &request)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Reply(error)))?;
        if acknowledgement.status != CommandStatus::Success {
            return Err(ApplyError::Unconfirmed(ExchangeError::Rejected(
                acknowledgement.status,
            )));
        }

        let readback = read_layers(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        require_slot_context(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        if readback != (normal_key(self.target_key), alternate) {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(())
    }
}

fn normal_key(usage: u8) -> ButtonAssignmentReport {
    ButtonAssignmentReport {
        reported_mode: AssignmentLayer::Normal.selector(),
        function_id: 2,
        data_size: 2,
        data: [0, usage, 0, 0, 0],
    }
}

fn read_layers<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<(ButtonAssignmentReport, ButtonAssignmentReport), ExchangeError<E>> {
    let mut read = |layer: AssignmentLayer| {
        let request = Query::SlotOneButtonAssignment {
            button: BUTTON,
            layer,
        };
        match query(request, encoder, exchange)? {
            Response::SlotOneButtonAssignment { report, .. }
                if report.reported_mode == layer.selector() =>
            {
                Ok(report)
            }
            _ => Err(ExchangeError::UnexpectedDeviceState),
        }
    };
    Ok((
        read(AssignmentLayer::Normal)?,
        read(AssignmentLayer::Hypershift)?,
    ))
}

fn require_slot_context<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<(), ExchangeError<E>> {
    for (operation, expected) in WIRED_SLOT_ONE_CONTEXT {
        if query(operation, encoder, exchange)? != expected {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
    }
    Ok(())
}
