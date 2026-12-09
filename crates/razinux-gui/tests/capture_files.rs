use razinux_core::{
    capture::*,
    mock::HEADSET_ID,
    workspace::{Report, ReportDirection},
};
use razinux_gui::capture_files::{WriteJob, write_capture};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
};
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "razinux-capture-export-{}",
            razinux_core::ProfileId::new_v4()
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn sample() -> CaptureDocument {
    let mut session = CaptureSession::new(HEADSET_ID, CaptureOrigin::Demonstration).unwrap();
    session
        .append(Report {
            at_ms: 10,
            direction: ReportDirection::FromDevice,
            bytes: vec![0, 255, 42],
        })
        .unwrap();
    session.mark(11, "Sample change").unwrap();
    session.stop().unwrap()
}
#[test]
fn capture_export_is_versioned_labels_sample_reports_and_requires_explicit_replacement() {
    let t = Temp::new();
    let path = t.0.join("capture.json");
    let doc = sample();
    write_capture(&path, &doc, false).unwrap();
    let saved = fs::read(&path).unwrap();
    assert_eq!(saved, razinux_service::capture_file::encode(&doc).unwrap());
    let text = String::from_utf8(saved).unwrap();
    for expected in [
        "\"format\":\"razinux-capture\"",
        "\"version\":1",
        "\"origin\":\"Demonstration\"",
        "[0,255,42]",
        "\"report_indices\":[0]",
    ] {
        assert!(text.contains(expected), "missing {expected}");
    }
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    fs::write(&path, b"existing user data").unwrap();
    assert!(write_capture(&path, &doc, false).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"existing user data");
    let alias = t.0.join("link.json");
    symlink(&path, &alias).unwrap();
    assert!(write_capture(&alias, &doc, true).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"existing user data");
    let mut invalid = doc.clone();
    invalid.capture.marks[0].report_indices = vec![999];
    assert!(write_capture(&path, &invalid, true).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"existing user data");
    write_capture(&path, &doc, true).unwrap();
    assert_eq!(fs::read_dir(&t.0).unwrap().count(), 2);
}
#[test]
fn capture_background_export_finishes_the_authorised_write_and_reports_failure() {
    let t = Temp::new();
    let path = t.0.join("capture.json");
    WriteJob::start(path.to_str().unwrap().into(), sample(), false)
        .unwrap()
        .finish()
        .unwrap();
    assert!(path.is_file());
    let bad = t.0.join("missing").join("capture.json");
    assert!(
        WriteJob::start(bad.to_str().unwrap().into(), sample(), false)
            .unwrap()
            .finish()
            .is_err()
    );
    assert!(!bad.exists());
}
