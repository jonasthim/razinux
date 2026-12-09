//! Entry-point dispatch uses inert local executables, never real setup/USB.
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn appimage_dispatches_gui_cli_and_explicit_installer_without_losing_arguments() {
    let root = std::env::temp_dir().join(format!("rz-appimage-entry-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir_all(root.join("usr/bin")).unwrap();
    let entry = root.join("AppRun");
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/AppRun"),
        &entry,
    )
    .unwrap();
    for binary in ["razinux", "razinux-gui", "razinux-setup"] {
        let path = root.join("usr/bin").join(binary);
        fs::write(
            &path,
            format!("#!/bin/sh\nprintf '%s\\n' '{binary}' \"$@\"\n"),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    for (args, expected) in [
        (vec!["--version"], "razinux-gui\n--version\n"),
        (
            vec![
                "--razinux-cli",
                "service",
                "status",
                "--runtime-dir",
                "/private path",
            ],
            "razinux\nservice\nstatus\n--runtime-dir\n/private path\n",
        ),
        (
            vec!["--razinux-setup", "install-access"],
            "razinux-setup\ninstall-access\n",
        ),
        (vec!["--install-access"], "razinux-setup\nrequest-access\n"),
    ] {
        let result = Command::new("/bin/sh")
            .arg(&entry)
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success());
        assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    }
    assert!(
        !Command::new("/bin/sh")
            .arg(&entry)
            .args(["--install-access", "unexpected"])
            .status()
            .unwrap()
            .success()
    );
    fs::remove_dir_all(root).unwrap();
}
