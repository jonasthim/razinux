//! Candidate side-button remapping through the isolated dummy USB controller.
use super::{
    DiagnosticError, DiagnosticSession, UsbParentObservation, pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    wired_edit::{ApplyError, ExchangeError},
    wired_side_button_edit::WiredSideButtonEdit,
};

impl DiagnosticSession {
    pub fn is_side_button_lab(&self, parent: &UsbParentObservation) -> bool {
        self.admit_wired_lab(parent).is_ok()
    }

    /// Apply one staged side-button edit to the original dummy USB generation.
    pub fn apply_wired_side_button_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edit: &WiredSideButtonEdit,
    ) -> Result<(), ApplyError<DiagnosticError>> {
        self.admit_wired_lab(expected_parent)
            .map_err(|error| ApplyError::BeforeWrite(ExchangeError::Transport(error)))?;
        let result = edit.apply_with_transport(&mut self.encoder, |request| {
            validate_parent(&self.control, expected_parent)?;
            let response = pinned_exchange(&self.control, &mut self.device, request)?;
            validate_parent(&self.control, expected_parent)?;
            Ok(response.to_vec())
        });
        self.usable = result.is_ok();
        result
    }
}
