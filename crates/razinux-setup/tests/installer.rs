use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "razinux-install-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn setup() -> &'static str {
    env!("CARGO_BIN_EXE_razinux-setup")
}
fn installer() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/install.sh")
}

// Create executable fixtures in a waited child. A writable regular-file
// descriptor in this multithreaded test parent can otherwise be inherited by
// another fork before exec closes it, temporarily making a fixture ETXTBSY.
fn executable_fixture(path: &Path, bytes: &[u8], mode: u32) {
    let mut child = Command::new("python3")
        .args([
            "-I", "-B", "-c",
            "import pathlib,sys; p=pathlib.Path(sys.argv[1]); data=sys.stdin.buffer.read(); f=p.open('xb'); f.write(data); f.close(); p.chmod(int(sys.argv[2],8))",
        ])
        .arg(path)
        .arg(format!("{mode:o}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

// Exercise the real portable installer, with inert authentication and no system helper.
fn portable_install(authentication_exit: i32) -> (Temp, std::process::Output) {
    let t = Temp::new();
    let source = t.0.join("source");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("razinux"), "cli payload").unwrap();
    fs::write(source.join("razinux-gui"), "gui payload").unwrap();
    fs::write(source.join("librazinux_audio.so"), "audio payload").unwrap();
    let helper = source.join("razinux-setup");
    executable_fixture(
        &helper,
        b"#!/bin/sh\ncase \"$1\" in\n desktop-entry) echo '[Desktop Entry]';;\n request-access) echo request-access >> \"$INSTALL_TRACE\"; exit \"$INSTALL_AUTH_EXIT\";;\n system-helper) exit 3;;\n *) exit 2;;\nesac\n",
        0o700,
    );
    let prefix = t.0.join("installed");
    fs::create_dir_all(prefix.join("bin")).unwrap();
    fs::write(prefix.join("bin/razinux"), "existing installation").unwrap();
    let result = Command::new("sh")
        .arg(installer())
        .arg("--binaries")
        .arg(source)
        .arg("--prefix")
        .arg(prefix)
        .env("INSTALL_TRACE", t.0.join("authentication-calls"))
        .env("INSTALL_AUTH_EXIT", authentication_exit.to_string())
        .output()
        .unwrap();
    (t, result)
}

#[test]
fn portable_install_requests_access_without_a_native_package_and_copies_the_complete_payload() {
    let (t, result) = portable_install(0);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read_to_string(t.0.join("authentication-calls")).unwrap(),
        "request-access\n"
    );
    for binary in ["razinux", "razinux-gui", "razinux-setup"] {
        assert_eq!(
            fs::read(t.0.join("installed/bin").join(binary)).unwrap(),
            fs::read(t.0.join("source").join(binary)).unwrap()
        );
    }
    assert_eq!(
        fs::read(t.0.join("installed/lib/razinux/librazinux_audio.so")).unwrap(),
        fs::read(t.0.join("source/librazinux_audio.so")).unwrap()
    );
    assert!(
        t.0.join("installed/share/applications/org.razinux.Razinux.desktop")
            .is_file()
    );
    assert!(
        t.0.join("installed/share/licenses/razinux/LICENSE")
            .is_file()
    );
}

#[test]
fn portable_authentication_cancellation_preserves_an_existing_installation() {
    let (t, result) = portable_install(126);
    assert!(!result.status.success());
    assert_eq!(
        fs::read_to_string(t.0.join("authentication-calls")).unwrap(),
        "request-access\n"
    );
    assert_eq!(
        fs::read_to_string(t.0.join("installed/bin/razinux")).unwrap(),
        "existing installation"
    );
    assert!(!t.0.join("installed/bin/razinux-gui").exists());
    assert!(!t.0.join("installed/share").exists());
    assert!(String::from_utf8_lossy(&result.stderr).contains("did not complete"));
}
// Catches a CLI that ignores commands, accepts live staging, or falsely reports success.
#[test]
fn cli_stages_policy_and_rejects_bad_arguments() {
    let t = Temp::new();
    let result = Command::new(setup())
        .args(["stage-access", "--root"])
        .arg(&t.0)
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(t.0.join("usr/lib/udev/rules.d/70-razinux.rules").is_file());
    for args in [
        vec!["stage-access", "--root", "/"],
        vec!["install-access", "--root", "/tmp"],
        vec!["nonsense"],
    ] {
        assert!(
            !Command::new(setup())
                .args(args)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
}
// Never elevate tests: verifies root-only operation refuses the ordinary build user before writes.
#[test]
fn live_install_refuses_unprivileged_execution() {
    if nix::unistd::Uid::effective().is_root() {
        return;
    }
    let result = Command::new(setup())
        .arg("install-access")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("administrator authentication"));
}
// Catches omitted access payload or an installer that launches the GUI/CLI during installation.
#[test]
fn installer_stages_executables_desktop_licences_and_access_together() {
    let t = Temp::new();
    let source = Temp::new();
    fs::write(source.0.join("razinux"), "not executable CLI fixture").unwrap();
    fs::write(source.0.join("razinux-gui"), "not executable GUI fixture").unwrap();
    fs::write(source.0.join("librazinux_audio.so"), "audio fixture").unwrap();
    executable_fixture(
        &source.0.join("razinux-setup"),
        &fs::read(setup()).unwrap(),
        0o755,
    );
    let result = Command::new("sh")
        .arg(installer())
        .arg("--binaries")
        .arg(&source.0)
        .arg("--destdir")
        .arg(&t.0)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read_to_string(t.0.join("usr/bin/razinux-gui")).unwrap(),
        "not executable GUI fixture"
    );
    assert_eq!(
        fs::read_to_string(t.0.join("usr/lib/razinux/librazinux_audio.so")).unwrap(),
        "audio fixture"
    );
    assert!(t.0.join("usr/lib/udev/rules.d/70-razinux.rules").is_file());
    assert!(
        t.0.join("usr/share/applications/org.razinux.Razinux.desktop")
            .is_file()
    );
    assert!(
        t.0.join("usr/share/icons/hicolor/scalable/apps/razinux.svg")
            .is_file()
    );
    assert!(t.0.join("usr/share/licenses/razinux/LICENSE").is_file());
    assert!(
        t.0.join("usr/share/licenses/razinux/inter-OFL.txt")
            .is_file()
    );
}
// Catches continuing to install after a missing binary or a conflicting access rule.
#[test]
fn installer_preflight_and_policy_errors_stop_installation() {
    let t = Temp::new();
    let source = Temp::new();
    let invoke = || {
        Command::new("sh")
            .arg(installer())
            .arg("--binaries")
            .arg(&source.0)
            .arg("--destdir")
            .arg(&t.0)
            .output()
            .unwrap()
    };
    assert!(!invoke().status.success());
    assert!(!t.0.join("usr/bin").exists());
    fs::write(source.0.join("razinux"), "cli").unwrap();
    fs::write(source.0.join("razinux-gui"), "gui").unwrap();
    executable_fixture(
        &source.0.join("razinux-setup"),
        &fs::read(setup()).unwrap(),
        0o755,
    );
    let rules = t.0.join("usr/lib/udev/rules.d");
    let missing_audio = invoke();
    assert!(!missing_audio.status.success());
    assert!(String::from_utf8_lossy(&missing_audio.stderr).contains("Missing librazinux_audio.so"));
    assert!(!rules.exists());
    fs::write(source.0.join("librazinux_audio.so"), "audio fixture").unwrap();
    fs::create_dir_all(&rules).unwrap();
    fs::write(rules.join("70-razinux.rules"), "custom policy").unwrap();
    assert!(!invoke().status.success());
    assert!(!t.0.join("usr/bin").exists());
    assert_eq!(
        fs::read_to_string(rules.join("70-razinux.rules")).unwrap(),
        "custom policy"
    );
}

// Package hooks must actually refresh device access and propagate helper failures.
#[test]
fn package_configure_installs_access_and_propagates_failures() {
    let t = Temp::new();
    let helper = t.0.join("razinux-setup");
    let log = t.0.join("calls");
    executable_fixture(
        &helper,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \\\"$*\\\" > '{}'\nexit 17\n",
            log.display()
        )
        .replace("\\\"", "\"")
        .as_bytes(),
        0o755,
    );
    let hook = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/debian/postinst");
    let result = Command::new("/bin/sh")
        .arg(hook)
        .arg("configure")
        .env_clear()
        .env("PATH", &t.0)
        .output()
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(17),
        "package configure stdout={} stderr={}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(fs::read_to_string(log).unwrap(), "install-access\n");
}

