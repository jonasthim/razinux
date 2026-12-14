//! Keyboard protocol replay through the measured HID descriptor on dummy_hcd.

use super::{
    ControlDevice, DiagnosticError, DiagnosticSession, HidHandle, UsbParentObservation,
    validate_parent,
};
use crate::transport25::exchange_reply;
use razinux_protocol::{
    frame25::{Protocol25Encoder, decode_reply},
    keyboard25::{
        huntsman_actuation::{
            edit::{ApplyError as AnalogApplyError, StagedEdit as StagedAnalogEdit},
            snapshot::{self as analog, SlotReadError as AnalogReadError},
        },
        huntsman_snap_tap as snap_tap,
        layout::KeyboardModel,
        onboard_edit::{
            batch::{BatchReport, OnboardKeyBatch},
            snapshot::{
                SlotEditError, SlotEditResult, SlotRead, SlotReadError, SlotSnapshot,
                StagedSlotEdit,
            },
        },
    },
    naga_pro::{Command, Response},
};
use std::num::NonZeroU8;

pub use razinux_protocol::keyboard25::layout::KeyboardEdition;
#[derive(Debug)]
pub struct KeyboardLayoutSlot {
    pub edition: KeyboardEdition,
    pub snapshot: SlotSnapshot,
}

#[derive(Debug)]
pub struct HuntsmanAnalogSlot {
    pub edition: KeyboardEdition,
    pub snapshot: analog::SlotSnapshot,
}

#[derive(Debug)]
pub struct HuntsmanSnapTapSlot {
    pub edition: KeyboardEdition,
    pub snapshot: snap_tap::Snapshot,
}

#[derive(Debug)]
pub enum KeyboardLayoutSlotError {
    Edition(DiagnosticError),
    UnsupportedLayout(KeyboardEdition),
    Read(KeyboardSlotReadError),
    AnalogRead(AnalogReadError<DiagnosticError>),
    SnapTapRead(snap_tap::ReadError<DiagnosticError>),
    EditionChanged {
        before: KeyboardEdition,
        after: KeyboardEdition,
    },
}

#[derive(Debug)]
pub enum KeyboardSlotReadError {
    Admission(DiagnosticError),
    Read(SlotReadError<DiagnosticError>),
}

#[derive(Debug)]
pub enum KeyboardSlotApplyError {
    Admission(DiagnosticError),
    Edit(SlotEditError<DiagnosticError>),
}

#[derive(Debug)]
pub enum KeyboardActuationApplyError {
    Admission(DiagnosticError),
    Edit(AnalogApplyError<DiagnosticError>),
    ReadbackEdition(KeyboardLayoutSlotError),
}

#[derive(Debug)]
pub enum KeyboardSnapTapApplyError {
    Admission(DiagnosticError),
    Edit(snap_tap::ApplyError<DiagnosticError>),
    ReadbackEdition(KeyboardLayoutSlotError),
}

impl DiagnosticSession {
    /// Resolve the reported layout on this pinned lab connection, read one
    /// complete slot, and confirm the edition again before returning it.
    pub fn read_keyboard_model_slot(
        &mut self,
        expected_parent: &UsbParentObservation,
        model: KeyboardModel,
        slot: NonZeroU8,
    ) -> Result<KeyboardLayoutSlot, KeyboardLayoutSlotError> {
        let edition = self.read_keyboard_edition(expected_parent)?;
        let plan = model
            .slot_read(edition.keyboard_layout, slot)
            .ok_or(KeyboardLayoutSlotError::UnsupportedLayout(edition))?;
        let snapshot = self
            .read_keyboard_slot(expected_parent, &plan)
            .map_err(KeyboardLayoutSlotError::Read)?;
        self.confirm_keyboard_edition(expected_parent, edition)?;
        Ok(KeyboardLayoutSlot { edition, snapshot })
    }

