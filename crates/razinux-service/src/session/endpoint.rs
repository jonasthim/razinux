//! Filesystem ownership and kernel peer credentials; no message supplies identity.
use nix::{
    fcntl::{Flock, FlockArg, OFlag, openat},
    sys::{
        socket::{
            AddressFamily, SockFlag, SockType, UnixAddr, connect, getsockopt, socket, sockopt,
        },
        stat::{Mode, mkdirat},
    },
    unistd::geteuid,
};
use std::{
    fs::{self, File, OpenOptions},
    io,
    os::{
        fd::AsRawFd,
        unix::{
            fs::{FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt},
            net::{UnixListener, UnixStream},
        },
    },
    path::{Component, Path, PathBuf},
};
fn denied(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Identity {
    dev: u64,
    ino: u64,
}
impl Identity {
    fn of(m: &fs::Metadata) -> Self {
        Self {
            dev: m.dev(),
            ino: m.ino(),
        }
    }
}
pub(super) struct Directory {
    file: File,
    display: PathBuf,
}
impl Directory {
    fn validate(file: &File) -> io::Result<()> {
        let m = file.metadata()?;
        if !m.is_dir() || m.uid() != geteuid().as_raw() || m.mode() & 0o777 != 0o700 {
            return Err(denied(
                "Session directory must be mode 0700 and owned by the current user",
            ));
        }
        Ok(())
    }
    pub fn open(runtime: &Path, create: bool) -> io::Result<Self> {
        if !runtime.is_absolute() {
            return Err(denied("Runtime directory must be absolute"));
        }
        let mut file = File::open("/")?;
        for part in runtime.components() {
            match part {
                Component::RootDir => {}
                Component::Normal(name) => {
                    file = File::from(openat(
                        &file,
                        name,
                        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
                        Mode::empty(),
                    )?);
                }
                _ => return Err(denied("Runtime path must not contain parent components")),
            }
        }
        Self::validate(&file)?;
        if create {
            match mkdirat(&file, "razinux", Mode::S_IRWXU) {
                Ok(()) | Err(nix::errno::Errno::EEXIST) => {}
                Err(e) => return Err(e.into()),
            }
        }
        file = File::from(openat(
            &file,
            "razinux",
            OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
            Mode::empty(),
        )?);
        Self::validate(&file)?;
        Ok(Self {
            file,
            display: runtime.join("razinux"),
        })
    }
    fn entry(&self, name: &str) -> PathBuf {
        PathBuf::from(format!("/proc/self/fd/{}", self.file.as_raw_fd())).join(name)
    }
    pub fn socket(&self) -> PathBuf {
        self.entry("session.sock")
    }
    fn socket_identity(&self) -> io::Result<Identity> {
        let m = fs::symlink_metadata(self.socket())?;
        if !m.file_type().is_socket()
            || m.uid() != geteuid().as_raw()
            || m.mode() & 0o077 != 0
            || m.nlink() != 1
        {
            return Err(denied(
                "Session socket must be a private socket owned by the current user",
            ));
        }
        Ok(Identity::of(&m))
    }
}
pub(super) fn peer(stream: &UnixStream) -> io::Result<()> {
    let credentials = getsockopt(stream, sockopt::PeerCredentials)?;
    verify_uid(credentials.uid(), geteuid().as_raw())
}
fn verify_uid(actual: u32, expected: u32) -> io::Result<()> {
    if actual != expected {
        return Err(denied("Session peer belongs to a different user"));
    }
    Ok(())
}
fn connect_socket(path: &Path) -> io::Result<UnixStream> {
    let fd = socket(
        AddressFamily::Unix,
        SockType::Stream,
        SockFlag::SOCK_CLOEXEC | SockFlag::SOCK_NONBLOCK,
        None,
    )?;
    connect(fd.as_raw_fd(), &UnixAddr::new(path)?)?;
    let stream = UnixStream::from(fd);
    stream.set_nonblocking(false)?;
    peer(&stream)?;
    Ok(stream)
}
pub(super) fn client(runtime: &Path) -> io::Result<UnixStream> {
    let directory = Directory::open(runtime, false)?;
    directory.socket_identity()?;
    connect_socket(&directory.socket())
}
pub(super) struct Endpoint {
    pub listener: UnixListener,
    directory: Directory,
    identity: Identity,
    _lock: Flock<File>,
}
impl Endpoint {
    pub fn bind(runtime: &Path) -> io::Result<Self> {
        let directory = Directory::open(runtime, true)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_CLOEXEC | nix::libc::O_NONBLOCK)
            .open(directory.entry("session.lock"))?;
        let m = lock.metadata()?;
        if !m.is_file() || m.nlink() != 1 || m.uid() != geteuid().as_raw() || m.mode() & 0o077 != 0
        {
            return Err(denied(
                "Session lock must be a private regular file with one link",
            ));
        }
        let lock = Flock::lock(lock, FlockArg::LockExclusiveNonblock)
            .map_err(|(_, e)| io::Error::from_raw_os_error(e as i32))?;
        match directory.socket_identity() {
            Ok(identity) => {
                match connect_socket(&directory.socket()) {
                    Ok(_) => {
                        return Err(io::Error::new(
                            io::ErrorKind::AddrInUse,
                            "A session listener is already active",
                        ));
                    }
                    Err(e) if e.kind() == io::ErrorKind::ConnectionRefused => {}
                    Err(e) => return Err(e),
                }
                if directory.socket_identity()? != identity {
                    return Err(denied("Session endpoint changed during recovery"));
                }
                fs::remove_file(directory.socket())?;
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let listener = UnixListener::bind(directory.socket())?;
        fs::set_permissions(directory.socket(), fs::Permissions::from_mode(0o600))?;
        let identity = directory.socket_identity()?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            listener,
            directory,
            identity,
            _lock: lock,
        })
    }
    pub fn display(&self) -> PathBuf {
        self.directory.display.join("session.sock")
    }
}
impl Drop for Endpoint {
    fn drop(&mut self) {
        if self.directory.socket_identity().ok() == Some(self.identity) {
            let _ = fs::remove_file(self.directory.socket());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_kernel_credentials_are_checked_against_the_current_uid() {
        let (a, _b) = UnixStream::pair().unwrap();
        peer(&a).unwrap();
        let credentials = getsockopt(&a, sockopt::PeerCredentials).unwrap();
        assert!(verify_uid(credentials.uid(), credentials.uid().wrapping_add(1)).is_err());
    }
}