// Hooks run only rewritten private sysfs roots and inert activation commands.
struct RemovalFixture {
    temp: Temp,
}
impl RemovalFixture {
    fn new() -> Self {
        let temp = Temp::new();
        for path in ["bin", "sys/class/input", "sys/devices/virtual/input", "usb"] {
            fs::create_dir_all(temp.0.join(path)).unwrap();
        }
        std::os::unix::net::UnixListener::bind(temp.0.join("io.systemd.Udev")).unwrap();
        for command in ["udevadm", "razinux-setup"] {
            executable_fixture(
                &temp.0.join("bin").join(command),
                format!("#!/bin/sh\nprintf '%s\\n' \"{command}:$*\" >> \"$FIXTURE_LOG\"\ncase \"$*\" in *--subsystem-match=input*) exit \"${{FIXTURE_INPUT_EXIT:-0}}\";; esac\n").as_bytes(),
                0o700,
            );
        }
        // Metadata tools delegate only fixture paths; a missing rewrite fails closed.
        for tool in ["readlink", "stat", "od", "head"] {
            executable_fixture(
                &temp.0.join("bin").join(tool),
                format!("#!/bin/sh\nfor arg do case \"$arg\" in /sys/*) exit 99;; esac; done\nexec /usr/bin/{tool} \"$@\"\n").as_bytes(),
                0o700,
            );
        }
        Self { temp }
    }
    fn event(&self, name: &str, input: &str, vendor: Option<&str>) -> PathBuf {
        self.event_at(name, &format!("virtual/input/{input}"), vendor)
    }
    fn event_at(&self, name: &str, parent: &str, vendor: Option<&str>) -> PathBuf {
        use std::os::unix::fs::symlink;
        let parent = self.temp.0.join("sys/devices").join(parent);
        fs::create_dir_all(parent.join("id")).unwrap();
        if let Some(vendor) = vendor {
            fs::write(parent.join("id/vendor"), vendor).unwrap();
        }
        let event = parent.join(name);
        fs::create_dir(&event).unwrap();
        symlink("..", event.join("device")).unwrap();
        symlink(&event, self.temp.0.join("sys/class/input").join(name)).unwrap();
        event
    }
    fn run(&self, format: &str, phase: &str, input_exit: &str) -> std::process::Output {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging");
        let source = if format == "debian" {
            root.join("debian/postrm")
        } else {
            root.join("arch/razinux.install")
        };
        let mut text = fs::read_to_string(source)
            .unwrap()
            .replace("/run/udev/", &format!("{}/", self.temp.0.display()))
            .replace(
                "/sys/class/input",
                self.temp.0.join("sys/class/input").to_str().unwrap(),
            )
            .replace(
                "/sys/devices",
                self.temp.0.join("sys/devices").to_str().unwrap(),
            )
            .replace(
                "/sys/bus/usb/devices",
                self.temp.0.join("usb").to_str().unwrap(),
            )
            .replace(
                "/usr/bin/udevadm",
                self.temp.0.join("bin/udevadm").to_str().unwrap(),
            )
            .replace(
                "/usr/bin/razinux-setup",
                self.temp.0.join("bin/razinux-setup").to_str().unwrap(),
            );
        if format == "arch" {
            text.push_str(if phase == "upgrade" {
                "\npost_upgrade\n"
            } else {
                "\npost_remove\n"
            });
        }
        Command::new("/bin/sh")
            .args(["-c", &text, "private-removal", phase])
            .env_clear()
            .env("PATH", self.temp.0.join("bin"))
            .env("FIXTURE_LOG", self.temp.0.join("calls"))
            .env("FIXTURE_INPUT_EXIT", input_exit)
            .output()
            .unwrap()
    }
    fn calls(&self) -> String {
        fs::read_to_string(self.temp.0.join("calls")).unwrap_or_default()
    }
}