    /// Read raw actuation and Rapid Trigger values from a complete lab slot.
    pub fn read_huntsman_analog_slot(
        &mut self,
        expected_parent: &UsbParentObservation,
        slot: NonZeroU8,
    ) -> Result<HuntsmanAnalogSlot, KeyboardLayoutSlotError> {
        let edition = self.read_keyboard_edition(expected_parent)?;
        let layout = KeyboardModel::HuntsmanV3Pro
            .slot_read(edition.keyboard_layout, slot)
            .ok_or(KeyboardLayoutSlotError::UnsupportedLayout(edition))?;
        let plan = analog::SlotRead {
            slot,
            selectors: layout.button_ids,
        };
        let result = plan.read_with_transport(&mut self.encoder, |request| {
            keyboard_exchange(&self.control, &mut self.device, expected_parent, request)
        });
        self.usable = result.is_ok();
        let snapshot = result.map_err(KeyboardLayoutSlotError::AnalogRead)?;
        self.confirm_keyboard_edition(expected_parent, edition)?;
        Ok(HuntsmanAnalogSlot { edition, snapshot })
    }

    /// Apply a staged analog change while the reported layout stays pinned.
    pub fn apply_huntsman_analog_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edition: KeyboardEdition,
        edit: &StagedAnalogEdit,
    ) -> Result<HuntsmanAnalogSlot, KeyboardActuationApplyError> {
        self.admit_wired_lab(expected_parent)
            .map_err(KeyboardActuationApplyError::Admission)?;
        let result = edit.apply_with_guard(
            &mut self.encoder,
            |request| keyboard_exchange(&self.control, &mut self.device, expected_parent, request),
            |encoder, exchange| check_keyboard_edition(encoder, exchange, edition),
        );
        self.usable = result.is_ok();
        let snapshot = result.map_err(KeyboardActuationApplyError::Edit)?;
        self.confirm_keyboard_edition(expected_parent, edition)
            .map_err(KeyboardActuationApplyError::ReadbackEdition)?;
        Ok(HuntsmanAnalogSlot { edition, snapshot })
    }

    /// Read the ordered Snap Tap pair from a selected slot in the isolated lab.
    pub fn read_huntsman_snap_tap_slot(
        &mut self,
        expected_parent: &UsbParentObservation,
        slot: NonZeroU8,
    ) -> Result<HuntsmanSnapTapSlot, KeyboardLayoutSlotError> {
        let edition = self.read_keyboard_edition(expected_parent)?;
        KeyboardModel::HuntsmanV3Pro
            .key_catalogue(edition.keyboard_layout)
            .ok_or(KeyboardLayoutSlotError::UnsupportedLayout(edition))?;
        let result = snap_tap::read_with_transport(slot, &mut self.encoder, |request| {
            keyboard_exchange(&self.control, &mut self.device, expected_parent, request)
        });
        self.usable = result.is_ok();
        let snapshot = result.map_err(KeyboardLayoutSlotError::SnapTapRead)?;
        self.confirm_keyboard_edition(expected_parent, edition)?;
        Ok(HuntsmanSnapTapSlot { edition, snapshot })
    }

    pub fn apply_huntsman_snap_tap_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edition: KeyboardEdition,
        edit: &snap_tap::StagedEdit,
    ) -> Result<HuntsmanSnapTapSlot, KeyboardSnapTapApplyError> {
        self.admit_wired_lab(expected_parent)
            .map_err(KeyboardSnapTapApplyError::Admission)?;
        let result = edit.apply_with_guard(
            &mut self.encoder,
            |request| keyboard_exchange(&self.control, &mut self.device, expected_parent, request),
            |encoder, exchange| check_keyboard_edition(encoder, exchange, edition),
        );
        self.usable = result.is_ok();
        let snapshot = result.map_err(KeyboardSnapTapApplyError::Edit)?;
        self.confirm_keyboard_edition(expected_parent, edition)
            .map_err(KeyboardSnapTapApplyError::ReadbackEdition)?;
        Ok(HuntsmanSnapTapSlot { edition, snapshot })
    }

    fn confirm_keyboard_edition(
        &mut self,
        expected_parent: &UsbParentObservation,
        edition: KeyboardEdition,
    ) -> Result<(), KeyboardLayoutSlotError> {
        let after = self.read_keyboard_edition(expected_parent)?;
        if edition != after {
            self.usable = false;
            return Err(KeyboardLayoutSlotError::EditionChanged {
                before: edition,
                after,
            });
        }
        Ok(())
    }

    fn read_keyboard_edition(
        &mut self,
        expected_parent: &UsbParentObservation,
    ) -> Result<KeyboardEdition, KeyboardLayoutSlotError> {
        self.admit_wired_lab(expected_parent)
            .map_err(KeyboardLayoutSlotError::Edition)?;
        let result = keyboard_edition(&mut self.encoder, |request| {
            keyboard_exchange(&self.control, &mut self.device, expected_parent, request)
        });
        self.usable = result.is_ok();
        result.map_err(KeyboardLayoutSlotError::Edition)
    }

    /// Observe one complete slot through the pinned lab session. The caller
    /// chooses the model and layout list and may stage an edit from the result.
    pub fn read_keyboard_slot(
        &mut self,
        expected_parent: &UsbParentObservation,
        plan: &SlotRead<'_>,
    ) -> Result<SlotSnapshot, KeyboardSlotReadError> {
        self.admit_wired_lab(expected_parent)
            .map_err(KeyboardSlotReadError::Admission)?;
        let result = plan.read_with_transport(&mut self.encoder, |request| {
            keyboard_exchange(&self.control, &mut self.device, expected_parent, request)
        });
        self.usable = result.is_ok() || matches!(result, Err(SlotReadError::InvalidButtonList));
        result.map_err(KeyboardSlotReadError::Read)
    }

    /// Apply a staged key change only while its full slot baseline matches.
    pub fn apply_keyboard_slot_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        read: &SlotRead<'_>,
        edit: &StagedSlotEdit,
        expected_edition: Option<KeyboardEdition>,
    ) -> Result<SlotEditResult, KeyboardSlotApplyError> {
        self.admit_wired_lab(expected_parent)
            .map_err(KeyboardSlotApplyError::Admission)?;
        let result = edit.apply_with_guard(
            read,
            &mut self.encoder,
            |request| keyboard_exchange(&self.control, &mut self.device, expected_parent, request),
            |encoder, exchange| {
                if let Some(expected) = expected_edition {
                    check_keyboard_edition(encoder, exchange, expected)?;
                }
                Ok(())
            },
        );
        self.usable = result.is_ok()
            || matches!(
                result,
                Err(SlotEditError::WrongSlot
                    | SlotEditError::Before(SlotReadError::InvalidButtonList))
            );
        result.map_err(KeyboardSlotApplyError::Edit)
    }

    /// Run a staged keyboard batch on the isolated USB fixture. Its reply
    /// bytes are retained only after correlation and parent validation.
    pub fn apply_keyboard_onboard_batch(
        &mut self,
        expected_parent: &UsbParentObservation,
        batch: &OnboardKeyBatch<'_>,
    ) -> Result<BatchReport<DiagnosticError>, DiagnosticError> {
        self.admit_wired_lab(expected_parent)?;
        let report = batch.apply_with_transport(&mut self.encoder, |request| {
            keyboard_exchange(&self.control, &mut self.device, expected_parent, request)
        });
        self.usable = report.final_readback_complete;
        Ok(report)
    }
}

