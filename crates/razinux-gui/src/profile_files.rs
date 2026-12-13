//! Bounded profile transfer outside the paint loop. Exports replace atomically.
use razinux_core::{
    synapse4::{Record, Synapse4File},
    workspace::{MAX_PROFILES, ProfileBundle},
};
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
    decode_profile(&read_profile_bytes(path)?).map_err(|e| e.to_string())
}

fn read_profile_bytes(path: &Path) -> Result<Vec<u8>, String> {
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
    Ok(bytes)
}

pub(crate) enum ImportDocument {
    Razinux(ProfileBundle),
    Synapse(Synapse4File),
}

pub(crate) struct SynapseImport {
    pub path: String,
    pub file: Synapse4File,
    pub selected: usize,
    pub labels: Vec<String>,
}

impl SynapseImport {
    pub fn new(path: String, file: Synapse4File) -> Self {
        let labels = file
            .profiles
            .iter()
            .enumerate()
            .map(|(index, record)| {
                let name = match record {
                    Record::Decoded { name, .. } => Some(name.as_str()),
                    Record::Rejected { name, .. } => name.as_deref(),
                };
                let cleaned: String = name
                    .unwrap_or("Unnamed profile")
                    .chars()
                    .take(80)
                    .map(|ch| if ch.is_control() { '�' } else { ch })
                    .collect();
                format!("{}. {cleaned}", index + 1)
            })
            .collect();
        Self {
            path,
            file,
            selected: 0,
            labels,
        }
    }
}

fn read_import(path: &Path) -> Result<ImportDocument, String> {
    if path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("synapse4"))
    {
        let file =
            Synapse4File::from_bytes(&read_profile_bytes(path)?).map_err(|e| e.to_string())?;
        if file.profiles.is_empty() || file.profiles.len() > MAX_PROFILES {
            return Err("The Synapse 4 file has no profiles or exceeds the profile limit".into());
        }
        return Ok(ImportDocument::Synapse(file));
    }
    read_profile(path).map(ImportDocument::Razinux)
}
pub(crate) struct ReadJob {
    path: String,
    rx: Receiver<Result<ImportDocument, String>>,
}
impl ReadJob {
    pub fn start(path: String) -> Result<Self, String> {
        let source = path.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("razinux-profile-import".into())
            .spawn(move || {
                let _ = tx.send(read_import(Path::new(&source)));
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { rx, path })
    }
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn poll(&self) -> Option<Result<ImportDocument, String>> {
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("Profile file reader stopped".into())),
        }
    }
}
