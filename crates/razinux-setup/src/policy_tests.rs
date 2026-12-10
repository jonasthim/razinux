use super::*;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
};

// Exact released/manual payloads, intentionally independent from the implementation.
const ENV_LEGACY: &[u8] = b"# Allow the active local seat user to access USB Razer HID interfaces.\n# Applied before systemd's seat-late uaccess rule; no world-writable device nodes.\nSUBSYSTEM==\"hidraw\", ENV{ID_BUS}==\"usb\", ENV{ID_VENDOR_ID}==\"1532\", TAG+=\"uaccess\"\n";
const HIDRAW_LEGACY: &[u8] = b"# Allow the active local seat user to access USB Razer HID interfaces.\n# Applied before systemd's seat-late uaccess rule; no world-writable device nodes.\nSUBSYSTEM==\"hidraw\", SUBSYSTEMS==\"usb\", ATTRS{idVendor}==\"1532\", TAG+=\"uaccess\"\n";
const BACKUP: &str = "70-razinux.rules.razinux-backup";
struct Fixture {
    path: PathBuf,
    root: OwnedFd,
}
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "rz-policy-upgrade-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let root = directory(
            &root_fd().unwrap(),
            path.strip_prefix("/").unwrap(),
            false,
            false,
        )
        .unwrap();
        Self { path, root }
    }
    fn put(&self, directory: &str, bytes: &[u8]) -> PathBuf {
        let parent = self.path.join(directory);
        fs::create_dir_all(&parent).unwrap();
        let path = parent.join(NAME);
        fs::write(&path, bytes).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        path
    }
    fn system(&self) -> PathBuf {
        self.path.join(SYSTEM)
    }
    fn upgrade(&self) -> io::Result<InstallOutcome> {
        install_access_at(&self.root, false)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.path).unwrap();
    }
}

