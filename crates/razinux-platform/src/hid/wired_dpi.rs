//! Candidate wired Apply path for isolated validation.
use super::{
    ControlDevice, DiagnosticError, DiagnosticSession, HidHandle, UsbParentObservation,
    pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    stages::Observation,
    wired_edit::{ApplyError, ExchangeError},
};

#[cfg(feature = "naga-dpi-wired")]
use razinux_protocol::naga_pro::wired_edit::WiredActiveStageEdit;
#[cfg(feature = "naga-dpi-write-lab")]
use razinux_protocol::naga_pro::wired_edit::WiredStageEdit;

impl DiagnosticSession {
    /// Run one candidate edit on the pinned wired control handle.
    ///
    /// The caller supplies the observed parent generation and a draft from a
    /// previous full bank read. Once the transaction starts, failure requires
    /// a new session and fresh observation before offering another edit.
    #[cfg(feature = "naga-dpi-write-lab")]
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

    #[cfg(feature = "naga-dpi-wired")]
    pub fn wired_active_dpi_ready(&mut self, parent: &UsbParentObservation) -> bool {
        self.admit_pinned_wired_naga(parent).is_ok()
            && WiredActiveStageEdit::read_context(&mut self.encoder, &mut |request| {
                stage_exchange(&self.control, &mut self.device, parent, request)
            })
            .is_ok()
    }

    #[cfg(feature = "naga-dpi-wired")]
    pub fn apply_wired_active_dpi(
        &mut self,
        parent: &UsbParentObservation,
        edit: &WiredActiveStageEdit,
    ) -> Result<Observation, ApplyError<DiagnosticError>> {
        self.admit_pinned_wired_naga(parent)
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
