#![forbid(unsafe_code)]
//! Installer-only device-access integration. No device opens or protocol reports.
mod authentication;
mod input_access;
pub use authentication::request_access;
use nix::{
    errno::Errno,
    fcntl::{OFlag, RenameFlags, open, openat, renameat2},
    sys::stat::{FileStat, Mode, SFlag, fchmod, fstat, mkdirat},
    unistd::{Uid, UnlinkatFlags, fsync, unlinkat},
};
use std::{
    fs::File,
    io::{self, Read, Write},
    os::{fd::OwnedFd, unix::ffi::OsStrExt},
    path::{Component, Path},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
const RULE: &[u8] = include_bytes!("../../../packaging/70-razinux.rules");
const NAME: &str = "70-razinux.rules";
const SYSTEM: &str = "etc/udev/rules.d";
const VENDOR: &str = "usr/lib/udev/rules.d";
// Exact Razinux-owned historical payloads, never general udev expression matching.
const LEGACY_ENV: &[u8] = b"# Allow the active local seat user to access USB Razer HID interfaces.\n# Applied before systemd's seat-late uaccess rule; no world-writable device nodes.\nSUBSYSTEM==\"hidraw\", ENV{ID_BUS}==\"usb\", ENV{ID_VENDOR_ID}==\"1532\", TAG+=\"uaccess\"\n";
const LEGACY_HIDRAW: &[u8] = b"# Allow the active local seat user to access USB Razer HID interfaces.\n# Applied before systemd's seat-late uaccess rule; no world-writable device nodes.\nSUBSYSTEM==\"hidraw\", SUBSYSTEMS==\"usb\", ATTRS{idVendor}==\"1532\", TAG+=\"uaccess\"\n";
const BACKUP_NAME: &str = "70-razinux.rules.razinux-backup";
static NEXT: AtomicU64 = AtomicU64::new(0);
#[derive(Debug, PartialEq, Eq)]
pub enum InstallOutcome {
    Installed,
    Unchanged,
}
fn invalid(message: &str) -> io::Error {
    io::Error::other(message)
}
fn root_fd() -> io::Result<OwnedFd> {
    Ok(open(
        Path::new("/"),
        OFlag::O_DIRECTORY | OFlag::O_CLOEXEC,
        Mode::empty(),
    )?)
}
fn directory(base: &OwnedFd, path: &Path, create: bool, secure: bool) -> io::Result<OwnedFd> {
    let mut current = base.try_clone()?;
    for component in path.components() {
        let Component::Normal(name) = component else {
            return Err(invalid(
                "installer path must contain only normal components",
            ));
        };
        let flags = OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC;
        current = match openat(&current, Path::new(name), flags, Mode::empty()) {
            Ok(fd) => fd,
            Err(Errno::ENOENT) if create => {
                let created =
                    match mkdirat(&current, Path::new(name), Mode::from_bits_truncate(0o755)) {
                        Ok(()) => true,
                        Err(Errno::EEXIST) => false,
                        Err(error) => return Err(error.into()),
                    };
                let fd = openat(&current, Path::new(name), flags, Mode::empty())?;
                if created {
                    fchmod(&fd, Mode::from_bits_truncate(0o755))?;
                }
                fd
            }
            Err(error) => return Err(error.into()),
        };
        if secure {
            let stat = fstat(&current)?;
            if stat.st_uid != 0 || stat.st_mode & 0o022 != 0 {
                return Err(invalid(
                    "system policy directory must be root-owned and not group/world writable",
                ));
            }
        }
    }
    Ok(current)
}
struct Policy {
    _file: File,
    stat: FileStat,
    bytes: Vec<u8>,
}
fn read_policy(parent: &OwnedFd, name: &str, secure: bool) -> io::Result<Option<Policy>> {
    let fd = match openat(
        parent,
        name,
        OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
        Mode::empty(),
    ) {
        Ok(fd) => fd,
        Err(Errno::ENOENT) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let stat = fstat(&fd)?;
    if SFlag::from_bits_truncate(stat.st_mode) != SFlag::S_IFREG
        || stat.st_nlink != 1
        || stat.st_mode & 0o7777 != 0o644
        || (secure && stat.st_uid != 0)
    {
        return Err(invalid(
            "existing access policy has unsafe type, ownership or permissions; preserving it",
        ));
    }
    let mut bytes = Vec::new();
    let mut file = File::from(fd);
    (&mut file)
        .take((RULE.len() + 1) as u64)
        .read_to_end(&mut bytes)?;
    Ok(Some(Policy {
        _file: file,
        stat,
        bytes,
    }))
}
fn existing(parent: &OwnedFd, secure: bool) -> io::Result<bool> {
    match read_policy(parent, NAME, secure)? {
        None => Ok(false),
        Some(policy) if policy.bytes == RULE => Ok(true),
        Some(_) => Err(invalid(
            "existing access policy differs; preserving administrator override",
        )),
    }
}
fn install(parent: &OwnedFd, secure: bool) -> io::Result<InstallOutcome> {
    if existing(parent, secure)? {
        return Ok(InstallOutcome::Unchanged);
    }
    let temporary = format!(
        ".razinux-rule-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let fd = openat(
        parent,
        temporary.as_str(),
        OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::from_bits_truncate(0o644),
    )?;
    let result = (|| {
        fchmod(&fd, Mode::from_bits_truncate(0o644))?;
        let mut file = File::from(fd);
        file.write_all(RULE)?;
        file.sync_all()?;
        // Never replace a rule created concurrently, including a symlink.
        renameat2(
            parent,
            temporary.as_str(),
            parent,
            NAME,
            RenameFlags::RENAME_NOREPLACE,
        )?;
        fsync(parent)?;
        Ok(InstallOutcome::Installed)
    })();
    let _ = unlinkat(parent, temporary.as_str(), UnlinkatFlags::NoRemoveDir);
    result
}
/// Package payload generation only. Never reloads udev or accepts the live root.
pub fn stage_access(root: &Path) -> io::Result<InstallOutcome> {
    if !root.is_absolute()
        || root == Path::new("/")
        || root
            .as_os_str()
            .as_bytes()
            .split(|b| *b == b'/')
            .any(|p| p == b"." || p == b"..")
    {
        return Err(invalid(
            "staging requires an absolute, normal path other than /",
        ));
    }
    let base = directory(
        &root_fd()?,
        root.strip_prefix("/").map_err(io::Error::other)?,
        false,
        false,
    )?;
    let stat = fstat(&base)?;
    if stat.st_uid != Uid::effective().as_raw() || stat.st_mode & 0o022 != 0 {
        return Err(invalid(
            "staging root must be owned by this user and not group/world writable",
        ));
    }
    let parent = directory(&base, Path::new(VENDOR), true, false)?;
    install(&parent, false)
}
fn policy_at(root: &OwnedFd, secure: bool) -> io::Result<bool> {
    policy_in(root, secure, true)
}
fn policy_in(root: &OwnedFd, secure: bool, include_system: bool) -> io::Result<bool> {
    for path in [
        SYSTEM,
        "run/udev/rules.d",
        "usr/local/lib/udev/rules.d",
        VENDOR,
    ] {
        if path == SYSTEM && !include_system {
            continue;
        }
        let parent = match directory(root, Path::new(path), false, secure) {
            Ok(parent) => parent,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if existing(&parent, secure)? {
            return Ok(true);
        }
    }
    Ok(false)
}
/// Reuse our exact safe installed rule; arbitrary udev expressions are not guessed at.
pub fn access_installed() -> io::Result<bool> {
    policy_at(&root_fd()?, true)
}
/// Report whether the fixed native-package helper is root controlled.
pub fn system_helper_installed() -> io::Result<bool> {
    let parent = directory(&root_fd()?, Path::new("usr/bin"), false, true)?;
    let fd = match openat(
        &parent,
        "razinux-setup",
        OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
        Mode::empty(),
    ) {
        Ok(fd) => fd,
        Err(Errno::ENOENT) => return Ok(false),
        Err(error) => return Err(error.into()),
    };
    let stat = fstat(&fd)?;
    Ok(stat.st_uid == 0
        && stat.st_mode & 0o022 == 0
        && stat.st_mode & 0o111 != 0
        && SFlag::from_bits_truncate(stat.st_mode) == SFlag::S_IFREG)
}
/// Generate a launcher for exactly this portable installation. Reserved path characters
/// are refused rather than generating an ambiguous desktop Exec command.
pub fn desktop_entry(prefix: &Path) -> io::Result<String> {
    let path = prefix
        .to_str()
        .ok_or_else(|| invalid("desktop prefix must be UTF-8"))?;
    if !prefix.is_absolute()
        || path
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | '"' | '`' | '$' | '%'))
    {
        return Err(invalid(
            "desktop prefix must be absolute and contain no control or Exec escape characters",
        ));
    }
    Ok(include_str!("../../../packaging/razinux.desktop").replace(
        "Exec=razinux-gui",
        &format!("Exec=\"{}/bin/razinux-gui\"", path.trim_end_matches('/')),
    ))
}
/// Only elevated entry point: fixed policy, fixed directories, fixed udev commands.
pub fn install_access() -> io::Result<InstallOutcome> {
    if !Uid::effective().is_root() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "administrator authentication is required for device-access installation",
        ));
    }
    let outcome = install_access_at(&root_fd()?, true)?;
    refresh_access()?;
    Ok(outcome)
}
fn install_access_at(root: &OwnedFd, secure: bool) -> io::Result<InstallOutcome> {
    let parent = match directory(root, Path::new(SYSTEM), false, secure) {
        Ok(parent) => Some(parent),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    let policy = parent
        .as_ref()
        .map(|parent| read_policy(parent, NAME, secure))
        .transpose()?
        .flatten();
    if let Some(policy) = &policy {
        if policy.bytes == RULE {
            return Ok(InstallOutcome::Unchanged);
        }
        if policy.bytes != LEGACY_ENV && policy.bytes != LEGACY_HIDRAW {
            return Err(invalid(
                "existing access policy differs; preserving administrator override",
            ));
        }
    }
    // A lower-priority mask/custom rule must not become active after retirement.
    let packaged = policy_in(root, secure, false)?;
    if let Some(policy) = policy {
        let parent = parent.as_ref().expect("policy requires an open parent");
        let backup = archive_policy(parent, &policy, secure)?;
        if secure {
            eprintln!("Razinux: archived previous device-access policy to /{SYSTEM}/{backup}");
        }
        if !packaged {
            install(parent, secure)?;
        }
        return Ok(InstallOutcome::Installed);
    }
    if packaged {
        return Ok(InstallOutcome::Unchanged);
    }
    let parent = directory(root, Path::new(SYSTEM), true, secure)?;
    install(&parent, secure)
}
fn same_policy(left: &Policy, right: &Policy) -> bool {
    left.stat.st_dev == right.stat.st_dev
        && left.stat.st_ino == right.stat.st_ino
        && left.stat.st_uid == right.stat.st_uid
        && left.stat.st_mode == right.stat.st_mode
        && left.bytes == right.bytes
}
fn archive_policy(parent: &OwnedFd, expected: &Policy, secure: bool) -> io::Result<String> {
    let current = read_policy(parent, NAME, secure)?
        .ok_or_else(|| invalid("access policy changed during setup; retry installation"))?;
    if !same_policy(expected, &current) {
        return Err(invalid("access policy changed during setup; preserving it"));
    }
    for suffix in 0..128 {
        let backup = if suffix == 0 {
            BACKUP_NAME.to_owned()
        } else {
            format!("{BACKUP_NAME}.{suffix}")
        };
        match renameat2(
            parent,
            NAME,
            parent,
            backup.as_str(),
            RenameFlags::RENAME_NOREPLACE,
        ) {
            Ok(()) => {
                let archived = read_policy(parent, &backup, secure);
                if !matches!(&archived, Ok(Some(policy)) if same_policy(expected, policy)) {
                    // A concurrent privileged writer changed the entry. Restore it only
                    // if the original name is still absent; never replace another entry.
                    let _ = renameat2(
                        parent,
                        backup.as_str(),
                        parent,
                        NAME,
                        RenameFlags::RENAME_NOREPLACE,
                    );
                    fsync(parent)?;
                    return Err(invalid(
                        "access policy changed while archiving; installation stopped",
                    ));
                }
                fsync(parent)?;
                return Ok(backup);
            }
            Err(Errno::EEXIST | Errno::ENOTEMPTY) => continue,
            Err(error) => return Err(error.into()),
        }
    }
    Err(invalid(
        "access policy backup names are occupied; preserving existing policy",
    ))
}
fn usb_parents(root: &Path) -> io::Result<Vec<std::path::PathBuf>> {
    let mut parents = Vec::new();
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        match std::fs::read_to_string(entry.path().join("idVendor")) {
            Ok(vendor) if vendor.trim() == "1532" => parents.push(entry.path()),
            Ok(_) => (),
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(error),
        }
    }
    parents.sort();
    Ok(parents)
}
fn udev_live(control: &Path) -> io::Result<bool> {
    use std::os::unix::fs::FileTypeExt;
    match std::fs::symlink_metadata(control) {
        Ok(metadata) if metadata.file_type().is_socket() => Ok(true),
        Ok(metadata) if metadata.file_type().is_symlink() => {
            // systemd-udevd-varlink.socket provides this exact native alias.
            // Do not follow custom redirects or a second link at the endpoint.
            let target = std::fs::read_link(control)?;
            let endpoint = control.with_file_name("io.systemd.Udev");
            if target.as_os_str() != endpoint.as_os_str() && target.as_os_str() != "io.systemd.Udev"
            {
                return Err(invalid(
                    "udev control alias has an unexpected target; preserving it",
                ));
            }
            if !std::fs::symlink_metadata(endpoint)?.file_type().is_socket() {
                return Err(invalid(
                    "udev control alias endpoint is not a socket; preserving it",
                ));
            }
            Ok(true)
        }
        Ok(_) => Err(invalid(
            "udev control node is not a socket; preserve it and repair system activation",
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}
fn refresh_access() -> io::Result<()> {
    if !udev_live(Path::new("/run/udev/control"))? {
        eprintln!(
            "Razinux: device-access policy is present; activation deferred until a live desktop session. Rerun installer access setup there."
        );
        return Ok(());
    }
    fn run(args: &[std::ffi::OsString]) -> io::Result<()> {
        let status = Command::new("/usr/bin/udevadm")
            .args(args)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("LANG", "C")
            .status()?;
        if !status.success() {
            return Err(invalid(&format!(
                "device-access policy is present but udev refresh failed ({status}); retry installer access setup"
            )));
        }
        Ok(())
    }
    run(&["control".into(), "--reload".into()])?;
    for parent in usb_parents(Path::new("/sys/bus/usb/devices"))? {
        let mut selector = std::ffi::OsString::from("--parent-match=");
        selector.push(parent);
        run(&[
            "trigger".into(),
            "--action=change".into(),
            "--subsystem-match=hidraw".into(),
            selector,
        ])?;
    }
    input_access::refresh(
        Path::new("/sys/class/input"),
        Path::new("/sys/devices"),
        &mut run,
    )?;
    run(&["settle".into(), "--timeout=10".into()])
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};
    #[test]
    fn portable_access_request_streams_the_running_helper_without_a_native_installation() {
        use std::ffi::OsStr;
        let (command, _) =
            crate::authentication::administrator_command(Path::new("/usr/bin/pkexec")).unwrap();
        assert_eq!(command.get_program(), OsStr::new("/usr/bin/pkexec"));
        assert_eq!(command.get_args().next(), Some(OsStr::new("/bin/sh")));
    }
    #[test]
    fn elevation_stream_is_bound_to_the_running_helper_not_a_mutable_image_filename() {
        use std::{os::unix::fs::PermissionsExt, process::Stdio};
        let root = std::env::temp_dir().join(format!("rz-helper-identity-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let fake = root.join("inert-authenticator");
        fs::write(
            &fake,
            "#!/bin/sh\n[ -p /dev/stdin ] || exit 17\n/usr/bin/cat > \"$CAPTURED_HELPER\"\n",
        )
        .unwrap();
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o700)).unwrap();
        let (mut command, helper) = crate::authentication::administrator_command(&fake).unwrap();
        let digest = command
            .get_args()
            .last()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let captured = root.join("captured-helper");
        command
            .env("CAPTURED_HELPER", &captured)
            .stdout(Stdio::null());
        crate::authentication::run_administrator(command, helper).unwrap();
        assert_eq!(
            fs::read(&captured).unwrap(),
            fs::read("/proc/self/exe").unwrap()
        );
        let actual = std::process::Command::new("/usr/bin/sha256sum")
            .arg(&captured)
            .output()
            .unwrap();
        assert!(actual.status.success());
        assert_eq!(&actual.stdout[..64], digest.as_bytes());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn offline_activation_is_distinct_from_a_live_socket_or_an_unsafe_control_node() {
        use std::os::unix::net::UnixListener;
        let root =
            std::env::temp_dir().join(format!("rz-activation-socket-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let control = root.join("control");
        assert!(!udev_live(&control).unwrap());
        let socket = UnixListener::bind(&control).unwrap();
        assert!(udev_live(&control).unwrap());
        drop(socket);
        fs::remove_file(&control).unwrap();
        fs::write(&control, "unexpected mask").unwrap();
        assert!(udev_live(&control).is_err());
        fs::remove_file(&control).unwrap();
        symlink(root.join("missing"), &control).unwrap();
        assert!(udev_live(&control).is_err());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn access_authentication_stages_privately_and_invokes_only_fixed_install_access() {
        use std::ffi::OsStr;
        let (command, _) =
            crate::authentication::administrator_command(Path::new("/usr/bin/pkexec")).unwrap();
        assert_eq!(command.get_program(), OsStr::new("/usr/bin/pkexec"));
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args[0], OsStr::new("/bin/sh"));
        let script = args[2].to_str().unwrap();
        assert!(
            script.contains("umask 077")
                && script.contains("/usr/bin/mktemp -d /tmp/razinux-setup.")
        );
        assert!(script.contains("unset APPDIR NO_CLEANUP TARGET_APPIMAGE"));
        assert!(script.contains("trap") && script.contains("/bin/rm -rf"));
        assert!(script.contains("/usr/bin/cat > \"$setup/helper\""));
        assert!(script.contains("/usr/bin/sha256sum --check --status"));
        assert!(script.contains("\"$setup/helper\" install-access"));
        assert!(!script.contains("$setup/image"));
        assert_eq!(args.len(), 5);
        assert!(
            args[4].to_str().unwrap().len() == 64
                && args[4]
                    .to_str()
                    .unwrap()
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit())
        );
    }
    #[test]
    fn refresh_selects_usb_parents_by_sysfs_vendor_without_event_properties() {
        let path = std::env::temp_dir().join(format!("razinux-usb-parents-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        for (name, vendor) in [("1-2", "1532\n"), ("1-3", "046d\n"), ("2-1", "1532\n")] {
            fs::create_dir(path.join(name)).unwrap();
            fs::write(path.join(name).join("idVendor"), vendor).unwrap();
        }
        fs::create_dir(path.join("1-2:1.0")).unwrap();
        assert_eq!(
            usb_parents(&path).unwrap(),
            [path.join("1-2"), path.join("2-1")]
        );
        fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn higher_priority_runtime_and_local_overrides_are_preserved() {
        let path =
            std::env::temp_dir().join(format!("razinux-policy-precedence-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        stage_access(&path).unwrap();
        let root = directory(
            &root_fd().unwrap(),
            path.strip_prefix("/").unwrap(),
            false,
            false,
        )
        .unwrap();
        assert!(policy_at(&root, false).unwrap());
        let runtime = path.join("run/udev/rules.d");
        fs::create_dir_all(&runtime).unwrap();
        symlink("/dev/null", runtime.join(NAME)).unwrap();
        assert!(policy_at(&root, false).is_err());
        fs::remove_file(runtime.join(NAME)).unwrap();
        let local = path.join("usr/local/lib/udev/rules.d");
        fs::create_dir_all(&local).unwrap();
        fs::write(local.join(NAME), "# administrator override").unwrap();
        assert!(policy_at(&root, false).is_err());
        assert_eq!(
            fs::read_to_string(local.join(NAME)).unwrap(),
            "# administrator override"
        );
        fs::remove_dir_all(path).unwrap();
    }
}
#[cfg(test)]
#[path = "policy_tests.rs"]
mod policy_tests;
