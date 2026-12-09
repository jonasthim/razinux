//! Execute frozen hooks against private sockets/sysfs and inert commands only.
use std::{
    fs,
    os::unix::{fs::PermissionsExt, net::UnixListener},
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "razinux-rpm-hooks-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        fs::create_dir(p.join("bin")).unwrap();
        fs::create_dir(p.join("usb")).unwrap();
        for name in ["razinux-setup", "udevadm"] {
            let file = p.join("bin").join(name);
            fs::write(&file, format!("#!/bin/sh\nprintf '%s\\n' \"{name}:$*\" >> \"$FIXTURE_LOG\"\nexit \"${{FIXTURE_EXIT:-0}}\"\n")).unwrap();
            fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
        }
        Self(p)
    }
    fn run(&self, hook: &str, count: &str, exit: &str) -> Output {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../packaging/rpm")
            .join(hook);
        let text = fs::read_to_string(source)
            .unwrap()
            .replace(
                "/run/udev/control",
                self.0.join("control").to_str().unwrap(),
            )
            .replace("/usr/bin/", &format!("{}/", self.0.join("bin").display()))
            .replace("/sys/bus/usb/devices", self.0.join("usb").to_str().unwrap());
        Command::new("sh")
            .args(["-c", &text, "rpm-hook", count])
            .env("FIXTURE_LOG", self.0.join("calls"))
            .env("FIXTURE_EXIT", exit)
            .output()
            .unwrap()
    }
    fn calls(&self) -> String {
        fs::read_to_string(self.0.join("calls")).unwrap_or_default()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn absent_udev_defers_installation_and_final_removal_without_activation() {
    let f = Fixture::new();
    for (hook, count) in [("postinstall", "1"), ("postuninstall", "0")] {
        let out = f.run(hook, count, "0");
        assert!(out.status.success());
        assert!(String::from_utf8_lossy(&out.stderr).contains("deferred"));
        assert!(f.calls().is_empty());
    }
}

#[test]
fn live_installation_attempts_the_trusted_helper_and_reports_refresh_failure() {
    let f = Fixture::new();
    let _socket = UnixListener::bind(f.0.join("control")).unwrap();
    let out = f.run("postinstall", "1", "7");
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("activation failed"));
    assert_eq!(f.calls(), "razinux-setup:install-access\n");
}

#[test]
fn upgrade_removal_skips_refresh_and_final_erase_targets_only_razer_children() {
    let f = Fixture::new();
    let _socket = UnixListener::bind(f.0.join("control")).unwrap();
    for (node, vendor) in [("razer", "1532"), ("other", "046d")] {
        fs::create_dir(f.0.join("usb").join(node)).unwrap();
        fs::write(
            f.0.join("usb").join(node).join("idVendor"),
            format!("{vendor}\n"),
        )
        .unwrap();
    }
    assert!(f.run("postuninstall", "1", "0").status.success());
    assert!(f.calls().is_empty());
    assert!(f.run("postuninstall", "0", "0").status.success());
    let calls = f.calls();
    assert!(calls.contains("udevadm:control --reload"));
    assert!(calls.contains("--subsystem-match=hidraw"));
    assert!(calls.contains(&format!("--parent-match={}/usb/razer", f.0.display())));
    assert!(calls.contains("udevadm:settle --timeout=10"));
    assert!(!calls.contains("usb/other"));
}
