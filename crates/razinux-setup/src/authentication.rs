//! Only installer requests use elevation; the desktop/session remain ordinary users.
use std::{
    fs::File,
    io::{self, Seek},
    path::Path,
    process::{Command, Stdio},
};

/// Pin the kernel's running helper inode for every installation format.
/// Neither a user-prefix pathname nor AppImage environment variables select
/// an executable to reopen after authentication.
pub(crate) fn administrator_command(authenticator: &Path) -> io::Result<Command> {
    let mut helper = File::open("/proc/self/exe")?;
    let metadata = helper.metadata()?;
    if !metadata.is_file() || metadata.len() > 32 * 1024 * 1024 {
        return Err(io::Error::other(
            "Running setup helper exceeds the installer size limit",
        ));
    }
    let hashed = Command::new("/usr/bin/sha256sum")
        .stdin(Stdio::from(helper.try_clone()?))
        .output()?;
    let digest = hashed.stdout.get(..64).filter(|s| {
        s.iter()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
    });
    let digest = if hashed.status.success() {
        digest
    } else {
        None
    }
    .ok_or_else(|| {
        io::Error::other("Cannot verify the running setup helper before authentication")
    })?;
    let digest = std::str::from_utf8(digest).map_err(io::Error::other)?;
    helper.rewind()?;
    let mut command = Command::new(authenticator);
    command
        .args([
            "/bin/sh",
            "-c",
            include_str!("../../../packaging/appimage/install-access.sh"),
            "razinux-access-installer",
        ])
        .arg(digest)
        .stdin(Stdio::from(helper));
    Ok(command)
}

/// Explicit installer operation. Never called by metadata inventory or the GUI.
pub fn request_access() -> io::Result<()> {
    if nix::unistd::Uid::effective().is_root() {
        return Err(io::Error::other(
            "Request access as your ordinary desktop user; use install-access only inside the administrator helper",
        ));
    }
    let command = &mut administrator_command(Path::new("/usr/bin/pkexec"))?;
    let status = command.status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Device-access installation did not complete ({status}); rerun the installer to retry"
        )));
    }
    Ok(())
}
