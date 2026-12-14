use super::{
    ControlToken, DiagnosticError, DiagnosticSession, UsbParentObservation, is_viper_control,
    validate_parent,
};
use crate::transport25::{FeatureReports, exchange};
use razinux_protocol::viper_buttons::{Observation, observe};
use serde::Serialize;
use std::io;

#[derive(Debug, Serialize)]
#[serde(tag = "direction", rename_all = "snake_case")]
enum FeatureReport {
    Out { bytes: Vec<u8> },
    In { bytes: Vec<u8> },
}

#[derive(Debug, Serialize)]
pub struct ViperButtonCapture {
    control: ControlToken,
    parent: UsbParentObservation,
    descriptor: Vec<u8>,
    reports: Vec<FeatureReport>,
    pub outcome: Result<Observation, String>,
}

struct Trace<'a> {
    device: &'a mut dyn FeatureReports,
    reports: Vec<FeatureReport>,
}

impl FeatureReports for Trace<'_> {
    fn send(&mut self, report: &[u8]) -> io::Result<()> {
        self.device.send(report)?;
        self.reports.push(FeatureReport::Out {
            bytes: report.into(),
        });
        Ok(())
    }

    fn receive(&mut self, report: &mut [u8]) -> io::Result<usize> {
        let count = self.device.receive(report)?;
        self.reports.push(FeatureReport::In {
            bytes: report[..count.min(report.len())].into(),
        });
        Ok(count)
    }
}

// Measured wired interface 00. See docs/research/viper-mini-assignment-capture.md.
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
    pub fn read_viper_buttons_in_lab(
        &mut self,
        expected_parent: &UsbParentObservation,
    ) -> Result<Observation, String> {
        super::validate_dummy_usb_parent(&self.control, expected_parent)
            .map_err(|error| format!("{error:?}"))?;
        self.capture_viper_buttons(expected_parent, &DESCRIPTOR)
            .map_err(|error| format!("{error:?}"))?
            .outcome
    }
    /// Manually capture Viper Mini interface zero using the recorded descriptor.
    /// The feature holds the per-node lock and sends only bounded getter reports.
    pub fn capture_viper_buttons(
        &mut self,
        expected_parent: &UsbParentObservation,
        reference_descriptor: &[u8],
    ) -> Result<ViperButtonCapture, DiagnosticError> {
        if !self.usable {
            return Err(DiagnosticError::Unusable);
        }
        if !is_viper_control(self.control.identity) {
            return Err(DiagnosticError::UnsupportedTransport);
        }
        validate_parent(&self.control, expected_parent)?;
        let descriptor = self.device.report_descriptor()?;
        if descriptor.is_empty() || descriptor != reference_descriptor {
            return Err(DiagnosticError::IdentityChanged);
        }

        let mut trace = Trace {
            device: &mut self.device,
            reports: Vec::new(),
        };
        let outcome = observe(&mut self.encoder, |frame| {
            validate_parent(&self.control, expected_parent)?;
            let response = exchange(&mut trace, frame, &mut std::thread::sleep);
            validate_parent(&self.control, expected_parent)?;
            response.map_err(DiagnosticError::Exchange)
        })
        .map_err(|error| format!("{error:?}"));
        self.usable = outcome.is_ok();
        Ok(ViperButtonCapture {
            control: self.control.token(),
            parent: expected_parent.clone(),
            descriptor,
            reports: trace.reports,
            outcome,
        })
    }
}
