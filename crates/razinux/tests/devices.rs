use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Root(PathBuf);
impl Root {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "razinux-cli-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("test directory: {e}"),
            }
        }
    }
}
impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn devices_reports_real_usb_identity_with_an_unverified_support_state() {
    let root = Root::new();
    let device = root.0.join("1-2");
    fs::create_dir(&device).unwrap();
    fs::write(device.join("idVendor"), "1532\n").unwrap();
    fs::write(device.join("idProduct"), "0090\n").unwrap();
    fs::write(device.join("product"), "Razer Naga Pro\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .args(["devices", "--sysfs-root"])
        .arg(&root.0)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("1532:0090"));
    assert!(stdout.contains("Razer Naga Pro"));
    assert!(stdout.contains("discovered, unverified"));
    assert!(!stdout.contains("fully supported"));
}

#[test]
fn an_empty_readable_inventory_is_not_presented_as_proof_of_device_absence() {
    let root = Root::new();
    let out = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .args(["devices", "--sysfs-root"])
        .arg(&root.0)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("No complete Razer USB entries were readable")
    );
}

#[test]
fn inaccessible_root_returns_failure_instead_of_a_successful_empty_inventory() {
    let root = Root::new();
    let out = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .args(["devices", "--sysfs-root"])
        .arg(root.0.join("missing"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("Cannot enumerate USB devices")
    );
    assert!(out.stdout.is_empty());
}

#[test]
fn unknown_commands_exit_with_a_usage_error() {
    let out = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("not-a-command")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8(out.stderr).unwrap().contains("Usage:"));
}