#[test]
fn final_removal_defers_only_when_the_udev_endpoints_are_absent() {
    for format in ["debian", "arch"] {
        let f = RemovalFixture::new();
        fs::remove_file(f.temp.0.join("io.systemd.Udev")).unwrap();
        let offline = f.run(format, "remove", "0");
        assert!(offline.status.success(), "{format}");
        assert!(String::from_utf8_lossy(&offline.stderr).contains("deferred"));
        assert!(f.calls().is_empty(), "{format}");

        std::os::unix::fs::symlink("missing-socket", f.temp.0.join("control")).unwrap();
        fs::write(f.temp.0.join("bin/udevadm"), "#!/bin/sh\nexit 17\n").unwrap();
        let broken = f.run(format, "remove", "0");
        assert_eq!(broken.status.code(), Some(17), "{format}");
    }
}

#[test]
fn final_removal_refreshes_only_observed_razer_events_and_preserves_hidraw_settle() {
    for format in ["debian", "arch"] {
        let f = RemovalFixture::new();
        let event = f.event("event9", "input7", Some("1532\n"));
        f.event("event10", "input8", Some("046d\n"));
        f.event("mouse0", "input9", None);
        for (name, vendor) in [("razer", "1532"), ("other", "046d")] {
            fs::create_dir(f.temp.0.join("usb").join(name)).unwrap();
            fs::write(
                f.temp.0.join("usb").join(name).join("idVendor"),
                format!("{vendor}\n"),
            )
            .unwrap();
        }
        let out = f.run(format, "remove", "0");
        assert!(
            out.status.success(),
            "{format}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            f.calls(),
            format!(
                "udevadm:control --reload\nudevadm:trigger --action=change --subsystem-match=hidraw --parent-match={}/usb/razer\nudevadm:trigger --action=change --subsystem-match=input --sysname-match=event9 {}\nudevadm:settle --timeout=10\n",
                f.temp.0.display(),
                event.display()
            )
        );
    }
}

