//! Candidate polling-rate changes through the isolated dummy USB controller.
use super::{
    DiagnosticError, DiagnosticSession, UsbParentObservation, pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    PollingRate,
    wired_edit::{ApplyError, ExchangeError},
    wired_polling_edit::WiredPollingEdit,
};

impl DiagnosticSession {
    /// Apply one staged change to the original dummy USB generation.
    /// An admitted failure retires the session.
    pub fn apply_wired_polling_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edit: &WiredPollingEdit,
    ) -> Result<PollingRate, ApplyError<DiagnosticError>> {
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
