use razinux_platform::session_lock::SessionLock;
use std::{
    fs,
    os::unix::fs::{DirBuilderExt, PermissionsExt, symlink},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Runtime(PathBuf);
impl Runtime {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "razinux-lock-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::DirBuilder::new().mode(0o700).create(&p).unwrap();
        Self(p)
    }
}
impl Drop for Runtime {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn one_device_has_one_owner_and_drop_releases_the_kernel_lock() {
    let runtime = Runtime::new();
    let first = SessionLock::acquire(&runtime.0, "hidraw1").unwrap();
    assert!(SessionLock::acquire(&runtime.0, "hidraw1").is_err());
    assert!(SessionLock::acquire(&runtime.0, "hidraw2").is_ok());
    drop(first);
    assert!(SessionLock::acquire(&runtime.0, "hidraw1").is_ok());
    assert!(runtime.0.join("razinux/hidraw1.lock").exists());
}

#[test]
fn refuses_public_runtime_or_symlinked_application_directory() {
    let runtime = Runtime::new();
    fs::set_permissions(&runtime.0, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(SessionLock::acquire(&runtime.0, "hidraw1").is_err());
    fs::set_permissions(&runtime.0, fs::Permissions::from_mode(0o700)).unwrap();
    let target = Runtime::new();
    symlink(&target.0, runtime.0.join("razinux")).unwrap();
    assert!(SessionLock::acquire(&runtime.0, "hidraw1").is_err());
    assert!(!target.0.join("hidraw1.lock").exists());
}

#[test]
fn refuses_linked_or_public_lock_files_without_changing_their_contents() {
    for mode in ["symlink", "hardlink", "public"] {
        let runtime = Runtime::new();
        fs::DirBuilder::new()
            .mode(0o700)
            .create(runtime.0.join("razinux"))
            .unwrap();
        let original = runtime.0.join("original");
        fs::write(&original, "preserved").unwrap();
        fs::set_permissions(&original, fs::Permissions::from_mode(0o600)).unwrap();
        let lock = runtime.0.join("razinux/hidraw1.lock");
        match mode {
            "symlink" => symlink(&original, &lock).unwrap(),
            "hardlink" => fs::hard_link(&original, &lock).unwrap(),
            _ => {
                fs::write(&lock, "public").unwrap();
                fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).unwrap();
            }
        }
        assert!(SessionLock::acquire(&runtime.0, "hidraw1").is_err());
        assert_eq!(fs::read_to_string(&original).unwrap(), "preserved");
    }
}

#[test]
fn keys_cannot_escape_the_private_device_namespace() {
    let runtime = Runtime::new();
    for key in ["", "..", "../outside", "a/b", "/absolute", "a\nb", "a.lock"] {
        assert!(SessionLock::acquire(&runtime.0, key).is_err());
    }
    assert_eq!(fs::read_dir(&runtime.0).unwrap().count(), 0);
}