#[test]
fn removal_metadata_errors_do_not_become_successful_empty_catalogues() {
    use std::os::unix::fs::symlink;
    for format in ["debian", "arch"] {
        for bad in [
            "missing-vendor",
            "malformed-vendor",
            "extra-vendor-line",
            "bad-event",
            "bad-parent",
            "missing-parent",
            "non-event-target",
            "disappeared",
        ] {
            let f = RemovalFixture::new();
            let name = if bad == "bad-event" {
                "eventbad"
            } else {
                "event9"
            };
            let input = if bad == "bad-parent" {
                "inputbad"
            } else {
                "input7"
            };
            let vendor = match bad {
                "missing-vendor" => None,
                "malformed-vendor" => Some("153z\n"),
                "extra-vendor-line" => Some("1532\n\n"),
                _ => Some("1532\n"),
            };
            let event = f.event(name, input, vendor);
            if bad == "missing-parent" {
                fs::remove_file(event.join("device")).unwrap();
            }
            if bad == "non-event-target" {
                fs::remove_file(f.temp.0.join("sys/class/input/event9")).unwrap();
                let other = event.parent().unwrap().join("mouse0");
                fs::create_dir(&other).unwrap();
                symlink(other, f.temp.0.join("sys/class/input/event9")).unwrap();
            }
            if bad == "disappeared" {
                fs::remove_dir_all(&event).unwrap();
            }
            let out = f.run(format, "remove", "0");
            assert!(
                !out.status.success(),
                "{format} accepted {bad}: {}",
                f.calls()
            );
            assert!(
                !f.calls().contains("--subsystem-match=input"),
                "{format} {bad}"
            );
            assert!(!f.calls().contains("settle"), "{format} {bad}");
        }
    }
}

