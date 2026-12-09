//! Only installer requests use elevation; the desktop/session remain ordinary users.
use std::{ffi::OsStr, io, path::Path, process::Command};

pub(crate) fn administrator_command(
    executable: &Path,
    image: Option<&OsStr>,
    appdir: Option<&OsStr>,
) -> io::Result<Command> {
    let own = appdir
        .map(Path::new)
        .filter(|p| p.is_absolute())
        .is_some_and(|p| {
            executable
                .parent()
                .and_then(|p| p.canonicalize().ok())
                .zip(p.join("usr/bin").canonicalize().ok())
                .is_some_and(|(a, b)| a == b)
        });
    let image = image.filter(|_| own).map(Path::new);
    let mut command = Command::new("/usr/bin/pkexec");
    if let Some(image) = image {
        if !image.is_absolute() || !image.is_file() {
            return Err(io::Error::other(
                "The original Razinux AppImage is unavailable; reopen it from its saved location",
            ));
        }
        // The system shell is elevated first. Shared/user-created runtime caches
        // must never supply an executable to the administrator process.
        command.args(["/bin/sh", "-c", "umask 077; setup=$(/usr/bin/mktemp -d /tmp/razinux-setup.XXXXXXXXXX) || exit 1; trap '/bin/rm -rf -- \"$setup\"' EXIT; trap 'exit 143' HUP INT TERM; TMPDIR=$setup; export TMPDIR; unset APPDIR NO_CLEANUP TARGET_APPIMAGE; \"$@\"", "razinux-access-installer"])
            .arg(image).args(["--appimage-extract-and-run", "--razinux-setup", "install-access"]);
    } else {
        command.args(["/usr/bin/razinux-setup", "install-access"]);
    }
    Ok(command)
}

/// Explicit installer operation. Never called by metadata inventory or the GUI.
pub fn request_access() -> io::Result<()> {
    if nix::unistd::Uid::effective().is_root() {
        return Err(io::Error::other(
            "Request access as your ordinary desktop user; use install-access only inside the administrator helper",
        ));
    }
    let command = &mut administrator_command(
        &std::env::current_exe()?,
        std::env::var_os("APPIMAGE").as_deref(),
        std::env::var_os("APPDIR").as_deref(),
    )?;
    let native = command.get_args().next() == Some(OsStr::new("/usr/bin/razinux-setup"));
    if native && !crate::system_helper_installed()? {
        return Err(io::Error::other(
            "Install a native Razinux package to establish the trusted system helper, or run the original AppImage installer",
        ));
    }
    let status = command.status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Device-access installation did not complete ({status}); rerun the installer to retry"
        )));
    }
    Ok(())
}