#[test]
fn exact_env_legacy_is_archived_before_reusing_packaged_policy_and_retry_is_idempotent() {
    let t = Fixture::new();
    let old = t.put(SYSTEM, ENV_LEGACY);
    let vendor = t.put(VENDOR, RULE);
    assert!(policy_at(&t.root, false).is_err()); // check-access must not retire anything.
    assert_eq!(fs::read(&old).unwrap(), ENV_LEGACY);
    assert_eq!(t.upgrade().unwrap(), InstallOutcome::Installed);
    assert!(!old.exists());
    assert_eq!(fs::read(t.system().join(BACKUP)).unwrap(), ENV_LEGACY);
    assert_eq!(fs::read(vendor).unwrap(), RULE);
    assert!(policy_at(&t.root, false).unwrap());
    assert_eq!(t.upgrade().unwrap(), InstallOutcome::Unchanged);
    assert_eq!(fs::read_dir(t.system()).unwrap().count(), 1);
}
#[test]
fn exact_hidraw_legacy_is_archived_and_current_policy_installed_when_no_package_is_present() {
    let t = Fixture::new();
    let old = t.put(SYSTEM, HIDRAW_LEGACY);
    assert_eq!(t.upgrade().unwrap(), InstallOutcome::Installed);
    assert_eq!(fs::read(&old).unwrap(), RULE);
    assert_eq!(fs::read(t.system().join(BACKUP)).unwrap(), HIDRAW_LEGACY);
    assert_eq!(t.upgrade().unwrap(), InstallOutcome::Unchanged);
}
#[test]
fn backup_collisions_preserve_every_existing_entry_including_a_symlink() {
    let t = Fixture::new();
    t.put(SYSTEM, ENV_LEGACY);
    t.put(VENDOR, RULE);
    fs::write(t.system().join(BACKUP), b"prior administrator backup").unwrap();
    let outside = t.path.join("sentinel");
    fs::write(&outside, b"untouched").unwrap();
    symlink(&outside, t.system().join(format!("{BACKUP}.1"))).unwrap();
    assert_eq!(t.upgrade().unwrap(), InstallOutcome::Installed);
    assert_eq!(
        fs::read(t.system().join(format!("{BACKUP}.2"))).unwrap(),
        ENV_LEGACY
    );
    assert_eq!(
        fs::read(t.system().join(BACKUP)).unwrap(),
        b"prior administrator backup"
    );
    assert!(
        fs::symlink_metadata(t.system().join(format!("{BACKUP}.1")))
            .unwrap()
            .is_symlink()
    );
    assert_eq!(fs::read(outside).unwrap(), b"untouched");
}
#[test]
fn custom_or_edited_legacy_and_masks_are_never_retired() {
    let mut edited = ENV_LEGACY.to_vec();
    edited.extend_from_slice(b"# administrator addition\n");
    for bytes in [
        b"# custom policy\n".as_slice(),
        edited.as_slice(),
        &ENV_LEGACY[..ENV_LEGACY.len() - 1],
    ] {
        let t = Fixture::new();
        let old = t.put(SYSTEM, bytes);
        t.put(VENDOR, RULE);
        assert!(t.upgrade().is_err());
        assert_eq!(fs::read(old).unwrap(), bytes);
        assert_eq!(fs::read_dir(t.system()).unwrap().count(), 1);
    }
    let t = Fixture::new();
    t.put(VENDOR, RULE);
    fs::create_dir_all(t.system()).unwrap();
    symlink("/dev/null", t.system().join(NAME)).unwrap();
    assert!(t.upgrade().is_err());
    assert!(
        fs::symlink_metadata(t.system().join(NAME))
            .unwrap()
            .is_symlink()
    );
}
#[test]
fn unsafe_legacy_mode_or_hardlink_is_preserved() {
    for mode in [0o600, 0o666, 0o4644] {
        let t = Fixture::new();
        let old = t.put(SYSTEM, ENV_LEGACY);
        t.put(VENDOR, RULE);
        fs::set_permissions(&old, fs::Permissions::from_mode(mode)).unwrap();
        assert!(t.upgrade().is_err());
        assert_eq!(fs::read(old).unwrap(), ENV_LEGACY);
        assert_eq!(fs::read_dir(t.system()).unwrap().count(), 1);
    }
    let t = Fixture::new();
    let old = t.put(SYSTEM, ENV_LEGACY);
    t.put(VENDOR, RULE);
    fs::hard_link(&old, t.path.join("other-link")).unwrap();
    assert!(t.upgrade().is_err());
    assert_eq!(fs::read(old).unwrap(), ENV_LEGACY);
}
#[test]
fn live_policy_validation_refuses_unprivileged_owned_legacy_without_mutation() {
    assert!(
        !Uid::effective().is_root(),
        "fixtures must never run as root"
    );
    let t = Fixture::new();
    let old = t.put(SYSTEM, ENV_LEGACY);
    let parent = directory(&t.root, Path::new(SYSTEM), false, false).unwrap();
    assert!(
        existing(&parent, true)
            .unwrap_err()
            .to_string()
            .contains("ownership")
    );
    assert_eq!(fs::read(old).unwrap(), ENV_LEGACY);
}
#[test]
fn lower_priority_unknown_overrides_are_preflighted_before_retiring_legacy() {
    for directory in ["run/udev/rules.d", "usr/local/lib/udev/rules.d"] {
        let t = Fixture::new();
        let old = t.put(SYSTEM, ENV_LEGACY);
        let custom = t.put(directory, b"# custom\n");
        t.put(VENDOR, RULE);
        assert!(t.upgrade().is_err());
        assert_eq!(fs::read(old).unwrap(), ENV_LEGACY);
        assert_eq!(fs::read(custom).unwrap(), b"# custom\n");
        assert_eq!(fs::read_dir(t.system()).unwrap().count(), 1);
    }
}
#[test]
fn interrupted_retirement_with_archive_only_can_retry_without_duplicate_backup() {
    let t = Fixture::new();
    t.put(VENDOR, RULE);
    fs::create_dir_all(t.system()).unwrap();
    fs::write(t.system().join(BACKUP), ENV_LEGACY).unwrap();
    assert_eq!(t.upgrade().unwrap(), InstallOutcome::Unchanged);
    assert_eq!(fs::read(t.system().join(BACKUP)).unwrap(), ENV_LEGACY);
    assert_eq!(fs::read_dir(t.system()).unwrap().count(), 1);
}

