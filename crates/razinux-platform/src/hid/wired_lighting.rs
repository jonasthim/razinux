//! Candidate lighting writes use only synthetic USB devices on dummy_hcd.
use super::{
    ControlDevice, DiagnosticError, DiagnosticSession, FeatureReports, HidDevice,
    UsbParentObservation, pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    WIRED_PRODUCT_ID,
    lighting::Observation,
    wired_edit::{ApplyError, ExchangeError},
    wired_lighting_edit::WiredBrightnessEdit,
    wired_lighting_preview::{PreviewAttempt, PreviewError, PreviewTransport, preview_static},
};
use std::{path::Path, time::Duration};

impl DiagnosticSession {
    /// Apply one candidate brightness change while holding the existing device
    /// lock. An error after admission retires the session for further work.
    pub fn apply_wired_brightness_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edit: &WiredBrightnessEdit,
    ) -> Result<Observation, ApplyError<DiagnosticError>> {
        let before_write = |error| ApplyError::BeforeWrite(ExchangeError::Transport(error));
        self.admit_lighting_lab(expected_parent)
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

    /// Hold one static frame in the dummy USB lab and verify the original
    /// lighting observations after releasing software mode.
    pub fn preview_wired_static(
        &mut self,
        expected_parent: &UsbParentObservation,
        colour: [u8; 3],
        duration: Duration,
    ) -> Result<PreviewAttempt<DiagnosticError>, PreviewError<DiagnosticError>> {
        self.admit_lighting_lab(expected_parent)
            .map_err(|error| PreviewError::Exchange(ExchangeError::Transport(error)))?;
        let mut transport = LabPreview {
            control: &self.control,
            parent: expected_parent,
            device: &mut self.device,
            duration,
        };
        let result = preview_static(&mut self.encoder, &mut transport, colour);
        self.usable = result.as_ref().is_ok_and(|attempt| {
            attempt.stream.is_ok() && attempt.reset.is_ok() && attempt.restored.is_ok()
        });
        result
    }

    fn admit_lighting_lab(
        &self,
        expected_parent: &UsbParentObservation,
    ) -> Result<(), DiagnosticError> {
        if !self.usable {
            return Err(DiagnosticError::Unusable);
        }
        if self.control.product_id() != WIRED_PRODUCT_ID {
            return Err(DiagnosticError::UnsupportedTransport);
        }
        let current = self.control.usb_parent()?;
        if &current != expected_parent {
            return Err(DiagnosticError::IdentityChanged);
        }
        if !current
            .sysfs_path
            .starts_with(Path::new("/sys/devices/platform/dummy_hcd.0"))
        {
            return Err(DiagnosticError::UnsupportedTransport);
        }
        Ok(())
    }
}

struct LabPreview<'a> {
    control: &'a ControlDevice,
    parent: &'a UsbParentObservation,
    device: &'a mut HidDevice,
    duration: Duration,
}

impl PreviewTransport for LabPreview<'_> {
    type Error = DiagnosticError;

    fn exchange(&mut self, request: &[u8; 90]) -> Result<Vec<u8>, Self::Error> {
        validate_parent(self.control, self.parent)?;
        let response = pinned_exchange(self.control, self.device, request)?;
        validate_parent(self.control, self.parent)?;
        Ok(response.to_vec())
    }

    fn send_frame(&mut self, frame: &[u8; 90]) -> Result<(), Self::Error> {
        validate_parent(self.control, self.parent)?;
        self.control.generation.validate()?;
        let mut report = [0; 91];
        report[1..].copy_from_slice(frame);
        self.device.send(&report)?;
        self.control.generation.validate()?;
        validate_parent(self.control, self.parent)
    }

    fn hold_frame(&mut self) {
        std::thread::sleep(self.duration);
    }
}
