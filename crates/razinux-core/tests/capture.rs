use razinux_core::{
    capture::*,
    mock::HEADSET_ID,
    workspace::{Report, ReportDirection},
};
fn report(at_ms: u64, bytes: Vec<u8>) -> Report {
    Report {
        at_ms,
        direction: ReportDirection::FromDevice,
        bytes,
    }
}
#[test]
fn capture_marks_reference_only_observed_reports_and_stop_freezes_the_document() {
    let mut s = CaptureSession::new(HEADSET_ID, CaptureOrigin::Demonstration).unwrap();
    s.append(report(0, vec![1, 2])).unwrap();
    s.append(report(40, vec![3, 4])).unwrap();
    s.mark(41, " Volume wheel up ").unwrap();
    s.append(report(80, vec![5])).unwrap();
    s.mark(90, "Microphone muted").unwrap();
    let d = s.stop().unwrap();
    assert_eq!(d.origin, CaptureOrigin::Demonstration);
    assert_eq!(d.capture.marks[0].label, "Volume wheel up");
    assert_eq!(d.capture.marks[0].report_indices, vec![0, 1]);
    assert_eq!(d.capture.marks[1].report_indices, vec![2]);
    d.validate().unwrap();
    assert!(s.append(report(100, vec![6])).is_err());
    assert!(s.mark(110, "later").is_err());
    assert!(s.stop().is_err());
    assert_eq!(s.snapshot(), &d.capture);
}
#[test]
fn failed_capture_edits_preserve_all_reports_marks_and_capacity() {
    let mut s = CaptureSession::new(HEADSET_ID, CaptureOrigin::Device).unwrap();
    s.append(report(20, vec![1])).unwrap();
    s.mark(30, "Change").unwrap();
    let before = s.snapshot().clone();
    for bad in [
        report(19, vec![2]),
        report(29, vec![2]),
        report(31, vec![]),
        report(31, vec![0; MAX_REPORT_BYTES + 1]),
        report(MAX_CAPTURE_MS + 1, vec![2]),
    ] {
        assert!(s.append(bad).is_err());
        assert_eq!(s.snapshot(), &before);
    }
    for (at, label) in [
        (29, "Change"),
        (31, "  "),
        (31, "bad\nlabel"),
        (MAX_CAPTURE_MS + 1, "Late"),
    ] {
        assert!(s.mark(at, label).is_err());
        assert_eq!(s.snapshot(), &before);
    }
    s.append(report(31, vec![2])).unwrap();
}
#[test]
fn byte_report_and_mark_limits_are_enforced_before_mutation() {
    let mut bytes = CaptureSession::new(HEADSET_ID, CaptureOrigin::Demonstration).unwrap();
    for _ in 0..MAX_CAPTURE_BYTES / MAX_REPORT_BYTES {
        bytes.append(report(0, vec![0; MAX_REPORT_BYTES])).unwrap();
    }
    let before = bytes.snapshot().clone();
    assert!(bytes.append(report(0, vec![1])).is_err());
    assert_eq!(bytes.snapshot(), &before);
    let mut rows = CaptureSession::new(HEADSET_ID, CaptureOrigin::Device).unwrap();
    for _ in 0..MAX_CAPTURE_REPORTS {
        rows.append(report(0, vec![1])).unwrap();
    }
    assert!(rows.append(report(0, vec![1])).is_err());
    assert_eq!(rows.snapshot().reports.len(), MAX_CAPTURE_REPORTS);
    let mut marks = CaptureSession::new(HEADSET_ID, CaptureOrigin::Device).unwrap();
    for _ in 0..MAX_CAPTURE_MARKS {
        marks.mark(0, "Change").unwrap();
    }
    assert!(marks.mark(0, "Extra").is_err());
    assert_eq!(marks.snapshot().marks.len(), MAX_CAPTURE_MARKS);
}
#[test]
fn malformed_completed_capture_is_never_exportable() {
    let mut s = CaptureSession::new(HEADSET_ID, CaptureOrigin::Demonstration).unwrap();
    s.append(report(0, vec![1])).unwrap();
    s.mark(1, "Change").unwrap();
    let good = s.stop().unwrap();
    for corrupt in 0..5 {
        let mut d = good.clone();
        match corrupt {
            0 => d.capture.device = uuid::Uuid::nil(),
            1 => d.capture.marks[0].report_indices = vec![1],
            2 => d.capture.marks[0].report_indices = vec![0, 0],
            3 => d.capture.reports[0].at_ms = 2,
            4 => d.capture.marks[0].label = "x".repeat(MAX_MARK_LABEL + 1),
            _ => unreachable!(),
        }
        assert!(d.validate().is_err());
    }
}
#[test]
fn cancellation_does_not_produce_an_exportable_completed_capture() {
    assert!(CaptureSession::new(uuid::Uuid::nil(), CaptureOrigin::Device).is_err());
    let mut s = CaptureSession::new(HEADSET_ID, CaptureOrigin::Demonstration).unwrap();
    s.append(report(0, vec![1])).unwrap();
    s.cancel();
    assert!(!s.active());
    assert!(s.stop().is_err());
    assert!(s.snapshot().reports.is_empty());
}
#[test]
fn demonstration_capture_handles_are_bounded_and_stale_handles_cannot_stop_a_new_session() {
    use razinux_core::{backend::*, mock::MockBackend};
    let mut backend = MockBackend::new();
    let first = backend.start_capture(HEADSET_ID).unwrap();
    assert_eq!(first.origin, CaptureOrigin::Demonstration);
    assert!(matches!(
        backend.start_capture(HEADSET_ID),
        Err(BackendError::Busy)
    ));
    assert!(backend.poll_capture(first, 1000, 0).unwrap().is_empty());
    let reports = backend.poll_capture(first, 1000, usize::MAX).unwrap();
    assert!(!reports.is_empty());
    assert!(reports.len() <= MAX_CAPTURE_POLL);
    assert!(reports.windows(2).all(|p| p[0].at_ms <= p[1].at_ms));
    backend.stop_capture(first).unwrap();
    let second = backend.start_capture(HEADSET_ID).unwrap();
    assert_ne!(first.id, second.id);
    assert_eq!(backend.stop_capture(first), Err(BackendError::Stale));
    assert!(!backend.poll_capture(second, 1000, 2).unwrap().is_empty());
    backend.set_connected(HEADSET_ID, false).unwrap();
    assert_eq!(
        backend.poll_capture(second, 1100, 2),
        Err(BackendError::Disconnected)
    );
    backend.stop_capture(second).unwrap();
    assert!(matches!(
        backend.start_capture(HEADSET_ID),
        Err(BackendError::Disconnected)
    ));
}
