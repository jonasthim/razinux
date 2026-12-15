//! Candidate slot 1 brightness edits on a descriptor-pinned Viper Mini USB fixture.
use super::{
    DiagnosticError, DiagnosticSession, UsbParentObservation, pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    lighting::Observation,
    wired_edit::{ApplyError, ExchangeError},
    wired_lighting_edit::{BrightnessTarget, WiredBrightnessEdit},
};

impl DiagnosticSession {
    pub fn apply_pinned_viper_brightness_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edit: &WiredBrightnessEdit,
    ) -> Result<Observation, ApplyError<DiagnosticError>> {
        self.apply_viper_brightness_edit(expected_parent, &super::MOUSE_CONTROL_DESCRIPTOR, edit)
    }

    pub fn apply_viper_brightness_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        reference_descriptor: &[u8],
        edit: &WiredBrightnessEdit,
    ) -> Result<Observation, ApplyError<DiagnosticError>> {
        let before_write = |error| ApplyError::BeforeWrite(ExchangeError::Transport(error));
        if edit.target() != BrightnessTarget::ViperMini {
            return Err(before_write(DiagnosticError::UnsupportedTransport));
        }
        self.admit_viper_lab(expected_parent, reference_descriptor)
            .map_err(before_write)?;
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
