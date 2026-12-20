//! Lighting writes on pinned wired hardware or explicitly admitted dummy USB devices.
use super::{
    ControlDevice, DiagnosticError, DiagnosticSession, HidHandle, MOUSE_CONTROL_DESCRIPTOR,
    UsbParentObservation, pinned_exchange, validate_dummy_usb_parent, validate_parent,
};
use crate::transport25::FeatureReports;
use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::{
        RECEIVER_PRODUCT_ID,
        lighting::Observation,
        wired_edit::{ApplyError, ExchangeError},
        wired_effect_edit::{WiredEffectEdit, WiredEffectSnapshot},
        wired_lighting_edit::{BrightnessTarget, WiredBrightnessEdit},
        wired_lighting_preview::{
            BreathingColours, FRAME_INTERVAL, PreviewAttempt, PreviewError, PreviewTransport,
            ReactiveDuration, TidalDirection, preview_breathing_cycles,
            preview_random_tidal_cycles, preview_reactive_pulse, preview_spectrum_cycles,
            preview_static, preview_tidal_cycles,
        },
    },
};
use std::{num::NonZeroU8, time::Duration};

impl DiagnosticSession {
    /// Apply one candidate brightness change while holding the existing device
    /// lock. An error after admission retires the session for further work.
    pub fn apply_naga_brightness_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edit: &WiredBrightnessEdit,
    ) -> Result<Observation, ApplyError<DiagnosticError>> {
        let before_write = |error| ApplyError::BeforeWrite(ExchangeError::Transport(error));
        match edit.target() {
            #[cfg(feature = "naga-wired-brightness-trial")]
            BrightnessTarget::NagaProWheelTrial => self
                .admit_pinned_wired_naga(expected_parent)
                .map_err(before_write)?,
            BrightnessTarget::NagaPro => self
                .admit_lighting_lab(expected_parent)
                .map_err(before_write)?,
            BrightnessTarget::NagaProReceiver => {
                if !cfg!(feature = "naga-lighting-write-lab") {
                    return Err(before_write(DiagnosticError::UnsupportedTransport));
                }
                if !self.usable {
                    return Err(before_write(DiagnosticError::Unusable));
                }
                if !self.control.identity.is_usb_control()
                    || self.control.product_id() != RECEIVER_PRODUCT_ID
                {
                    return Err(before_write(DiagnosticError::UnsupportedTransport));
                }
                validate_dummy_usb_parent(&self.control, expected_parent).map_err(before_write)?;
                if self.device.report_descriptor().map_err(before_write)?
                    != MOUSE_CONTROL_DESCRIPTOR
                {
                    return Err(before_write(DiagnosticError::IdentityChanged));
                }
            }
            BrightnessTarget::ViperMini => {
                return Err(before_write(DiagnosticError::UnsupportedTransport));
            }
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

    /// Read one wired lab snapshot using the same measurements as Apply.
    pub fn read_wired_effect_snapshot_lab(
        &mut self,
        parent: &UsbParentObservation,
    ) -> Result<WiredEffectSnapshot, ExchangeError<DiagnosticError>> {
        self.admit_wired_effect_lab(parent)
            .map_err(ExchangeError::Transport)?;
        let result = WiredEffectSnapshot::read(&mut self.encoder, |request| {
            validate_parent(&self.control, parent)?;
            let response = pinned_exchange(&self.control, &mut self.device, request)?;
            validate_parent(&self.control, parent)?;
            Ok(response.to_vec())
        });
        self.usable = result.is_ok();
        result
    }

    /// Apply one firmware effect on the admitted simulated wired mouse.
    pub fn apply_wired_effect_edit_lab(
        &mut self,
        parent: &UsbParentObservation,
        edit: &WiredEffectEdit,
    ) -> Result<WiredEffectSnapshot, ApplyError<DiagnosticError>> {
        self.admit_wired_effect_lab(parent)
            .map_err(|error| ApplyError::BeforeWrite(ExchangeError::Transport(error)))?;
        let result = edit.apply_with_transport(&mut self.encoder, |request| {
            validate_parent(&self.control, parent)?;
            let response = pinned_exchange(&self.control, &mut self.device, request)?;
            validate_parent(&self.control, parent)?;
            Ok(response.to_vec())
        });
        self.usable = result.is_ok();
        result
    }

    fn admit_lighting_lab(&self, parent: &UsbParentObservation) -> Result<(), DiagnosticError> {
        if !cfg!(feature = "naga-lighting-write-lab") {
            return Err(DiagnosticError::UnsupportedTransport);
        }
        self.admit_wired_lab(parent)
    }

    fn admit_wired_effect_lab(
        &mut self,
        parent: &UsbParentObservation,
    ) -> Result<(), DiagnosticError> {
        self.admit_lighting_lab(parent)?;
        if self.device.report_descriptor()? != MOUSE_CONTROL_DESCRIPTOR {
            return Err(DiagnosticError::IdentityChanged);
        }
        Ok(())
    }

    /// Hold one static frame in the dummy USB lab and verify the original
    /// lighting observations after releasing software mode.
    pub fn preview_wired_static(
        &mut self,
        expected_parent: &UsbParentObservation,
        colour: [u8; 3],
        duration: Duration,
    ) -> Result<PreviewAttempt<DiagnosticError>, PreviewError<DiagnosticError>> {
        self.preview_wired_lab(
            expected_parent,
            duration,
            &|| false,
            |encoder, transport| preview_static(encoder, transport, colour),
        )
    }

    /// Replay one already-triggered Reactive pulse in the dummy USB lab.
    pub fn preview_wired_reactive_pulse(
        &mut self,
        expected_parent: &UsbParentObservation,
        colour: [u8; 3],
        duration: ReactiveDuration,
    ) -> Result<PreviewAttempt<DiagnosticError>, PreviewError<DiagnosticError>> {
        self.preview_wired_lab(
            expected_parent,
            ReactiveDuration::FRAME_INTERVAL,
            &|| false,
            |encoder, transport| preview_reactive_pulse(encoder, transport, colour, duration),
        )
    }

    /// Play the first Breathing cycle in the dummy USB lab.
    pub fn preview_wired_breathing_cycle(
        &mut self,
        expected_parent: &UsbParentObservation,
        colours: BreathingColours,
    ) -> Result<PreviewAttempt<DiagnosticError>, PreviewError<DiagnosticError>> {
        self.preview_wired_breathing_cycles(expected_parent, colours, NonZeroU8::MIN)
    }

    /// Keep a single preview open across consecutive Breathing cycles.
    pub fn preview_wired_breathing_cycles(
        &mut self,
        expected_parent: &UsbParentObservation,
        colours: BreathingColours,
        count: NonZeroU8,
    ) -> Result<PreviewAttempt<DiagnosticError>, PreviewError<DiagnosticError>> {
        self.preview_wired_lab(
            expected_parent,
            FRAME_INTERVAL,
            &|| false,
            |encoder, transport| preview_breathing_cycles(encoder, transport, colours, count),
        )
    }

    /// Play complete Spectrum cycles in the dummy USB lab.
    pub fn preview_wired_spectrum_cycles(
        &mut self,
        expected_parent: &UsbParentObservation,
        count: NonZeroU8,
    ) -> Result<PreviewAttempt<DiagnosticError>, PreviewError<DiagnosticError>> {
        self.preview_wired_lab(
            expected_parent,
            FRAME_INTERVAL,
            &|| false,
            |encoder, transport| preview_spectrum_cycles(encoder, transport, count),
        )
    }

    /// Play complete fixed-colour Tidal cycles in the dummy USB lab.
    pub fn preview_wired_tidal_cycles(
        &mut self,
        expected_parent: &UsbParentObservation,
        colours: [[u8; 3]; 2],
        direction: TidalDirection,
        count: NonZeroU8,
    ) -> Result<PreviewAttempt<DiagnosticError>, PreviewError<DiagnosticError>> {
        let [first, second] = colours;
        self.preview_wired_lab(
            expected_parent,
            FRAME_INTERVAL,
            &|| false,
            |encoder, transport| {
                preview_tidal_cycles(encoder, transport, first, second, direction, count)
            },
        )
    }

    /// Play random-colour Tidal cycles in the dummy USB lab.
    pub fn preview_wired_random_tidal_cycles(
        &mut self,
        expected_parent: &UsbParentObservation,
        direction: TidalDirection,
        count: NonZeroU8,
    ) -> Result<PreviewAttempt<DiagnosticError>, PreviewError<DiagnosticError>> {
        self.preview_wired_lab(
            expected_parent,
            FRAME_INTERVAL,
            &|| false,
            |encoder, transport| preview_random_tidal_cycles(encoder, transport, direction, count),
        )
    }

    /// Run a wired preview while holding the device lock through restoration.
    /// The stop signal is observed between frames. Cleanup still uses the
    /// pinned connection and verifies the baseline after a stop.
    pub fn preview_wired_lab(
        &mut self,
        expected_parent: &UsbParentObservation,
        duration: Duration,
        cancelled: &dyn Fn() -> bool,
        preview: impl FnOnce(
            &mut Protocol25Encoder,
            &mut LabPreview<'_>,
        )
            -> Result<PreviewAttempt<DiagnosticError>, PreviewError<DiagnosticError>>,
    ) -> Result<PreviewAttempt<DiagnosticError>, PreviewError<DiagnosticError>> {
        self.admit_lighting_lab(expected_parent)
            .map_err(|error| PreviewError::Exchange(ExchangeError::Transport(error)))?;
        let mut transport = LabPreview {
            control: &self.control,
            parent: expected_parent,
            device: &mut self.device,
            duration,
            cancelled,
        };
        let result = preview(&mut self.encoder, &mut transport);
        self.usable = result.as_ref().is_ok_and(|attempt| {
            attempt.stream.is_ok() && attempt.reset.is_ok() && attempt.restored.is_ok()
        });
        result
    }
}

/// Owns the transport for a single preview on the simulated wired mouse.
pub struct LabPreview<'a> {
    control: &'a ControlDevice,
    parent: &'a UsbParentObservation,
    device: &'a mut HidHandle,
    duration: Duration,
    cancelled: &'a dyn Fn() -> bool,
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

    fn cancelled(&self) -> bool {
        (self.cancelled)()
    }
}
