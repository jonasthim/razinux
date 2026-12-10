use std::process::Command;
#[test]
fn incomplete_or_duplicate_consent_fails_before_connecting_to_any_service() {
    for args in [
        vec!["record-keys"],
        vec!["record-keys", "--source", "/dev/not-opened"],
        vec!["record-keys", "--consent"],
        vec![
            "record-keys",
            "--source",
            "/dev/not-opened",
            "--consent",
            "--consent",
        ],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
            .env_remove("XDG_RUNTIME_DIR")
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--consent"));
    }
}
