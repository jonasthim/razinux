use razinux_setup::{InstallOutcome, stage_access};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "razinux-setup-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn rule(&self) -> PathBuf {
        self.0.join("usr/lib/udev/rules.d/70-razinux.rules")
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
// Catches a missing payload, permissions inherited from umask, or non-idempotent installation.
#[test]
fn stages_vendor_policy_with_readable_mode_and_reuses_it() {
    let t = Temp::new();
    assert_eq!(stage_access(&t.0).unwrap(), InstallOutcome::Installed);
    let contents = fs::read_to_string(t.rule()).unwrap();
    assert!(contents.contains("ATTRS{idVendor}==\"1532\""));
    assert!(contents.contains("TAG+=\"uaccess\""));
    assert!(!contents.contains("ID_MODEL_ID"));
    assert_eq!(
        fs::metadata(t.rule()).unwrap().permissions().mode() & 0o7777,
        0o644
    );
    assert_eq!(stage_access(&t.0).unwrap(), InstallOutcome::Unchanged);
}
// Catches following a substituted directory or destination symlink outside the staging root.
#[test]
fn rejects_symlink_parent_and_target_without_touching_external_files() {
    let t = Temp::new();
    let outside = Temp::new();
    symlink(&outside.0, t.0.join("usr")).unwrap();
    assert!(stage_access(&t.0).is_err());
    assert_eq!(fs::read_dir(&outside.0).unwrap().count(), 0);
    fs::remove_file(t.0.join("usr")).unwrap();
    fs::create_dir_all(t.rule().parent().unwrap()).unwrap();
    let sentinel = outside.0.join("sentinel");
    fs::write(&sentinel, "keep").unwrap();
    symlink(&sentinel, t.rule()).unwrap();
    assert!(stage_access(&t.0).is_err());
    assert_eq!(fs::read_to_string(sentinel).unwrap(), "keep");
}
// Catches overwriting administrator policy, or accepting writable policy as adequate.
#[test]
fn preserves_conflicting_rules_and_rejects_unsafe_file_mode() {
    let t = Temp::new();
    fs::create_dir_all(t.rule().parent().unwrap()).unwrap();
    fs::write(t.rule(), "# administrator override\n").unwrap();
    assert!(stage_access(&t.0).is_err());
    assert_eq!(
        fs::read_to_string(t.rule()).unwrap(),
        "# administrator override\n"
    );
    fs::remove_file(t.rule()).unwrap();
    stage_access(&t.0).unwrap();
    fs::set_permissions(t.rule(), fs::Permissions::from_mode(0o666)).unwrap();
    assert!(stage_access(&t.0).is_err());
}
// Catches accidental live-root writes and ambiguous relative/parent path traversal.
#[test]
fn staging_requires_an_absolute_non_live_normal_root() {
    for root in ["/", "relative", "/tmp/../", "/tmp/./stage"] {
        assert!(stage_access(Path::new(root)).is_err(), "accepted {root}");
    }
}

// A shared writable staging root permits replacement races during payload assembly.
#[test]
fn staging_refuses_a_world_writable_root() {
    let t = Temp::new();
    fs::set_permissions(&t.0, fs::Permissions::from_mode(0o777)).unwrap();
    assert!(stage_access(&t.0).is_err());
    assert!(!t.0.join("usr").exists());
}

#[test]
fn staged_rule_covers_reported_razer_input_events_without_global_or_uinput_access() {
    let t = Temp::new();
    stage_access(&t.0).unwrap();
    let contents = fs::read_to_string(t.rule()).unwrap();
    assert!(contents.lines().any(|line| line == "SUBSYSTEM==\"input\", KERNEL==\"event*\", ATTRS{id/vendor}==\"1532\", TAG+=\"uaccess\""));
    assert_eq!(
        contents
            .lines()
            .filter(|line| line.starts_with("SUBSYSTEM=="))
            .count(),
        2
    );
    for broad in ["uinput", "MODE=", "GROUP=", "id/bustype"] {
        assert!(!contents.contains(broad), "unexpected {broad}");
    }
}
#[test]
fn old_hidraw_only_manual_payload_is_preserved_as_a_conflict_not_migrated() {
    let t = Temp::new();
    fs::create_dir_all(t.rule().parent().unwrap()).unwrap();
    let old = "# Allow the active local seat user to access USB Razer HID interfaces.\n# Applied before systemd's seat-late uaccess rule; no world-writable device nodes.\nSUBSYSTEM==\"hidraw\", SUBSYSTEMS==\"usb\", ATTRS{idVendor}==\"1532\", TAG+=\"uaccess\"\n";
    fs::write(t.rule(), old).unwrap();
    assert!(stage_access(&t.0).is_err());
    assert_eq!(fs::read_to_string(t.rule()).unwrap(), old);
}

#[test]
fn staging_never_retires_historical_env_overrides_or_creates_backups() {
    let t = Temp::new();
    fs::create_dir_all(t.rule().parent().unwrap()).unwrap();
    let old = "# Allow the active local seat user to access USB Razer HID interfaces.\n# Applied before systemd's seat-late uaccess rule; no world-writable device nodes.\nSUBSYSTEM==\"hidraw\", ENV{ID_BUS}==\"usb\", ENV{ID_VENDOR_ID}==\"1532\", TAG+=\"uaccess\"\n";
    fs::write(t.rule(), old).unwrap();
    assert!(stage_access(&t.0).is_err());
    assert_eq!(fs::read_to_string(t.rule()).unwrap(), old);
    assert_eq!(fs::read_dir(t.rule().parent().unwrap()).unwrap().count(), 1);
}
