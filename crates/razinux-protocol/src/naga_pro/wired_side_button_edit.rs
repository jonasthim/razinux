//! Candidate assignment edit for the wired Naga Pro sideplate lab.
//! The transport must own one checked USB generation throughout the transaction.

use super::{
    AssignmentLayer, ButtonAssignmentReport, ButtonBankReadError, ButtonBankRow, Error, NagaButton,
    Query, Response,
    lighting::WIRED_SLOT_ONE_CONTEXT,
    read_slot_one_button_banks,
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
#[repr(u8)]
pub enum SideButtonClick {
    Left = 1,
    Right = 2,
    Middle = 3,
}

impl SideButtonClick {
    pub fn assignment(self) -> SideButtonAssignment {
        match self {
            Self::Left => SideButtonAssignment::LeftClick,
            Self::Right => SideButtonAssignment::RightClick,
            Self::Middle => SideButtonAssignment::MiddleClick,
        }
    }

    fn from_selector(selector: u8) -> Option<Self> {
        match selector {
            1 => Some(Self::Left),
            2 => Some(Self::Right),
            3 => Some(Self::Middle),
            _ => None,
        }
    }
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
    RepeatClick {
        click: SideButtonClick,
        per_second: NonZeroU8,
    },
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
        match self {
            Self::HoldSecondLayer => layer == AssignmentLayer::Normal,
            Self::RepeatClick { per_second, .. } => Self::REPEAT_RATES.contains(&per_second.get()),
            _ => true,
        }
    }

    pub const REPEAT_RATES: std::ops::RangeInclusive<u8> = 1..=20;
    pub const DEFAULT_REPEAT_RATE: NonZeroU8 = NonZeroU8::new(7).unwrap();

    pub fn click(self) -> Option<SideButtonClick> {
        match self {
            Self::LeftClick => Some(SideButtonClick::Left),
            Self::RightClick => Some(SideButtonClick::Right),
            Self::MiddleClick => Some(SideButtonClick::Middle),
            Self::RepeatClick { click, .. } => Some(click),
            _ => None,
        }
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
        if let (14, 3, [selector, high, low, 0, 0]) =
            (report.function_id, report.data_size, report.data)
        {
            let click = SideButtonClick::from_selector(selector)?;
            let interval = u16::from_be_bytes([high, low]);
            let mut rates = Self::REPEAT_RATES;
            let per_second = rates
                .find(|rate| 1000 / u16::from(*rate) == interval)
                .and_then(NonZeroU8::new)?;
            return Some(Self::RepeatClick { click, per_second });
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
            Self::RepeatClick { click, per_second } => {
                let [high, low] = (1000 / u16::from(per_second.get())).to_be_bytes();
                (14, 3, [click as u8, high, low, 0, 0])
            }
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

    pub fn supports_shared_bank_transition(&self) -> bool {
        use SideButtonAssignment::{HoldSecondLayer, Key, RepeatClick};

        let trial_key = Key(SideButtonKey::Five);
        if self.button == NagaButton::Side5 && self.layer == AssignmentLayer::Normal {
            return (self.baseline == trial_key && self.target == HoldSecondLayer)
                || (self.baseline == HoldSecondLayer && self.target == trial_key);
        }
        let editable = |assignment: SideButtonAssignment| {
            matches!(assignment, Key(_)) || assignment.click().is_some()
        };
        self.button == NagaButton::Side6
            && (matches!((self.baseline, self.target), (Key(_), Key(_)))
                || (editable(self.baseline)
                    && editable(self.target)
                    && (matches!(self.baseline, RepeatClick { .. })
                        || matches!(self.target, RepeatClick { .. }))))
    }

    /// The two directions exercised by the pinned six-button reference replay.
    pub fn trial_replacement(
        button: NagaButton,
        layer: AssignmentLayer,
        baseline: SideButtonAssignment,
    ) -> Option<SideButtonAssignment> {
        use SideButtonAssignment::Key;
        match (button, layer, baseline) {
            (NagaButton::Side6, AssignmentLayer::Normal, Key(SideButtonKey::Six)) => {
                Some(Key(SideButtonKey::Seven))
            }
            (NagaButton::Side6, AssignmentLayer::Normal, Key(SideButtonKey::Seven)) => {
                Some(Key(SideButtonKey::Six))
            }
            _ => None,
        }
    }

    pub fn is_wired_trial(&self) -> bool {
        Self::trial_replacement(self.button, self.layer, self.baseline) == Some(self.target)
    }

    fn needs_backup_left_click(&self) -> bool {
        self.baseline.click() == Some(SideButtonClick::Left)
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
        self.apply(encoder, &mut exchange, false)
    }

    #[cfg(feature = "naga-side-button-wired-trial")]
    pub fn apply_wired_trial<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<(), ApplyError<E>> {
        if !self.is_wired_trial() {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        self.apply(encoder, &mut exchange, true)
    }

    fn apply<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
        wired_trial: bool,
    ) -> Result<(), ApplyError<E>> {
        let firmware =
            query(Query::FirmwareVersion {}, encoder, exchange).map_err(ApplyError::BeforeWrite)?;
        if firmware != (Response::Firmware { major: 2, minor: 1 }) {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        self.require_slot_context(encoder, exchange)
            .map_err(ApplyError::BeforeWrite)?;
        let mut expected_readback =
            read_layers(self.button, encoder, exchange).map_err(ApplyError::BeforeWrite)?;
        if expected_readback[0].reported_mode != AssignmentLayer::Normal.selector()
            || expected_readback[1].reported_mode != AssignmentLayer::Hypershift.selector()
        {
            return self.apply_with_bank_readback(
                &expected_readback,
                encoder,
                exchange,
                wired_trial,
            );
        }
        if wired_trial {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        let layer_index = usize::from(self.layer.selector());
        if expected_readback[layer_index] != self.baseline.report(self.layer) {
            return Err(ApplyError::BaselineChanged);
        }
        let backup_left_click = if self.needs_backup_left_click() {
            Some(
                self.other_left_click(encoder, exchange)
                    .map_err(ApplyError::BeforeWrite)?,
            )
        } else {
            None
        };
        self.require_slot_context(encoder, exchange)
            .map_err(ApplyError::BeforeWrite)?;

        let target = self.target.report(self.layer);
        self.write_assignment(&target, encoder, exchange)?;

        let readback =
            read_layers(self.button, encoder, exchange).map_err(ApplyError::Unconfirmed)?;
        if let Some(button) = backup_left_click
            && !self
                .read_left_click(button, encoder, exchange)
                .map_err(ApplyError::Unconfirmed)?
        {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        self.require_slot_context(encoder, exchange)
            .map_err(ApplyError::Unconfirmed)?;
        expected_readback[layer_index] = target;
        if readback != expected_readback {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(())
    }

    fn apply_with_bank_readback<E>(
        &self,
        individual_before: &[ButtonAssignmentReport; 2],
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
        wired_trial: bool,
    ) -> Result<(), ApplyError<E>> {
        let selector = self.button.selector();
        if !self.supports_shared_bank_transition()
            || individual_before[0].reported_mode > 1
            || individual_before[0].reported_mode != individual_before[1].reported_mode
        {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        self.require_bank_firmware(encoder, exchange)
            .map_err(ApplyError::BeforeWrite)?;
        let mut expected = read_checked_banks(selector, individual_before, encoder, exchange)
            .map_err(ApplyError::BeforeWrite)?;
        if wired_trial {
            let layer = AssignmentLayer::Hypershift;
            let original = SideButtonAssignment::Key(SideButtonKey::Six).report(layer);
            if !expected[usize::from(layer.selector())]
                .iter()
                .any(|row| row.matches_assignment(selector, &original))
            {
                return Err(ApplyError::BaselineChanged);
            }
        }
        let target = self.target.report(self.layer);
        let previous_trigger = self.target == SideButtonAssignment::HoldSecondLayer
            && expected
                .iter()
                .flatten()
                .any(|row| row.function_id == target.function_id);
        let bank = &mut expected[usize::from(self.layer.selector())];
        if self.needs_backup_left_click()
            && !self
                .active_buttons()
                .filter(|button| *button != self.button)
                .any(|button| {
                    let selector = button.selector();
                    bank.iter().any(|row| {
                        row.matches_assignment(
                            selector,
                            &SideButtonAssignment::LeftClick.report(self.layer),
                        )
                    })
                })
        {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        let selected =
            bank.iter_mut()
                .find(|row| row.selector == selector)
                .ok_or(ApplyError::BeforeWrite(
                    ExchangeError::UnexpectedDeviceState,
                ))?;
        if !selected.matches_assignment(selector, &self.baseline.report(self.layer)) {
            return Err(ApplyError::BaselineChanged);
        }
        if previous_trigger {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        selected.function_id = target.function_id;
        selected.data_size = target.data_size;
        selected.data = target.data;
        self.require_slot_context(encoder, exchange)
            .map_err(ApplyError::BeforeWrite)?;

        self.write_assignment(&target, encoder, exchange)?;

        let individual_after =
            read_layers(self.button, encoder, exchange).map_err(ApplyError::Unconfirmed)?;
        let readback = read_checked_banks(selector, &individual_after, encoder, exchange)
            .map_err(ApplyError::Unconfirmed)?;
        self.require_slot_context(encoder, exchange)
            .map_err(ApplyError::Unconfirmed)?;
        self.require_bank_firmware(encoder, exchange)
            .map_err(ApplyError::Unconfirmed)?;
        if readback != expected {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(())
    }

    fn require_bank_firmware<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<(), ExchangeError<E>> {
        let expected = Response::ExtendedFirmware {
            major: 2,
            minor: 1,
            internal: 0,
            reserved: 0,
        };
        if query(Query::ExtendedFirmwareVersion {}, encoder, exchange)? == expected {
            Ok(())
        } else {
            Err(ExchangeError::UnexpectedDeviceState)
        }
    }

    fn write_assignment<E>(
        &self,
        target: &ButtonAssignmentReport,
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<(), ApplyError<E>> {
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

        Ok(())
    }

    fn active_buttons(&self) -> impl Iterator<Item = NagaButton> {
        let side_buttons = if self.sideplate_status == 4 {
            NagaButton::SIX_KEY_SIDE.as_slice()
        } else {
            NagaButton::TWELVE_KEY_SIDE.as_slice()
        };
        NagaButton::TOP
            .into_iter()
            .chain(side_buttons.iter().copied())
    }

    fn other_left_click<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<NagaButton, ExchangeError<E>> {
        for button in self.active_buttons() {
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
            Response::SlotOneButtonAssignment { report, .. } => Ok(report),
            _ => Err(ExchangeError::UnexpectedDeviceState),
        }
    };
    Ok([
        read(AssignmentLayer::Normal)?,
        read(AssignmentLayer::Hypershift)?,
    ])
}

fn read_checked_banks<E>(
    selector: u8,
    individual: &[ButtonAssignmentReport; 2],
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<[Vec<ButtonBankRow>; 2], ExchangeError<E>> {
    let banks = read_slot_one_button_banks(|request| query(request, encoder, exchange)).map_err(
        |error| match error {
            ButtonBankReadError::Query(error) => error,
            _ => ExchangeError::UnexpectedDeviceState,
        },
    )?;
    for (bank, report) in banks.iter().zip(individual) {
        if !bank
            .iter()
            .any(|row| row.matches_assignment(selector, report))
        {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
    }
    Ok(banks)
}
