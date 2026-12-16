//! Open only a pinned hidraw node without enumerating driver attributes.
use super::{ControlDevice, DiagnosticError};
use crate::transport25::FeatureReports;
use hidapi::{HidApi, HidDevice};
use nix::libc;
use std::{
    ffi::CString,
    fs::OpenOptions,
    io,
    os::{
        fd::AsRawFd,
        unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt},
    },
};

pub(super) struct HidHandle(HidDevice);

impl HidHandle {
    pub(super) fn open(candidate: &ControlDevice) -> Result<Self, DiagnosticError> {
        let parent = candidate.usb_parent()?;
        let generation = &candidate.generation;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(&generation.node)?;
        let meta = file.metadata()?;
        if !meta.file_type().is_char_device()
            || (meta.dev(), meta.ino(), meta.rdev()) != generation.node_identity
        {
            return Err(DiagnosticError::IdentityChanged);
        }

        // All discovery comes from bounded kernel metadata. The Linux native
        // HID backend only performs hidraw I/O on this already pinned node.
        HidApi::disable_device_discovery();
        let api = HidApi::new().map_err(DiagnosticError::Hid)?;
        let pinned = CString::new(format!("/proc/self/fd/{}", file.as_raw_fd()))
            .map_err(io::Error::other)?;
        let device = api.open_path(&pinned).map_err(DiagnosticError::Hid)?;
        if candidate.usb_parent()? != parent {
            return Err(DiagnosticError::IdentityChanged);
        }
        Ok(Self(device))
    }

    #[cfg(any(
        feature = "naga-lighting-write-lab",
        feature = "naga-wired-wheel-lighting-trial",
        feature = "naga-side-button-wired-trial",
        feature = "naga-dpi-wired",
        feature = "viper-button-research",
        feature = "viper-lighting-write-lab",
        feature = "viper-dpi-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    pub(super) fn report_descriptor(&self) -> Result<Vec<u8>, DiagnosticError> {
        let mut bytes = vec![0; hidapi::MAX_REPORT_DESCRIPTOR_SIZE];
        let count = self
            .0
            .get_report_descriptor(&mut bytes)
            .map_err(DiagnosticError::Hid)?;
        bytes.truncate(count);
        Ok(bytes)
    }
}

impl FeatureReports for HidHandle {
    fn send(&mut self, report: &[u8]) -> io::Result<()> {
        self.0
            .send_feature_report(report)
            .map_err(|error| io::Error::other(error.to_string()))
    }

    fn receive(&mut self, report: &mut [u8]) -> io::Result<usize> {
        self.0
            .get_feature_report(report)
            .map_err(|error| io::Error::other(error.to_string()))
    }
}
