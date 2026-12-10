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
    assert!(
        t.0.join("installed/share/applications/razinux.desktop")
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
    assert!(t.0.join("usr/lib/udev/rules.d/70-razinux.rules").is_file());
    assert!(t.0.join("usr/share/applications/razinux.desktop").is_file());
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

// Removal must recalculate seat ACLs, rather than only deleting a policy file.
#[test]
fn package_remove_refreshes_only_razer_hid_access() {
    let t = Temp::new();
    let helper = t.0.join("udevadm");
    let log = t.0.join("calls");
    executable_fixture(
        &helper,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \\\"$*\\\" >> '{}'\n",
            log.display()
        )
        .replace("\\\"", "\"")
        .as_bytes(),
        0o755,
    );
    let hook = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/debian/postrm");
    let result = Command::new("/bin/sh")
        .arg(hook)
        .arg("remove")
        .env_clear()
        .env("PATH", &t.0)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "package remove failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let calls = fs::read_to_string(log).unwrap();
    let lines: Vec<_> = calls.lines().collect();
    assert_eq!(lines.first(), Some(&"control --reload"));
    assert_eq!(lines.last(), Some(&"settle --timeout=10"));
    for line in &lines[1..lines.len() - 1] {
        assert!(line.starts_with(
            "trigger --action=change --subsystem-match=hidraw --parent-match=/sys/bus/usb/devices/"
        ));
    }
}

// An explicit invalid staging root must never fall back to user/system installation.
#[test]
fn invalid_staging_never_installs_into_home() {
    let t = Temp::new();
    let source = Temp::new();
    fs::write(source.0.join("razinux"), "cli").unwrap();
    fs::write(source.0.join("razinux-gui"), "gui").unwrap();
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
