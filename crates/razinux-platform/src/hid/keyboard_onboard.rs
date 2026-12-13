//! Keyboard protocol replay through the measured HID descriptor on dummy_hcd.

use super::{
    ControlDevice, DiagnosticError, DiagnosticSession, HidHandle, UsbParentObservation,
    validate_parent,
};
use crate::transport25::exchange_reply;
use razinux_protocol::keyboard25::onboard_edit::{
    batch::{BatchReport, OnboardKeyBatch},
    snapshot::{
        SlotEditError, SlotEditResult, SlotRead, SlotReadError, SlotSnapshot, StagedSlotEdit,
    },
};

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
