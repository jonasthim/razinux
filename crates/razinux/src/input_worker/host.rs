use super::{Selection, server::Driver};
use razinux_platform::input_capture::{CaptureRead, LinuxInput};
use std::{ffi::OsStr, io, os::unix::ffi::OsStrExt, path::Path};
#[derive(Default)]
pub(super) struct Hardware {
    source: Option<LinuxInput>,
}
impl Driver for Hardware {
    fn parent_state(&self) -> io::Result<(u32, bool)> {
        razinux_platform::worker_parent::state()
    }
    fn open(&mut self, selection: &Selection) -> io::Result<()> {
        self.source = Some(LinuxInput::open(
            Path::new(OsStr::from_bytes(&selection.path)),
            selection.identity,
        )?);
        Ok(())
    }
    fn read_frame(&mut self) -> io::Result<CaptureRead> {
        self.source
            .as_mut()
            .ok_or_else(|| io::Error::other("Capture not open"))?
            .read_frame()
    }
    fn key_state(&self) -> io::Result<Vec<u16>> {
        Ok(self
            .source
            .as_ref()
            .ok_or_else(|| io::Error::other("Capture not open"))?
            .key_state()?
            .iter()
            .map(|k| k.code())
            .collect())
    }
}
