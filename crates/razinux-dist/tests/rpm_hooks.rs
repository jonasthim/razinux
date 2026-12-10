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
        fs::create_dir_all(p.join("sys/class/input")).unwrap();
        fs::create_dir_all(p.join("sys/devices/virtual/input")).unwrap();
        for tool in ["readlink", "stat", "od", "head"] {
            let file = p.join("bin").join(tool);
            fs::write(&file, format!("#!/bin/sh\nfor arg do case \"$arg\" in /sys/*) exit 99;; esac; done\nexec /usr/bin/{tool} \"$@\"\n")).unwrap();
            fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
        }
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
            .replace("/run/udev/", &format!("{}/", self.0.display()))
            .replace("/usr/bin/", &format!("{}/", self.0.join("bin").display()))
            .replace("/sys/bus/usb/devices", self.0.join("usb").to_str().unwrap())
            .replace(
                "/sys/class/input",
                self.0.join("sys/class/input").to_str().unwrap(),
            )
            .replace("/sys/devices", self.0.join("sys/devices").to_str().unwrap());
        Command::new("/bin/sh")
            .args(["-c", &text, "rpm-hook", count])
            .env_clear()
            .env("PATH", self.0.join("bin"))
            .env("FIXTURE_LOG", self.0.join("calls"))
            .env("FIXTURE_EXIT", exit)
            .output()
            .unwrap()
    }
    fn event(&self, name: &str, input: &str, vendor: Option<&str>) -> PathBuf {
        self.event_at(name, &format!("virtual/input/{input}"), vendor)
    }
    fn event_at(&self, name: &str, parent: &str, vendor: Option<&str>) -> PathBuf {
        use std::os::unix::fs::symlink;
        let parent = self.0.join("sys/devices").join(parent);
        fs::create_dir_all(parent.join("id")).unwrap();
        if let Some(vendor) = vendor {
            fs::write(parent.join("id/vendor"), vendor).unwrap();
        }
        let event = parent.join(name);
        fs::create_dir(&event).unwrap();
        symlink("..", event.join("device")).unwrap();
        symlink(&event, self.0.join("sys/class/input").join(name)).unwrap();
        event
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
fn final_erase_attempts_varlink_only_or_broken_control_and_reports_errors() {
    for broken_alias in [false, true] {
        let f = Fixture::new();
        if broken_alias {
            std::os::unix::fs::symlink("missing-socket", f.0.join("control")).unwrap();
        } else {
            UnixListener::bind(f.0.join("io.systemd.Udev")).unwrap();
        }
        let out = f.run("postuninstall", "0", "7");
        assert!(out.status.success());
        assert_eq!(f.calls(), "udevadm:control --reload\n");
        assert!(String::from_utf8_lossy(&out.stderr).contains("refresh failed"));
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

#[test]
fn final_erase_refreshes_exact_razer_event_and_preserves_upgrade_semantics() {
    let f = Fixture::new();
    let _socket = UnixListener::bind(f.0.join("control")).unwrap();
    let event = f.event("event9", "input7", Some("1532\n"));
    f.event("event10", "input8", Some("046d\n"));
    f.event("mouse0", "input9", None);
    assert!(f.run("postuninstall", "1", "0").status.success());
    assert!(f.calls().is_empty());
    let out = f.run("postuninstall", "0", "0");
    assert!(out.status.success());
    assert_eq!(
        f.calls(),
        format!(
            "udevadm:control --reload\nudevadm:trigger --action=change --subsystem-match=input --sysname-match=event9 {}\nudevadm:settle --timeout=10\n",
            event.display()
        )
    );
}

#[test]
fn final_erase_reports_bad_event_metadata_without_broadening_or_failing_rpm_removal() {
    for vendor in [None, Some("153z\n"), Some("1532\n\n")] {
        let f = Fixture::new();
        let _socket = UnixListener::bind(f.0.join("control")).unwrap();
        f.event("event9", "input7", vendor);
        let out = f.run("postuninstall", "0", "0");
        assert!(out.status.success());
        assert!(String::from_utf8_lossy(&out.stderr).contains("refresh failed"));
        assert_eq!(f.calls(), "udevadm:control --reload\n");
    }
}

#[test]
fn final_erase_accepts_observed_sound_parents_without_triggering_unrelated_inputs() {
    let f = Fixture::new();
    let _socket = UnixListener::bind(f.0.join("control")).unwrap();
    f.event_at(
        "event10",
        "pci0000:00/0000:00:01.1/0000:01:00.1/sound/card1/input21",
        Some("0000\n"),
    );
    f.event_at(
        "event9",
        "pci0000:00/0000:00:08.1/0000:0c:00.1/sound/card2/input19",
        Some("0000\n"),
    );
    let razer = f.event_at("event5", "pci0000:00/0000:00:08.1/0000:0c:00.3/usb1/1-2/1-2.3/1-2.3.2/1-2.3.2:1.0/0003:1532:0090.0034/input/input64", Some("1532\n"));
    let out = f.run("postuninstall", "0", "0");
    assert!(out.status.success());
    assert_eq!(
        f.calls(),
        format!(
            "udevadm:control --reload\nudevadm:trigger --action=change --subsystem-match=input --sysname-match=event5 {}\nudevadm:settle --timeout=10\n",
            razer.display()
        )
    );
    assert!(!String::from_utf8_lossy(&out.stderr).contains("refresh failed"));
}

#[test]
fn alternate_parent_vendor_policy_preserves_rpm_unknown_metadata_warning() {
    for vendor in [Some("1532\n"), None] {
        let f = Fixture::new();
        let _socket = UnixListener::bind(f.0.join("control")).unwrap();
        // Synthetic matching-vendor policy case; the observed sound vendor was0000.
        let event = f.event_at(
            "event10",
            "pci0000:00/0000:00:01.1/0000:01:00.1/sound/card1/input21",
            vendor,
        );
        let out = f.run("postuninstall", "0", "0");
        assert!(out.status.success());
        if vendor.is_some() {
            assert_eq!(
                f.calls(),
                format!(
                    "udevadm:control --reload\nudevadm:trigger --action=change --subsystem-match=input --sysname-match=event10 {}\nudevadm:settle --timeout=10\n",
                    event.display()
                )
            );
            assert!(!String::from_utf8_lossy(&out.stderr).contains("refresh failed"));
        } else {
            assert_eq!(f.calls(), "udevadm:control --reload\n");
            assert!(String::from_utf8_lossy(&out.stderr).contains("refresh failed"));
        }
    }
}