#[test]
fn removal_revalidates_class_target_before_event_activation() {
    for format in ["debian", "arch"] {
        for change in ["substitute", "disappear", "replace-in-place"] {
            let f = RemovalFixture::new();
            f.event("event9", "input7", Some("1532\n"));
            let replacement = f.event("event10", "input8", Some("046d\n"));
            let entry = f.temp.0.join("sys/class/input/event9");
            fs::remove_file(f.temp.0.join("bin/readlink")).unwrap();
            let action = if change == "disappear" {
                format!("/usr/bin/rm -- '{}'", entry.display())
            } else if change == "replace-in-place" {
                let same = f.temp.0.join("sys/devices/virtual/input/input7/event9");
                format!(
                    "/usr/bin/mv -- '{}' '{}.old'; /usr/bin/mkdir -- '{}'; /usr/bin/ln -s .. '{}'",
                    same.display(),
                    same.display(),
                    same.display(),
                    same.join("device").display()
                )
            } else {
                format!(
                    "/usr/bin/ln -sfn -- '{}' '{}'",
                    replacement.display(),
                    entry.display()
                )
            };
            executable_fixture(&f.temp.0.join("bin/readlink"), format!("#!/bin/sh\ncase \"$*\" in *'{}') n=0; [ ! -f '{}' ] || read -r n < '{}'; n=$((n+1)); printf '%s\\n' \"$n\" > '{}'; if [ \"$n\" = 2 ]; then {}; fi;; esac\nexec /usr/bin/readlink \"$@\"\n", entry.display(), f.temp.0.join("reads").display(), f.temp.0.join("reads").display(), f.temp.0.join("reads").display(), action).as_bytes(), 0o700);
            let out = f.run(format, "remove", "0");
            assert!(!out.status.success(), "{format} accepted changed source");
            assert!(!f.calls().contains("--subsystem-match=input"));
        }
    }
}

#[test]
fn event_refresh_failure_propagates_and_upgrade_does_not_remove_access() {
    for format in ["debian", "arch"] {
        let f = RemovalFixture::new();
        f.event("event9", "input7", Some("1532\n"));
        let upgrade = f.run(format, "upgrade", "0");
        assert!(upgrade.status.success());
        assert!(!f.calls().contains("udevadm:"));
        fs::write(f.temp.0.join("calls"), "").unwrap();
        let failed = f.run(format, "remove", "17");
        assert_eq!(failed.status.code(), Some(17), "{format}");
        assert!(!f.calls().contains("settle"));
    }
}

