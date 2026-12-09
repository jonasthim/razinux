//! Bounded profile transfer outside the paint loop. Exports replace atomically.
use razinux_core::workspace::ProfileBundle;
use razinux_service::workspace_repository::{MAX_DOCUMENT, decode_profile};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
    sync::mpsc::{self, Receiver, TryRecvError},
};
/// `replace` is granted only by the explicit Replace existing file action.
pub fn write_profile(path: &Path, bundle: &ProfileBundle, replace: bool) -> Result<(), String> {
    use rustix::fs::{self, AtFlags, FileType, Mode, OFlags, RenameFlags};
    if !path.is_absolute() {
        return Err("Enter an absolute profile file path".into());
    }
    // Validate and bound before creating anything. Pin the selected directory for
    // all subsequent operations so a renamed parent cannot redirect the write.
    let bytes =
        razinux_service::workspace_repository::encode_profile(bundle).map_err(|e| e.to_string())?;
    let name = path.file_name().ok_or("Choose a profile file name")?;
    let parent = path.parent().ok_or("Choose a profile directory")?;
    let dir = fs::open(
        parent,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|e| e.to_string())?;
    match fs::statat(&dir, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => {
            if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
                return Err("Choose a regular profile file; links are not replaced".into());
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
        file.write_all(&bytes).map_err(|e| e.to_string())?;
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
pub struct WriteJob(Receiver<Result<(), String>>);
impl WriteJob {
    pub fn start(path: String, bundle: ProfileBundle, replace: bool) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("razinux-profile-export".into())
            .spawn(move || {
                let _ = tx.send(write_profile(Path::new(&path), &bundle, replace));
            })
            .map_err(|e| e.to_string())?;
        Ok(Self(rx))
    }
    pub fn poll(&self) -> Option<Result<(), String>> {
        match self.0.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("Profile file writer stopped".into())),
        }
    }
    pub fn finish(self) -> Result<(), String> {
        self.0
            .recv()
            .map_err(|_| "Profile file writer stopped".to_owned())?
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
