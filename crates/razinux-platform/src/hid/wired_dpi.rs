//! Candidate wired Apply path for isolated validation.
use super::{
    ControlDevice, DiagnosticError, DiagnosticSession, HidHandle, UsbParentObservation,
    pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    stages::Observation,
    wired_edit::{ApplyError, ExchangeError, WiredStageEdit},
};

#[cfg(feature = "naga-dpi-wired-trial")]
use razinux_protocol::naga_pro::wired_edit::WiredStageTrial;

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
        self.admit_wired_lab(expected_parent)
            .map_err(|error| ApplyError::BeforeWrite(ExchangeError::Transport(error)))?;
        let result = edit.apply_with_transport(&mut self.encoder, |request| {
            stage_exchange(&self.control, &mut self.device, expected_parent, request)
        });
        self.usable = result.is_ok();
        result
    }

    #[cfg(feature = "naga-dpi-wired-trial")]
    pub fn wired_dpi_trial_ready(&mut self, parent: &UsbParentObservation) -> bool {
        self.admit_wired_naga_trial(parent).is_ok()
            && WiredStageTrial::read_context(&mut self.encoder, &mut |request| {
                stage_exchange(&self.control, &mut self.device, parent, request)
            })
            .is_ok()
    }

    #[cfg(feature = "naga-dpi-wired-trial")]
    pub fn apply_wired_dpi_trial(
        &mut self,
        parent: &UsbParentObservation,
        edit: &WiredStageTrial,
    ) -> Result<Observation, ApplyError<DiagnosticError>> {
        self.admit_wired_naga_trial(parent)
            .map_err(|error| ApplyError::BeforeWrite(ExchangeError::Transport(error)))?;
        let result = edit.apply_with_transport(&mut self.encoder, |request| {
            stage_exchange(&self.control, &mut self.device, parent, request)
        });
        self.usable = result.is_ok();
        result
    }
}

fn stage_exchange(
    control: &ControlDevice,
    device: &mut HidHandle,
    parent: &UsbParentObservation,
    request: &[u8; 90],
) -> Result<Vec<u8>, DiagnosticError> {
    validate_parent(control, parent)?;
    let response = pinned_exchange(control, device, request)?;
    validate_parent(control, parent)?;
    Ok(response.to_vec())
}
