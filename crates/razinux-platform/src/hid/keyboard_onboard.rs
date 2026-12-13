//! Keyboard protocol replay through the measured HID descriptor on dummy_hcd.

use super::{DiagnosticError, DiagnosticSession, UsbParentObservation, validate_parent};
use crate::transport25::exchange_reply;
use razinux_protocol::keyboard25::onboard_edit::batch::{BatchReport, OnboardKeyBatch};

impl DiagnosticSession {
    /// Run a staged keyboard batch on the isolated USB fixture. Its reply
    /// bytes are retained only after correlation and parent validation.
    pub fn apply_keyboard_onboard_batch(
        &mut self,
        expected_parent: &UsbParentObservation,
        batch: &OnboardKeyBatch<'_>,
    ) -> Result<BatchReport<DiagnosticError>, DiagnosticError> {
        self.admit_wired_lab(expected_parent)?;
        let report = batch.apply_with_transport(&mut self.encoder, |request| {
            validate_parent(&self.control, expected_parent)?;
            let (response, _) = exchange_reply(&mut self.device, request, &mut std::thread::sleep)
                .map_err(DiagnosticError::Exchange)?;
            validate_parent(&self.control, expected_parent)?;
            Ok(response)
        });
        self.usable = report.final_readback_complete;
        Ok(report)
    }
}
