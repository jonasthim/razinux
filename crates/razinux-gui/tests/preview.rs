use razinux_core::{
    backend::*,
    device::*,
    mock::{MOUSE_ID, MockBackend},
    settings::*,
};
use razinux_gui::ui::state::{DockState, Draft};
struct Flaky {
    inner: MockBackend,
    fail_restore: bool,
}
impl DeviceBackend for Flaky {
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
        if self.fail_restore {
            Err(BackendError::PreviewUnavailable)
        } else {
            self.inner.restore_lighting(id)
        }
    }
}
fn change(d: &mut Draft) {
    let DeviceSettings::Mouse(s) = &mut d.edited else {
        panic!()
    };
    s.polling_hz = 500;
    s.lighting.zones[0].color = [1, 2, 3];
}
#[test]
fn preview_only_overlays_lighting_and_navigation_restore_preserves_the_draft() {
    let mut b = MockBackend::new();
    let original = b.read(MOUSE_ID).unwrap();
    let mut d = Draft::new(original.clone());
    change(&mut d);
    d.preview(MOUSE_ID, &mut b).unwrap();
    assert!(d.has_preview());
    let observed = b.read(MOUSE_ID).unwrap();
    let DeviceSettings::Mouse(s) = observed else {
        panic!()
    };
    assert_eq!(s.polling_hz, 1000);
    assert_eq!(s.lighting.zones[0].color, [1, 2, 3]);
    d.stop_preview(MOUSE_ID, &mut b).unwrap();
    assert!(!d.has_preview());
    assert_eq!(b.read(MOUSE_ID).unwrap(), original);
    assert!(matches!(
        d.dock(true),
        DockState::Unsaved { changes: 2, .. }
    ));
    d.preview(MOUSE_ID, &mut b).unwrap();
    d.apply(MOUSE_ID, &mut b).unwrap();
    assert!(!d.has_preview());
    assert_eq!(b.read(MOUSE_ID).unwrap(), d.edited);
    d.discard(MOUSE_ID, &mut b).unwrap();
    assert_eq!(b.read(MOUSE_ID).unwrap(), original);
}
#[test]
fn a_failed_restore_keeps_preview_owned_and_can_be_retried() {
    let mut b = Flaky {
        inner: MockBackend::new(),
        fail_restore: false,
    };
    let original = b.read(MOUSE_ID).unwrap();
    let mut d = Draft::new(original.clone());
    change(&mut d);
    d.preview(MOUSE_ID, &mut b).unwrap();
    b.fail_restore = true;
    assert!(d.stop_preview(MOUSE_ID, &mut b).is_err());
    assert!(d.has_preview());
    assert!(d.discard(MOUSE_ID, &mut b).is_err());
    assert!(d.has_preview());
    assert_eq!(
        b.read(MOUSE_ID).unwrap().lighting().zones[0].color,
        [1, 2, 3]
    );
    b.fail_restore = false;
    d.stop_preview(MOUSE_ID, &mut b).unwrap();
    assert!(!d.has_preview());
    assert_eq!(b.read(MOUSE_ID).unwrap(), original);
}
#[test]
fn returning_lighting_to_saved_intent_restores_the_actual_pre_preview_state() {
    let mut b = MockBackend::new();
    let saved = b.read(MOUSE_ID).unwrap();
    let mut observed = saved.clone();
    observed.lighting_mut().zones[0].color = [4, 5, 6];
    b.apply(MOUSE_ID, &observed).unwrap();
    let mut d = Draft::new(saved.clone());
    d.edited.lighting_mut().zones[0].color = [7, 8, 9];
    d.preview(MOUSE_ID, &mut b).unwrap();
    d.edited = saved;
    d.preview(MOUSE_ID, &mut b).unwrap();
    assert!(!d.has_preview());
    assert_eq!(d.dock(true), DockState::Hidden);
    assert_eq!(b.read(MOUSE_ID).unwrap(), observed);
}
#[test]
fn offline_preview_is_not_success_but_saved_intent_and_local_discard_still_work() {
    let mut b = MockBackend::new();
    let mut profile = b.profiles()[0].clone();
    let mut d = Draft::new(b.read(MOUSE_ID).unwrap());
    change(&mut d);
    b.set_connected(MOUSE_ID, false).unwrap();
    assert_eq!(d.preview(MOUSE_ID, &mut b), Err(BackendError::Disconnected));
    assert!(!d.has_preview());
    assert_eq!(
        d.save(MOUSE_ID, &mut profile, &mut b),
        Err(BackendError::Disconnected)
    );
    assert_eq!(profile.devices[&MOUSE_ID], d.edited);
    d.edited.lighting_mut().zones[0].color = [11, 12, 13];
    d.discard(MOUSE_ID, &mut b).unwrap();
    assert_eq!(d.edited, profile.devices[&MOUSE_ID]);
}
