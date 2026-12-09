use razinux_core::{
    backend::*,
    capture::*,
    device::*,
    mock::{HEADSET_ID, MockBackend},
    settings::*,
};
use razinux_gui::capture_control::CaptureControl;
#[test]
fn capture_stop_preserves_reports_until_explicit_export_or_discard() {
    let mut b = MockBackend::new();
    let mut c = CaptureControl::default();
    c.start(&mut b, HEADSET_ID, 100).unwrap();
    c.poll(&mut b, 300).unwrap();
    assert_eq!(c.snapshot().unwrap().reports.len(), 3);
    c.mark(&mut b, 400, "Volume wheel up").unwrap();
    assert_eq!(c.snapshot().unwrap().marks[0].report_indices.len(), 5);
    c.poll(&mut b, 1000).unwrap();
    c.stop(&mut b).unwrap();
    assert!(!c.active());
    assert!(c.has_unsaved());
    assert_eq!(c.document().unwrap().capture.reports.len(), 10);
    assert_eq!(c.origin(), Some(CaptureOrigin::Demonstration));
    assert!(c.start(&mut b, HEADSET_ID, 1100).is_err());
    let old = c.completed_id().unwrap();
    assert!(c.ack_export(old));
    c.start(&mut b, HEADSET_ID, 1100).unwrap();
    c.poll(&mut b, 2000).unwrap();
    c.stop(&mut b).unwrap();
    assert_ne!(c.completed_id(), Some(old));
    assert!(!c.ack_export(old));
    assert!(c.has_unsaved());
    c.discard_completed().unwrap();
    assert!(c.document().is_none());
}
#[test]
fn capture_disconnect_and_clock_failure_keep_valid_observed_reports() {
    for backwards in [false, true] {
        let mut b = MockBackend::new();
        let mut c = CaptureControl::default();
        c.start(&mut b, HEADSET_ID, 100).unwrap();
        c.poll(&mut b, 300).unwrap();
        let before = c.snapshot().unwrap().reports.clone();
        if !backwards {
            b.set_connected(HEADSET_ID, false).unwrap();
        }
        assert!(c.poll(&mut b, if backwards { 50 } else { 500 }).is_err());
        assert!(!c.active());
        assert_eq!(c.document().unwrap().capture.reports, before);
        assert!(c.error.is_some());
        assert!(c.has_unsaved());
    }
}
struct StopFailure {
    inner: MockBackend,
    fail: bool,
    bad_start: bool,
}
impl DeviceBackend for StopFailure {
    fn devices(&self) -> Vec<Device> {
        self.inner.devices()
    }
    fn read(&self, id: DeviceId) -> Result<DeviceSettings, BackendError> {
        self.inner.read(id)
    }
    fn apply(&mut self, id: DeviceId, s: &DeviceSettings) -> Result<ApplyReport, BackendError> {
        self.inner.apply(id, s)
    }
    fn preview_lighting(&mut self, id: DeviceId, s: &LightingSettings) -> Result<(), BackendError> {
        self.inner.preview_lighting(id, s)
    }
    fn restore_lighting(&mut self, id: DeviceId) -> Result<(), BackendError> {
        self.inner.restore_lighting(id)
    }
    fn start_capture(&mut self, id: DeviceId) -> Result<CaptureHandle, BackendError> {
        let mut handle = self.inner.start_capture(id)?;
        if self.bad_start {
            handle.id = razinux_core::ProfileId::nil();
        }
        Ok(handle)
    }
    fn poll_capture(
        &mut self,
        h: CaptureHandle,
        now: u64,
        limit: usize,
    ) -> Result<Vec<razinux_core::workspace::Report>, BackendError> {
        self.inner.poll_capture(h, now, limit)
    }
    fn stop_capture(&mut self, h: CaptureHandle) -> Result<(), BackendError> {
        if self.fail {
            Err(BackendError::Busy)
        } else {
            self.inner.stop_capture(h)
        }
    }
}
#[test]
fn a_failed_stop_retains_the_operation_identity_and_retries_without_reading_more_reports() {
    let mut b = StopFailure {
        inner: MockBackend::new(),
        fail: true,
        bad_start: false,
    };
    let mut c = CaptureControl::default();
    c.start(&mut b, HEADSET_ID, 0).unwrap();
    c.poll(&mut b, 100).unwrap();
    let before = c.snapshot().unwrap().clone();
    assert!(c.stop(&mut b).is_err());
    assert!(c.active());
    assert!(c.stopping());
    assert!(c.start(&mut b, HEADSET_ID, 200).is_err());
    assert!(c.poll(&mut b, 1000).is_err());
    assert_eq!(c.snapshot(), Some(&before));
    b.fail = false;
    c.poll(&mut b, 2000).unwrap();
    assert!(!c.active());
    assert_eq!(c.document().unwrap().capture, before);
}
#[test]
fn cancel_does_not_replace_a_previously_exported_capture() {
    let mut b = MockBackend::new();
    let mut c = CaptureControl::default();
    c.start(&mut b, HEADSET_ID, 0).unwrap();
    c.poll(&mut b, 100).unwrap();
    c.stop(&mut b).unwrap();
    let previous = c.document().unwrap().clone();
    c.ack_export(c.completed_id().unwrap());
    c.start(&mut b, HEADSET_ID, 200).unwrap();
    c.poll(&mut b, 1200).unwrap();
    c.cancel(&mut b).unwrap();
    assert!(!c.active());
    assert_eq!(c.document(), Some(&previous));
    assert!(!c.has_unsaved());
}

