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
use std::num::NonZeroU8;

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SideButtonAssignment {
    Key(SideButtonKey),
    Chord {
        key: SideButtonKey,
        modifiers: NonZeroU8,
    },
    HoldSecondLayer,
    LeftClick,
    RightClick,
    MiddleClick,
    Disabled,
}

impl From<SideButtonKey> for SideButtonAssignment {
    fn from(key: SideButtonKey) -> Self {
        Self::Key(key)
    }
}

impl SideButtonAssignment {
    pub const ACTIONS: [Self; 5] = [
        Self::HoldSecondLayer,
        Self::LeftClick,
        Self::RightClick,
        Self::MiddleClick,
        Self::Disabled,
    ];

    pub fn supports_layer(self, layer: AssignmentLayer) -> bool {
        self != Self::HoldSecondLayer || layer == AssignmentLayer::Normal
    }

    pub fn keyboard(key: SideButtonKey, modifier_mask: u8) -> Self {
        match NonZeroU8::new(modifier_mask) {
            Some(modifiers) => Self::Chord { key, modifiers },
            None => Self::Key(key),
        }
    }

    pub fn from_report(report: &ButtonAssignmentReport, layer: AssignmentLayer) -> Option<Self> {
        if report.reported_mode != layer.selector() {
            return None;
        }
        if let (2, 2, [modifiers, usage, 0, 0, 0]) =
            (report.function_id, report.data_size, report.data)
        {
            return SideButtonKey::ALL
                .into_iter()
                .find(|key| *key as u8 == usage)
                .map(|key| Self::keyboard(key, modifiers));
        }
        Self::ACTIONS.into_iter().find(|assignment| {
            assignment.supports_layer(layer) && *report == assignment.report(layer)
        })
    }

    fn report(self, layer: AssignmentLayer) -> ButtonAssignmentReport {
        let (function_id, data_size, data) = match self {
            Self::Key(key) => (2, 2, [0, key as u8, 0, 0, 0]),
            Self::Chord { key, modifiers } => (2, 2, [modifiers.get(), key as u8, 0, 0, 0]),
            Self::HoldSecondLayer => (12, 1, [1, 0, 0, 0, 0]),
            Self::LeftClick => (1, 1, [1, 0, 0, 0, 0]),
            Self::RightClick => (1, 1, [2, 0, 0, 0, 0]),
            Self::MiddleClick => (1, 1, [3, 0, 0, 0, 0]),
            Self::Disabled => (0, 0, [0; 5]),
        };
        ButtonAssignmentReport {
            reported_mode: layer.selector(),
            function_id,
            data_size,
            data,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct WiredSideButtonEdit {
    button: NagaButton,
    sideplate_status: u8,
    layer: AssignmentLayer,
    baseline: SideButtonAssignment,
    target: SideButtonAssignment,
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
        baseline: impl Into<SideButtonAssignment>,
        target: impl Into<SideButtonAssignment>,
    ) -> Option<Self> {
        let sideplate_status = Self::sideplate_for(button)?;
        let baseline = baseline.into();
        let target = target.into();
        (baseline != target && baseline.supports_layer(layer) && target.supports_layer(layer))
            .then_some(Self {
                button,
                sideplate_status,
                layer,
                baseline,
                target,
            })
    }

    /// The original wired six-button replay's edit.
    pub fn key_six_to_seven() -> Self {
        Self {
            button: NagaButton::Side6,
            sideplate_status: 4,
            layer: AssignmentLayer::Normal,
            baseline: SideButtonAssignment::Key(SideButtonKey::Six),
            target: SideButtonAssignment::Key(SideButtonKey::Seven),
        }
    }

    pub fn restoration(&self) -> Self {
        Self {
            baseline: self.target,
            target: self.baseline,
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
        if expected_readback[layer_index] != self.baseline.report(self.layer) {
            return Err(ApplyError::BaselineChanged);
        }
        let backup_left_click = if self.baseline == SideButtonAssignment::LeftClick {
            Some(
                self.other_left_click(encoder, &mut exchange)
                    .map_err(ApplyError::BeforeWrite)?,
            )
        } else {
            None
        };
        self.require_slot_context(encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?;

        let target = self.target.report(self.layer);
        let mut payload = [0; 10];
        payload[..5].copy_from_slice(&[
            1,
            self.button.selector(),
            target.reported_mode,
            target.function_id,
            target.data_size,
        ]);
        payload[5..].copy_from_slice(&target.data);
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
        if let Some(button) = backup_left_click
            && !self
                .read_left_click(button, encoder, &mut exchange)
                .map_err(ApplyError::Unconfirmed)?
        {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        self.require_slot_context(encoder, &mut exchange)
            .map_err(ApplyError::Unconfirmed)?;
        expected_readback[layer_index] = target;
        if readback != expected_readback {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(())
    }

    fn other_left_click<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<NagaButton, ExchangeError<E>> {
        let side_buttons = if self.sideplate_status == 4 {
            NagaButton::SIX_KEY_SIDE.as_slice()
        } else {
            NagaButton::TWELVE_KEY_SIDE.as_slice()
        };
        for button in NagaButton::TOP
            .into_iter()
            .chain(side_buttons.iter().copied())
        {
            if button != self.button && self.read_left_click(button, encoder, exchange)? {
                return Ok(button);
            }
        }
        Err(ExchangeError::UnexpectedDeviceState)
    }

    fn read_left_click<E>(
        &self,
        button: NagaButton,
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<bool, ExchangeError<E>> {
        let request = Query::SlotOneButtonAssignment {
            button,
            layer: self.layer,
        };
        match query(request, encoder, exchange)? {
            Response::SlotOneButtonAssignment { report, .. } => {
                Ok(report == SideButtonAssignment::LeftClick.report(self.layer))
            }
            _ => Err(ExchangeError::UnexpectedDeviceState),
        }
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
