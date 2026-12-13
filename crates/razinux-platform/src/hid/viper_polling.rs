//! Polling edits through the Viper Mini interface in the isolated USB lab.
use super::{
    DiagnosticError, DiagnosticSession, UsbParentObservation, is_viper_control, pinned_exchange,
    validate_dummy_usb_parent, validate_parent,
};
use razinux_protocol::naga_pro::{
    PollingRate,
    viper_polling_edit::ViperPollingEdit,
    wired_edit::{ApplyError, ExchangeError},
};

impl DiagnosticSession {
    pub fn apply_viper_polling_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        reference_descriptor: &[u8],
        edit: &ViperPollingEdit,
    ) -> Result<PollingRate, ApplyError<DiagnosticError>> {
        let before_write = |error| ApplyError::BeforeWrite(ExchangeError::Transport(error));
        if !self.usable {
            return Err(before_write(DiagnosticError::Unusable));
        }
        if !is_viper_control(self.control.identity) {
            return Err(before_write(DiagnosticError::UnsupportedTransport));
        }
        validate_dummy_usb_parent(&self.control, expected_parent).map_err(before_write)?;
        let descriptor = self.device.report_descriptor().map_err(before_write)?;
        if descriptor.is_empty() || descriptor != reference_descriptor {
            return Err(before_write(DiagnosticError::IdentityChanged));
        }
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
