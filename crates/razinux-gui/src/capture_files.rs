//! Capture export outside the paint loop, using the shared atomic file writer.
use razinux_core::capture::CaptureDocument;
use std::path::Path;
pub fn write_capture(path: &Path, document: &CaptureDocument, replace: bool) -> Result<(), String> {
    let bytes = razinux_service::capture_file::encode(document)?;
    crate::atomic_files::write(path, &bytes, replace)
}
pub struct WriteJob(crate::atomic_files::Job);
impl WriteJob {
    pub fn start(path: String, document: CaptureDocument, replace: bool) -> Result<Self, String> {
        crate::atomic_files::Job::spawn(move || write_capture(Path::new(&path), &document, replace))
            .map(Self)
    }
    pub fn poll(&self) -> Option<Result<(), String>> {
        self.0.poll()
    }
    pub fn finish(self) -> Result<(), String> {
        self.0.finish()
    }
}