#[test]
fn invalid_backend_identity_retains_a_failed_cleanup_lease_until_it_is_released() {
    let mut b = StopFailure {
        inner: MockBackend::new(),
        fail: true,
        bad_start: true,
    };
    let mut c = CaptureControl::default();
    assert!(c.start(&mut b, HEADSET_ID, 0).is_err());
    assert!(c.active());
    assert!(c.stopping());
    assert!(c.snapshot().unwrap().reports.is_empty());
    assert!(c.poll(&mut b, 1000).is_err());
    b.fail = false;
    c.poll(&mut b, 1000).unwrap();
    assert!(!c.active());
    assert!(c.document().is_none());
}

#[test]
fn final_poll_failure_preserves_valid_reports_and_failed_cleanup_ownership() {
    for fail_stop in [false, true] {
        let mut b = StopFailure {
            inner: MockBackend::new(),
            fail: fail_stop,
            bad_start: false,
        };
        let mut c = CaptureControl::default();
        c.start(&mut b, HEADSET_ID, 0).unwrap();
        c.poll(&mut b, 100).unwrap();
        let before = c.snapshot().unwrap().clone();
        b.inner.set_connected(HEADSET_ID, false).unwrap();
        assert!(c.stop_at(&mut b, 700).is_err());
        assert_eq!(c.active(), fail_stop);
        assert!(c.error.as_ref().unwrap().contains("not connected"));
        if fail_stop {
            assert!(c.stopping());
            b.fail = false;
            c.stop_at(&mut b, 900).unwrap();
        }
        assert!(!c.active());
        assert_eq!(c.document().unwrap().capture, before);
        assert!(c.has_unsaved());
        assert!(c.error.as_ref().unwrap().contains("not connected"));
    }
}

#[test]
fn a_failed_final_stop_retries_cleanup_without_polling_the_capture_again() {
    let mut b = StopFailure {
        inner: MockBackend::new(),
        fail: true,
        bad_start: false,
    };
    let mut c = CaptureControl::default();
    c.start(&mut b, HEADSET_ID, 0).unwrap();
    c.poll(&mut b, 100).unwrap();
    assert!(c.stop_at(&mut b, 700).is_err());
    assert_eq!(c.snapshot().unwrap().reports.len(), 10);
    assert!(c.active());
    assert!(c.stopping());
    b.fail = false;
    // Disconnect would fail a new read: a pending stop must only retry cleanup.
    b.inner.set_connected(HEADSET_ID, false).unwrap();
    c.stop_at(&mut b, 900).unwrap();
    assert!(!c.active());
    assert_eq!(c.document().unwrap().capture.reports.len(), 10);
    assert!(c.error.is_none());
}
