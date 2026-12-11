//! Candidate wired Apply path for isolated validation.
use super::{
    DiagnosticError, DiagnosticSession, UsbParentObservation, pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    WIRED_PRODUCT_ID,
    stages::Observation,
    wired_edit::{ApplyError, ExchangeError, WiredStageEdit},
};

impl DiagnosticSession {
    /// Run one candidate edit on the pinned wired control handle.
    ///
    /// The caller supplies the observed parent generation and a draft from a
    /// previous full bank read. Once the transaction starts, failure requires
    /// a new session and fresh observation before offering another edit.
    pub fn apply_wired_stage_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edit: &WiredStageEdit,
    ) -> Result<Observation, ApplyError<DiagnosticError>> {
        if !self.usable {
            return Err(ApplyError::BeforeWrite(ExchangeError::Transport(
                DiagnosticError::Unusable,
            )));
        }
        if self.control.product_id() != WIRED_PRODUCT_ID {
            return Err(ApplyError::BeforeWrite(ExchangeError::Transport(
                DiagnosticError::UnsupportedTransport,
            )));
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
