//! Candidate profile selection through the isolated dummy USB controller.
use super::{
    DiagnosticError, DiagnosticSession, UsbParentObservation, pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    wired_edit::{ApplyError, ExchangeError},
    wired_onboard_profile::WiredOnboardProfileSelection,
};

impl DiagnosticSession {
    pub fn is_onboard_profile_lab(&self, parent: &UsbParentObservation) -> bool {
        self.admit_wired_lab(parent).is_ok()
    }

    /// Switch the active profile in the lab and independently check the result.
    pub fn select_wired_onboard_profile_in_lab(
        &mut self,
        expected_parent: &UsbParentObservation,
        selection: &WiredOnboardProfileSelection,
    ) -> Result<(), ApplyError<DiagnosticError>> {
        self.admit_wired_lab(expected_parent)
            .map_err(|error| ApplyError::BeforeWrite(ExchangeError::Transport(error)))?;
        let result = selection.apply_with_transport(&mut self.encoder, |request| {
            validate_parent(&self.control, expected_parent)?;
            let response = pinned_exchange(&self.control, &mut self.device, request)?;
            validate_parent(&self.control, expected_parent)?;
            Ok(response.to_vec())
        });
        self.usable = result.is_ok();
        result
    }
}
