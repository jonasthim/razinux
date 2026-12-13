//! Candidate assignment edit for the wired Naga Pro sideplate lab.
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
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum SideButtonKey {
    One = 0x1e,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Zero,
    Hyphen = 0x2d,
    Equals,
    A = 0x04,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
}

impl SideButtonKey {
    pub const ALL: [Self; 38] = [
        Self::One,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Five,
        Self::Six,
        Self::Seven,
        Self::Eight,
        Self::Nine,
        Self::Zero,
        Self::Hyphen,
        Self::Equals,
        Self::A,
        Self::B,
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::H,
        Self::I,
        Self::J,
        Self::K,
        Self::L,
        Self::M,
        Self::N,
        Self::O,
        Self::P,
        Self::Q,
        Self::R,
        Self::S,
        Self::T,
        Self::U,
        Self::V,
        Self::W,
        Self::X,
        Self::Y,
        Self::Z,
    ];

    pub fn from_report(report: &ButtonAssignmentReport, layer: AssignmentLayer) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|key| *report == key_report(*key, layer))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct WiredSideButtonEdit {
    button: NagaButton,
    sideplate_status: u8,
    layer: AssignmentLayer,
    baseline_key: SideButtonKey,
    target_key: SideButtonKey,
}

impl WiredSideButtonEdit {
    pub fn sideplate_for(button: NagaButton) -> Option<u8> {
        if NagaButton::SIX_KEY_SIDE.contains(&button) {
            Some(4)
        } else if NagaButton::TWELVE_KEY_SIDE.contains(&button) {
            Some(3)
        } else {
            None
        }
    }

    pub fn new(
        button: NagaButton,
        layer: AssignmentLayer,
        baseline_key: SideButtonKey,
        target_key: SideButtonKey,
    ) -> Option<Self> {
        let sideplate_status = Self::sideplate_for(button)?;
        (baseline_key != target_key).then_some(Self {
            button,
            sideplate_status,
            layer,
            baseline_key,
            target_key,
        })
    }

    /// The original wired six-button replay's edit.
    pub fn key_six_to_seven() -> Self {
        Self {
            button: NagaButton::Side6,
            sideplate_status: 4,
            layer: AssignmentLayer::Normal,
            baseline_key: SideButtonKey::Six,
            target_key: SideButtonKey::Seven,
        }
    }

    pub fn restoration(&self) -> Self {
        Self {
            baseline_key: self.target_key,
            target_key: self.baseline_key,
            ..*self
        }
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
        self.require_slot_context(encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?;
        let mut expected_readback =
            read_layers(self.button, encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        let layer_index = usize::from(self.layer.selector());
        if expected_readback[layer_index] != key_report(self.baseline_key, self.layer) {
            return Err(ApplyError::BaselineChanged);
        }
        self.require_slot_context(encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?;

        let payload = [
            1,
            self.button.selector(),
            self.layer.selector(),
            2,
            2,
            0,
            self.target_key as u8,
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

        let readback =
            read_layers(self.button, encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
        self.require_slot_context(encoder, &mut exchange)
            .map_err(ApplyError::Unconfirmed)?;
        expected_readback[layer_index] = key_report(self.target_key, self.layer);
        if readback != expected_readback {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(())
    }

    fn require_slot_context<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<(), ExchangeError<E>> {
        for (request, expected) in WIRED_SLOT_ONE_CONTEXT {
            let expected = match request {
                Query::Sideplate {} => Response::Sideplate {
                    status: self.sideplate_status,
                },
                _ => expected,
            };
            if query(request, encoder, exchange)? != expected {
                return Err(ExchangeError::UnexpectedDeviceState);
            }
        }
        Ok(())
    }
}

fn key_report(key: SideButtonKey, layer: AssignmentLayer) -> ButtonAssignmentReport {
    ButtonAssignmentReport {
        reported_mode: layer.selector(),
        function_id: 2,
        data_size: 2,
        data: [0, key as u8, 0, 0, 0],
    }
}

fn read_layers<E>(
    button: NagaButton,
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<[ButtonAssignmentReport; 2], ExchangeError<E>> {
    let mut read = |layer: AssignmentLayer| {
        let request = Query::SlotOneButtonAssignment { button, layer };
        match query(request, encoder, exchange)? {
            Response::SlotOneButtonAssignment { report, .. }
                if report.reported_mode == layer.selector() =>
            {
                Ok(report)
            }
            _ => Err(ExchangeError::UnexpectedDeviceState),
        }
    };
    Ok([
        read(AssignmentLayer::Normal)?,
        read(AssignmentLayer::Hypershift)?,
    ])
}
