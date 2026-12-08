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
