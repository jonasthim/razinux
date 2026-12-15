//! Stage edits through the Viper Mini interface in the isolated USB lab.
use super::{
    DiagnosticError, DiagnosticSession, UsbParentObservation, pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    stages::Observation,
    viper_stage_edit::ViperStageEdit,
    wired_edit::{ApplyError, ExchangeError},
};

impl DiagnosticSession {
    pub fn apply_pinned_viper_stage_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edit: &ViperStageEdit,
    ) -> Result<Observation, ApplyError<DiagnosticError>> {
        self.apply_viper_stage_edit(expected_parent, &super::MOUSE_CONTROL_DESCRIPTOR, edit)
    }

    pub fn apply_viper_stage_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        reference_descriptor: &[u8],
        edit: &ViperStageEdit,
    ) -> Result<Observation, ApplyError<DiagnosticError>> {
        self.admit_viper_lab(expected_parent, reference_descriptor)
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