#[test]
fn occupied_backup_namespace_fails_without_retiring_or_overwriting_anything() {
    let t = Fixture::new();
    let old = t.put(SYSTEM, ENV_LEGACY);
    t.put(VENDOR, RULE);
    for suffix in 0..128 {
        let name = if suffix == 0 {
            BACKUP.to_owned()
        } else {
            format!("{BACKUP}.{suffix}")
        };
        fs::write(t.system().join(name), b"retain").unwrap();
    }
    assert!(
        t.upgrade()
            .unwrap_err()
            .to_string()
            .contains("backup names are occupied")
    );
    assert_eq!(fs::read(old).unwrap(), ENV_LEGACY);
    assert_eq!(fs::read_dir(t.system()).unwrap().count(), 129);
    for entry in fs::read_dir(t.system()).unwrap() {
        let path = entry.unwrap().path();
        if path.file_name().unwrap() != NAME {
            assert_eq!(fs::read(path).unwrap(), b"retain");
        }
    }
}
#[test]
fn current_etc_policy_is_idempotent_and_never_archived() {
    let t = Fixture::new();
    let current = t.put(SYSTEM, RULE);
    assert_eq!(t.upgrade().unwrap(), InstallOutcome::Unchanged);
    assert_eq!(fs::read(current).unwrap(), RULE);
    assert_eq!(fs::read_dir(t.system()).unwrap().count(), 1);
}
#[test]
fn stale_observed_inode_cannot_archive_a_replacement_custom_policy() {
    let t = Fixture::new();
    let old = t.put(SYSTEM, ENV_LEGACY);
    let parent = directory(&t.root, Path::new(SYSTEM), false, false).unwrap();
    let observed = read_policy(&parent, NAME, false).unwrap().unwrap();
    fs::remove_file(&old).unwrap();
    fs::write(&old, b"# replacement administrator override\n").unwrap();
    assert!(archive_policy(&parent, &observed, false).is_err());
    assert_eq!(
        fs::read(old).unwrap(),
        b"# replacement administrator override\n"
    );
    assert_eq!(fs::read_dir(t.system()).unwrap().count(), 1);
}

#[test]
fn activation_accepts_absolute_and_relative_native_udev_socket_aliases() {
    use std::os::unix::net::UnixListener;
    for relative in [false, true] {
        let t = Fixture::new();
        let endpoint = t.path.join("io.systemd.Udev");
        let socket = UnixListener::bind(&endpoint).unwrap();
        let control = t.path.join("control");
        let target = if relative {
            Path::new("io.systemd.Udev")
        } else {
            endpoint.as_path()
        };
        symlink(target, &control).unwrap();
        assert!(udev_live(&control).unwrap(), "relative={relative}");
        drop(socket);
    }
}
#[test]
fn activation_alias_rejects_broken_masked_and_indirect_native_endpoints() {
    use std::os::unix::net::UnixListener;
    let t = Fixture::new();
    let endpoint = t.path.join("io.systemd.Udev");
    let control = t.path.join("control");
    symlink("io.systemd.Udev", &control).unwrap();
    assert!(udev_live(&control).is_err()); // Broken alias is not an offline absence.
    fs::write(&endpoint, b"mask").unwrap();
    assert!(udev_live(&control).is_err());
    fs::remove_file(&endpoint).unwrap();
    let other = t.path.join("other-socket");
    let socket = UnixListener::bind(&other).unwrap();
    symlink(&other, &endpoint).unwrap();
    assert!(udev_live(&control).is_err()); // The endpoint itself must be a socket.
    drop(socket);
}
#[test]
fn activation_rejects_custom_alias_targets_even_when_they_are_sockets() {
    use std::os::unix::net::UnixListener;
    let t = Fixture::new();
    let endpoint = t.path.join("io.systemd.Udev");
    let socket = UnixListener::bind(&endpoint).unwrap();
    let control = t.path.join("control");
    for target in [
        t.path.join("custom-socket"),
        PathBuf::from("./io.systemd.Udev"),
        PathBuf::from("/dev/null"),
    ] {
        if target.ends_with("custom-socket") {
            fs::hard_link(&endpoint, &target).unwrap();
        }
        symlink(&target, &control).unwrap();
        assert!(udev_live(&control).is_err());
        fs::remove_file(&control).unwrap();
    }
    drop(socket);
}
