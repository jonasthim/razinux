//! Candidate slot 1 brightness edits on a descriptor-pinned Viper Mini USB fixture.
use super::{
    DiagnosticError, DiagnosticSession, UsbParentObservation, pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    lighting::Observation,
    wired_edit::{ApplyError, ExchangeError},
    wired_lighting_edit::{BrightnessTarget, WiredBrightnessEdit},
};

// Measured wired interface 00. See docs/research/viper-mini-lighting.md.
// SHA-256 7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4.
const DESCRIPTOR: [u8; 94] = [
    0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x09, 0x01, 0xa1, 0x00, 0x05, 0x09, 0x19, 0x01, 0x29, 0x05,
    0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x05, 0x81, 0x02, 0x75, 0x01, 0x95, 0x03, 0x81, 0x03,
    0x06, 0x00, 0xff, 0x09, 0x40, 0x75, 0x08, 0x95, 0x02, 0x15, 0x81, 0x25, 0x7f, 0x81, 0x02, 0x05,
    0x01, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7f, 0x75, 0x08, 0x95, 0x01, 0x81, 0x06, 0x09, 0x30, 0x09,
    0x31, 0x16, 0x00, 0x80, 0x26, 0xff, 0x7f, 0x75, 0x10, 0x95, 0x02, 0x81, 0x06, 0xc0, 0x06, 0x00,
    0xff, 0x09, 0x02, 0x15, 0x00, 0x25, 0x01, 0x75, 0x08, 0x95, 0x5a, 0xb1, 0x01, 0xc0,
];

impl DiagnosticSession {
    pub fn apply_pinned_viper_brightness_edit(
        &mut self,
        expected_parent: &UsbParentObservation,
        edit: &WiredBrightnessEdit,
    ) -> Result<Observation, ApplyError<DiagnosticError>> {
        self.apply_viper_brightness_edit(expected_parent, &DESCRIPTOR, edit)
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
