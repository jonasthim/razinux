//! Bounded profile transfer outside the paint loop. Exports replace atomically.
use razinux_core::workspace::ProfileBundle;
use razinux_service::workspace_repository::{MAX_DOCUMENT, decode_profile};
use std::{
    fs::File,
    io::Read,
    path::Path,
    sync::mpsc::{self, Receiver, TryRecvError},
};
/// `replace` is granted only by the explicit Replace existing file action.
pub fn write_profile(path: &Path, bundle: &ProfileBundle, replace: bool) -> Result<(), String> {
    let bytes =
        razinux_service::workspace_repository::encode_profile(bundle).map_err(|e| e.to_string())?;
    crate::atomic_files::write(path, &bytes, replace)
}
pub struct WriteJob(crate::atomic_files::Job);
impl WriteJob {
    pub fn start(path: String, bundle: ProfileBundle, replace: bool) -> Result<Self, String> {
        crate::atomic_files::Job::spawn(move || write_profile(Path::new(&path), &bundle, replace))
            .map(Self)
    }
    pub fn poll(&self) -> Option<Result<(), String>> {
        self.0.poll()
    }
    pub fn finish(self) -> Result<(), String> {
        self.0.finish()
    }
}
pub fn read_profile(path: &Path) -> Result<ProfileBundle, String> {
    if !path.is_absolute() {
        return Err("Enter an absolute profile file path".into());
    }
    let fd = rustix::fs::open(
        path,
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::NONBLOCK | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )
    .map_err(|e| e.to_string())?;
    let file = File::from(fd);
    let metadata = file.metadata().map_err(|e| e.to_string())?;
    if !metadata.is_file() {
        return Err("Choose a regular profile file".into());
    }
    if metadata.len() > MAX_DOCUMENT as u64 {
        return Err("Profile file exceeds the size limit".into());
    }
    let mut bytes = vec![];
    file.take((MAX_DOCUMENT + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_DOCUMENT {
        return Err("Profile file exceeds the size limit".into());
    }
    decode_profile(&bytes).map_err(|e| e.to_string())
}
pub struct ReadJob {
    path: String,
    rx: Receiver<Result<ProfileBundle, String>>,
}
impl ReadJob {
    pub fn start(path: String) -> Result<Self, String> {
        let source = path.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("razinux-profile-import".into())
            .spawn(move || {
                let _ = tx.send(read_profile(Path::new(&source)));
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { rx, path })
    }
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn poll(&self) -> Option<Result<ProfileBundle, String>> {
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("Profile file reader stopped".into())),
        }
    }
}