// An explicit invalid staging root must never fall back to user/system installation.
#[test]
fn invalid_staging_never_installs_into_home() {
    let t = Temp::new();
    let source = Temp::new();
    fs::write(source.0.join("razinux"), "cli").unwrap();
    fs::write(source.0.join("razinux-gui"), "gui").unwrap();
    fs::write(source.0.join("librazinux_audio.so"), "audio fixture").unwrap();
    executable_fixture(
        &source.0.join("razinux-setup"),
        &fs::read(setup()).unwrap(),
        0o755,
    );
    for root in ["", "/", "relative"] {
        let result = Command::new("sh")
            .arg(installer())
            .arg("--binaries")
            .arg(&source.0)
            .arg("--destdir")
            .arg(root)
            .env("HOME", &t.0)
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(
            !t.0.join(".local").exists(),
            "invalid staging wrote user installation"
        );
    }
}
// Payload staging must not follow symlinked binary/share directories.
#[test]
fn staging_refuses_preexisting_payload_tree() {
    use std::os::unix::fs::symlink;
    let t = Temp::new();
    let source = Temp::new();
    let outside = Temp::new();
    fs::write(source.0.join("razinux"), "cli").unwrap();
    fs::write(source.0.join("razinux-gui"), "gui").unwrap();
    fs::write(source.0.join("librazinux_audio.so"), "audio fixture").unwrap();
    executable_fixture(
        &source.0.join("razinux-setup"),
        &fs::read(setup()).unwrap(),
        0o755,
    );
    fs::create_dir(t.0.join("usr")).unwrap();
    symlink(&outside.0, t.0.join("usr/bin")).unwrap();
    let result = Command::new("sh")
        .arg(installer())
        .arg("--binaries")
        .arg(&source.0)
        .arg("--destdir")
        .arg(&t.0)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(fs::read_dir(&outside.0).unwrap().count(), 0);
}
// Custom prefixes must select this installation, even when another version is on PATH.
#[test]
fn portable_desktop_entry_has_an_absolute_quoted_executable() {
    let result = Command::new(setup())
        .args(["desktop-entry", "--prefix", "/tmp/My Apps"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(
        String::from_utf8_lossy(&result.stdout).contains("Exec=\"/tmp/My Apps/bin/razinux-gui\"\n")
    );
}

// Package directories must remain traversable even when the builder uses a private umask.
#[test]
fn policy_staging_overrides_private_umask_only_for_new_package_directories() {
    use std::os::unix::fs::PermissionsExt;
    let t = Temp::new();
    fs::set_permissions(&t.0, fs::Permissions::from_mode(0o700)).unwrap();
    let result = Command::new("/bin/sh")
        .args([
            "-c",
            "umask 077; exec \"$1\" stage-access --root \"$2\"",
            "staging",
        ])
        .arg(setup())
        .arg(&t.0)
        .output()
        .unwrap();
    assert!(result.status.success());
    for path in ["usr", "usr/lib", "usr/lib/udev", "usr/lib/udev/rules.d"] {
        assert_eq!(
            fs::metadata(t.0.join(path)).unwrap().permissions().mode() & 0o7777,
            0o755,
            "{path}"
        );
    }
    assert_eq!(
        fs::metadata(&t.0).unwrap().permissions().mode() & 0o7777,
        0o700
    );
}

// These relative parent layouts are projected from actual-input-topology.json;
// only private directories/symlinks and inert udevadm are exercised here.
#[test]
fn package_removal_accepts_observed_sound_parents_without_triggering_unrelated_inputs() {
    for format in ["debian", "arch"] {
        let f = RemovalFixture::new();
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
        let out = f.run(format, "remove", "0");
        assert!(
            out.status.success(),
            "{format}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            f.calls(),
            format!(
                "udevadm:control --reload\nudevadm:trigger --action=change --subsystem-match=input --sysname-match=event5 {}\nudevadm:settle --timeout=10\n",
                razer.display()
            )
        );
    }
}

#[test]
fn alternate_parent_selection_uses_vendor_policy_and_unknown_metadata_still_fails() {
    for format in ["debian", "arch"] {
        for vendor in [Some("1532\n"), None] {
            let f = RemovalFixture::new();
            // Matching vendor in this shape is a deliberate policy case, not
            // a claim that the observed sound input was Razer hardware.
            let event = f.event_at(
                "event10",
                "pci0000:00/0000:00:01.1/0000:01:00.1/sound/card1/input21",
                vendor,
            );
            let out = f.run(format, "remove", "0");
            if vendor.is_some() {
                assert!(out.status.success(), "{format}");
                assert_eq!(
                    f.calls(),
                    format!(
                        "udevadm:control --reload\nudevadm:trigger --action=change --subsystem-match=input --sysname-match=event10 {}\nudevadm:settle --timeout=10\n",
                        event.display()
                    )
                );
            } else {
                assert!(
                    !out.status.success(),
                    "{format} accepted unknown vendor metadata"
                );
                assert_eq!(f.calls(), "udevadm:control --reload\n");
            }
        }
    }
}
