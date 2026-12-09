use super::*;
use std::{fs, path::PathBuf};

const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn fixture(mode: &str) -> (Temp, PathBuf) {
    let root = std::env::temp_dir().join(format!(
        "rz-download-{}-{}",
        std::process::id(),
        crate::NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("mode"), mode).unwrap();
    fs::write(root.join("good"), b"abc").unwrap();
    fs::write(root.join("bad"), b"bad").unwrap();
    fs::write(root.join("short"), b"ab").unwrap();
    fs::create_dir(root.join("incoming")).unwrap();
    // One immutable fixture program avoids inheriting a writable executable
    // across parallel fork/exec while cases retain independent data directories.
    let program = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/appimage-curl.sh");
    (Temp(root), program)
}
fn input() -> Input<'static> {
    Input {
        name: std::path::Path::new("source.tar.gz"),
        url: "https://example.test/pinned/source.tar.gz",
        size: 3,
        hash: HASH,
    }
}
#[test]
fn matching_first_download_is_verified_without_retry() {
    let (t, program) = fixture("good");
    let path = verified(&t.0.join("incoming"), input(), &program).unwrap();
    assert_eq!(fs::read(path).unwrap(), b"abc");
    assert_eq!(fs::read_to_string(t.0.join("count")).unwrap(), "1\n");
}
#[test]
fn corrupt_or_short_success_and_partial_transfer_use_fresh_verified_files() {
    for mode in ["first-bad", "short-first", "transfer-first"] {
        let (t, program) = fixture(mode);
        let path = verified(&t.0.join("incoming"), input(), &program).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"abc");
        assert_eq!(fs::read_to_string(t.0.join("count")).unwrap(), "2\n");
        let paths = fs::read_to_string(t.0.join("outputs")).unwrap();
        let values: Vec<_> = paths.lines().collect();
        assert_ne!(values[0], values[1]);
        assert!(!std::path::Path::new(values[0]).exists());
        assert_eq!(fs::read_dir(t.0.join("incoming")).unwrap().count(), 1);
    }
}
#[test]
fn persistent_corruption_stops_after_three_attempts_and_reports_pin_details() {
    let (t, program) = fixture("always-bad");
    let error = verified(&t.0.join("incoming"), input(), &program)
        .unwrap_err()
        .to_string();
    assert_eq!(
        fs::read_to_string(t.0.join("count")).unwrap_or_else(|failure| {
            panic!("No downloader count ({failure}); original error: {error}")
        }),
        "3\n"
    );
    assert_eq!(fs::read_dir(t.0.join("incoming")).unwrap().count(), 0);
    assert!(error.contains("source.tar.gz") && error.contains("3 verified attempts"));
    assert!(error.contains(HASH) && error.contains("actual SHA-256"));
}
#[test]
fn missing_download_program_is_not_retried_or_promoted() {
    let (t, _) = fixture("good");
    assert!(verified(&t.0.join("incoming"), input(), &t.0.join("absent")).is_err());
    assert!(!t.0.join("count").exists());
    assert_eq!(fs::read_dir(t.0.join("incoming")).unwrap().count(), 0);
}
