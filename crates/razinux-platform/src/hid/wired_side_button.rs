//! Side-button remapping in the USB lab and the opt-in wired validation build.
use super::{
    DiagnosticError, DiagnosticSession, UsbParentObservation, pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    wired_edit::{ApplyError, ExchangeError},
    wired_side_button_edit::WiredSideButtonEdit,
};

impl DiagnosticSession {
    /// Apply one staged side-button edit to the admitted USB generation.
    pub fn apply_wired_side_button_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edit: &WiredSideButtonEdit,
    ) -> Result<(), ApplyError<DiagnosticError>> {
        #[cfg(feature = "naga-side-button-wired-trial")]
        if std::os::unix::ffi::OsStrExt::as_bytes(expected_parent.sysfs_path.as_os_str())
            .starts_with(b"/sys/devices/pci")
        {
            self.admit_pinned_wired_naga(expected_parent)
                .map_err(|error| ApplyError::BeforeWrite(ExchangeError::Transport(error)))?;
            let result = edit.apply_wired_trial(&mut self.encoder, |request| {
                side_button_exchange(&self.control, &mut self.device, expected_parent, request)
            });
            self.usable = result.is_ok();
            return result;
        }
        #[cfg(feature = "naga-side-button-write-lab")]
        {
            self.admit_wired_lab(expected_parent)
                .map_err(|error| ApplyError::BeforeWrite(ExchangeError::Transport(error)))?;
            let result = edit.apply_with_transport(&mut self.encoder, |request| {
                side_button_exchange(&self.control, &mut self.device, expected_parent, request)
            });
            self.usable = result.is_ok();
            result
        }
        #[cfg(not(feature = "naga-side-button-write-lab"))]
        Err(ApplyError::BeforeWrite(ExchangeError::Transport(
            DiagnosticError::UnsupportedTransport,
        )))
    }
}

fn side_button_exchange(
    control: &super::ControlDevice,
    device: &mut super::HidHandle,
    parent: &UsbParentObservation,
    request: &[u8; 90],
) -> Result<Vec<u8>, DiagnosticError> {
    validate_parent(control, parent)?;
    let response = pinned_exchange(control, device, request)?;
    validate_parent(control, parent)?;
    Ok(response.to_vec())
}
