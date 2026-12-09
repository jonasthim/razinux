use std::process::Command;
fn headless(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_razinux-gui"))
        .args(args)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("XDG_RUNTIME_DIR")
        .output()
        .unwrap()
}
#[test]
fn help_exits_without_initialising_a_display() {
    let output = headless(&["--help"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Usage: razinux-gui"));
    assert!(text.contains("demonstration"));
}
#[test]
fn version_reports_the_built_package_version_without_a_display() {
    let output = headless(&["--version"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("razinux-gui {}\n", env!("CARGO_PKG_VERSION"))
    );
}
#[test]
fn invalid_options_are_usage_errors_without_launching_the_gui() {
    for args in [vec!["--unknown"], vec!["--smoke-test", "--unknown"]] {
        let output = headless(&args);
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("Usage: razinux-gui"));
    }
}
#[test]
#[ignore = "Requires Xvfb and xauth; CI explicitly includes this storage-isolation regression"]
fn smoke_does_not_read_or_write_application_storage_or_start_a_service() {
    let root = std::env::temp_dir().join(format!(
        "rz-smoke-isolation-{}",
        razinux_core::ProfileId::new_v4()
    ));
    std::fs::create_dir(&root).unwrap();
    let marker = root.join("data/razinux—demonstration/app.ron");
    std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
    let before = b"private fixture: existing demonstration preferences must be preserved";
    std::fs::write(&marker, before).unwrap();
    let output = Command::new("xvfb-run")
        .args([
            "-a",
            "-s",
            "-screen 0 1600x1000x24",
            env!("CARGO_BIN_EXE_razinux-gui"),
            "--smoke-test",
        ])
        .env("XDG_CACHE_HOME", root.join("cache"))
        .env("XDG_DATA_HOME", root.join("data"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_RUNTIME_DIR", root.join("runtime"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(std::fs::read(&marker).unwrap(), before);
    for name in ["config", "state", "runtime"] {
        assert!(!root.join(name).exists(), "smoke created {name}");
    }
    assert_eq!(std::fs::read_dir(root.join("data")).unwrap().count(), 1);
    std::fs::remove_dir_all(root).unwrap();
}
