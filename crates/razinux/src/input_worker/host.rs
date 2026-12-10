use super::{Selection, server::Driver};
use razinux_platform::input_capture::{CaptureRead, LinuxInput};
use std::io;
#[derive(Default)]
pub(super) struct Hardware {
    source: Option<LinuxInput>,
}
impl Driver for Hardware {
    fn observe(&self) -> io::Result<razinux_platform::input_capture::InputObservation> {
        self.source
            .as_ref()
            .ok_or_else(|| io::Error::other("Capture not open"))?
            .observe()
    }
    fn parent_state(&self) -> io::Result<(u32, bool)> {
        razinux_platform::worker_parent::state()
    }
    fn inventory(&mut self) -> io::Result<razinux_platform::input_sources::InputInventory> {
        razinux_platform::input_sources::discover_input_sources(
            std::path::Path::new("/sys/class/input"),
            std::path::Path::new("/dev/input"),
        )
    }
    fn open(&mut self, selection: &Selection) -> io::Result<()> {
        self.source = Some(LinuxInput::open(selection)?);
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
