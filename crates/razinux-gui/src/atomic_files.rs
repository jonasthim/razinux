//! Shared private, bounded, atomic file export. Never elevates or uploads.
use std::{
    fs::File,
    io::Write,
    path::Path,
    sync::mpsc::{self, Receiver, TryRecvError},
};
pub(crate) fn write(path: &Path, bytes: &[u8], replace: bool) -> Result<(), String> {
    use rustix::fs::{self, AtFlags, FileType, Mode, OFlags, RenameFlags};
    if !path.is_absolute() {
        return Err("Enter an absolute file path".into());
    }
    if bytes.is_empty() || bytes.len() > razinux_service::workspace_repository::MAX_DOCUMENT {
        return Err("Export exceeds the document size limit".into());
    }
    let name = path.file_name().ok_or("Choose a file name")?;
    let parent = path.parent().ok_or("Choose a directory")?;
    let dir = fs::open(
        parent,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|e| e.to_string())?;
    match fs::statat(&dir, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => {
            if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
                return Err("Choose a regular file; links are not replaced".into());
            }
            if !replace {
                return Err(
                    "File already exists. Select Replace existing file or choose another name"
                        .into(),
                );
            }
        }
        Err(rustix::io::Errno::NOENT) => {}
        Err(e) => return Err(e.to_string()),
    }
    let temporary = format!(".razinux-export-{}", razinux_core::ProfileId::new_v4());
    let fd = fs::openat(
        &dir,
        &temporary,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::RUSR | Mode::WUSR,
    )
    .map_err(|e| e.to_string())?;
    let result = (|| {
        let mut file = File::from(fd);
        file.write_all(bytes).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        fs::renameat_with(
            &dir,
            &temporary,
            &dir,
            name,
            if replace {
                RenameFlags::empty()
            } else {
                RenameFlags::NOREPLACE
            },
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    })();
    // On any failure before rename the original file is untouched. Never remove
    // the selected destination, including after a failed rename.
    let _ = fs::unlinkat(&dir, &temporary, AtFlags::empty());
    result
}
pub(crate) struct Job(Receiver<Result<(), String>>);
impl Job {
    pub(crate) fn spawn(
        operation: impl FnOnce() -> Result<(), String> + Send + 'static,
    ) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("razinux-file-export".into())
            .spawn(move || {
                let _ = tx.send(operation());
            })
            .map_err(|e| e.to_string())?;
        Ok(Self(rx))
    }
    pub(crate) fn poll(&self) -> Option<Result<(), String>> {
        match self.0.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("File export worker stopped".into())),
        }
    }
    pub(crate) fn finish(self) -> Result<(), String> {
        self.0
            .recv()
            .map_err(|_| "File export worker stopped".to_owned())?
    }
}
