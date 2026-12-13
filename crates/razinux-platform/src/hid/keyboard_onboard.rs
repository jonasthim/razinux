//! Keyboard protocol replay through the measured HID descriptor on dummy_hcd.

use super::{
    ControlDevice, DiagnosticError, DiagnosticSession, HidHandle, UsbParentObservation,
    validate_parent,
};
use crate::transport25::exchange_reply;
use razinux_protocol::{
    keyboard25::{
        layout::KeyboardModel,
        onboard_edit::{
            batch::{BatchReport, OnboardKeyBatch},
            snapshot::{
                SlotEditError, SlotEditResult, SlotRead, SlotReadError, SlotSnapshot,
                StagedSlotEdit,
            },
        },
    },
    naga_pro::{Query, Response},
};
use std::num::NonZeroU8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardEdition {
    pub keyboard_layout: u8,
    pub edition: u8,
    pub firmware_id: u8,
}

#[derive(Debug)]
pub struct KeyboardLayoutSlot {
    pub edition: KeyboardEdition,
    pub snapshot: SlotSnapshot,
}

#[derive(Debug)]
pub enum KeyboardLayoutSlotError {
    Edition(DiagnosticError),
    UnsupportedLayout(KeyboardEdition),
    Read(KeyboardSlotReadError),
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
        let after = self.read_keyboard_edition(expected_parent)?;
        if edition != after {
            self.usable = false;
            return Err(KeyboardLayoutSlotError::EditionChanged {
                before: edition,
                after,
            });
        }
        Ok(KeyboardLayoutSlot { edition, snapshot })
    }

    fn read_keyboard_edition(
        &mut self,
        expected_parent: &UsbParentObservation,
    ) -> Result<KeyboardEdition, KeyboardLayoutSlotError> {
        self.admit_wired_lab(expected_parent)
            .map_err(KeyboardLayoutSlotError::Edition)?;
        let Response::Edition {
            keyboard_layout,
            edition,
            firmware_id,
        } = self
            .query(Query::Edition {})
            .map_err(KeyboardLayoutSlotError::Edition)?
        else {
            unreachable!("edition has a fixed response decoder");
        };
        validate_parent(&self.control, expected_parent).map_err(|error| {
            self.usable = false;
            KeyboardLayoutSlotError::Edition(error)
        })?;
        Ok(KeyboardEdition {
            keyboard_layout,
            edition,
            firmware_id,
        })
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
    ) -> Result<SlotEditResult, KeyboardSlotApplyError> {
        self.admit_wired_lab(expected_parent)
            .map_err(KeyboardSlotApplyError::Admission)?;
        let result = edit.apply_with_transport(read, &mut self.encoder, |request| {
            keyboard_exchange(&self.control, &mut self.device, expected_parent, request)
        });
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
