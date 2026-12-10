//! Headless/cancel-only host checks. Positive discovery runs in the owned guest.
use razinux_service::isolated_worker::WorkerPool;
use std::{path::Path, sync::atomic::AtomicBool, time::Duration};
#[test]
fn public_help_advertises_read_only_input_source_discovery_and_rejects_root_overrides() {
    let binary = env!("CARGO_BIN_EXE_razinux");
    let output = std::process::Command::new(binary)
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("input-sources"));
    let output = std::process::Command::new(binary)
        .args(["input-sources", "--sysfs-root", "/untrusted"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}
#[test]
fn source_preflight_refuses_invalid_budget_or_cancellation_without_spawning() {
    let pool = WorkerPool::new(1).unwrap();
    let path = Path::new("/nonexistent-must-not-spawn-input-source-worker");
    for capture in [
        razinux::input_worker::capture_sources,
        razinux::input_worker::capture_sources_collected,
    ] {
        assert_eq!(
            capture(path, &pool, Duration::ZERO, &AtomicBool::new(false))
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::InvalidInput
        );
        assert_eq!(
            capture(path, &pool, Duration::from_secs(3), &AtomicBool::new(true))
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::ConnectionAborted
        );
    }
    assert_eq!(pool.active_count(), 0);
}