fn check_keyboard_edition(
    encoder: &mut Protocol25Encoder,
    exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], DiagnosticError>,
    expected: KeyboardEdition,
) -> Result<(), DiagnosticError> {
    let reported = keyboard_edition(encoder, exchange)?;
    if reported != expected {
        return Err(DiagnosticError::KeyboardEditionChanged { expected, reported });
    }
    Ok(())
}

fn keyboard_edition(
    encoder: &mut Protocol25Encoder,
    mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], DiagnosticError>,
) -> Result<KeyboardEdition, DiagnosticError> {
    let command = Command::Edition;
    let request = command.encode(encoder).map_err(DiagnosticError::Command)?;
    let raw = exchange(&request)?;
    let reply = decode_reply(&raw, &request).map_err(DiagnosticError::Frame)?;
    let Response::Edition {
        keyboard_layout,
        edition,
        firmware_id,
    } = command.decode(reply).map_err(DiagnosticError::Command)?
    else {
        unreachable!("edition has a fixed response decoder");
    };
    Ok(KeyboardEdition {
        keyboard_layout,
        edition,
        firmware_id,
    })
}

fn keyboard_exchange(
    control: &ControlDevice,
    device: &mut HidHandle,
    parent: &UsbParentObservation,
    request: &[u8; 90],
) -> Result<[u8; 91], DiagnosticError> {
    validate_parent(control, parent)?;
    let (response, _) = exchange_reply(device, request, &mut std::thread::sleep)
        .map_err(DiagnosticError::Exchange)?;
    validate_parent(control, parent)?;
    Ok(response)
}
