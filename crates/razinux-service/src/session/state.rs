//! Private state ownership. Never repair/adopt an existing unsafe file.
use crate::workspace_repository::Repository;
use nix::{
    fcntl::{Flock, FlockArg, OFlag, openat},
    sys::stat::{Mode, mkdirat},
    unistd::geteuid,
};
use razinux_core::ipc::DirectoryIdentity;
use std::{
    fs::{self, File, OpenOptions},
    io,
    os::{
        fd::AsRawFd,
        unix::fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Component, Path, PathBuf},
};
fn denied(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}
fn identity(m: &fs::Metadata) -> DirectoryIdentity {
    DirectoryIdentity {
        device: m.dev(),
        inode: m.ino(),
    }
}
pub struct StateDirectory {
    file: File,
    path: PathBuf,
}
impl StateDirectory {
    pub fn prepare(path: &Path) -> io::Result<Self> {
        if !path.is_absolute() {
            return Err(denied("State directory must be absolute"));
        }
        let mut file = File::open("/")?;
        for part in path.components() {
            match part {
                Component::RootDir => {}
                Component::Normal(name) => {
                    match mkdirat(&file, name, Mode::S_IRWXU) {
                        Ok(()) | Err(nix::errno::Errno::EEXIST) => {}
                        Err(e) => return Err(e.into()),
                    }
                    file = File::from(openat(
                        &file,
                        name,
                        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
                        Mode::empty(),
                    )?);
                }
                _ => return Err(denied("State path must not contain parent components")),
            }
        }
        let m = file.metadata()?;
        if m.uid() != geteuid().as_raw() || m.mode() & 0o777 != 0o700 {
            return Err(denied(
                "State directory must be mode 0700 and owned by the current user",
            ));
        }
        Ok(Self {
            file,
            path: path.into(),
        })
    }
    pub fn identity(&self) -> io::Result<DirectoryIdentity> {
        Ok(identity(&self.file.metadata()?))
    }
    pub fn check(&self) -> io::Result<()> {
        let m = fs::symlink_metadata(&self.path)?;
        if !m.is_dir()
            || m.uid() != geteuid().as_raw()
            || m.mode() & 0o777 != 0o700
            || identity(&m) != self.identity()?
        {
            return Err(denied("State directory changed; reopen the workspace"));
        }
        Ok(())
    }
    fn entry(&self, name: &str) -> PathBuf {
        PathBuf::from(format!("/proc/self/fd/{}", self.file.as_raw_fd())).join(name)
    }
}
fn private_file(m: &fs::Metadata) -> io::Result<()> {
    if !m.is_file() || m.nlink() != 1 || m.uid() != geteuid().as_raw() || m.mode() & 0o077 != 0 {
        return Err(denied(
            "Workspace files must be private regular files with one link",
        ));
    }
    Ok(())
}
pub(super) struct Owner {
    directory: StateDirectory,
    database: File,
    _lock: Flock<File>,
}
impl Owner {
    pub fn open(path: &Path) -> io::Result<(Self, Repository)> {
        let directory = StateDirectory::prepare(path)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_CLOEXEC | nix::libc::O_NONBLOCK)
            .open(directory.entry("workspace-owner.lock"))?;
        private_file(&lock.metadata()?)?;
        let lock = Flock::lock(lock, FlockArg::LockExclusiveNonblock)
            .map_err(|(_, e)| io::Error::from_raw_os_error(e as i32))?;
        let path = path.join("workspace.sqlite3");
        match fs::symlink_metadata(&path) {
            Ok(m) => private_file(&m)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        directory.check()?;
        let repository = Repository::open(&path).map_err(io::Error::other)?;
        let database = OpenOptions::new()
            .read(true)
            .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_CLOEXEC | nix::libc::O_NONBLOCK)
            .open(path)?;
        private_file(&database.metadata()?)?;
        let owner = Self {
            directory,
            database,
            _lock: lock,
        };
        owner.check()?;
        Ok((owner, repository))
    }
    pub fn identity(&self) -> io::Result<DirectoryIdentity> {
        self.directory.identity()
    }
    pub fn check(&self) -> io::Result<()> {
        self.directory.check()?;
        let m = fs::symlink_metadata(self.directory.path.join("workspace.sqlite3"))?;
        private_file(&m)?;
        if identity(&m) != identity(&self.database.metadata()?) {
            return Err(denied("Workspace file changed; reopen the workspace"));
        }
        Ok(())
    }
}
pub fn default_directory() -> io::Result<PathBuf> {
    if let Some(path) = std::env::var_os("XDG_STATE_HOME") {
        let path = PathBuf::from(path);
        if path.is_absolute() {
            return Ok(path.join("razinux"));
        }
        return Err(denied("XDG_STATE_HOME must be absolute"));
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| denied("A user state directory is unavailable"))?;
    Ok(home.join(".local/state/razinux"))
}
