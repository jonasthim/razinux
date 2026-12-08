use razinux_core::{
    backend::*,
    device::{Device, DeviceId},
    mock::{MOUSE_ID, MockBackend},
    settings::{DeviceSettings, LightingSettings},
};
use razinux_gui::{
    app::{DesktopApp, RetryError},
    ui::state::*,
};
use std::{cell::RefCell, rc::Rc};
// Shared control of the real demonstration backend, not fabricated responses.
struct Shared(Rc<RefCell<MockBackend>>);
impl DeviceBackend for Shared {
    fn devices(&self) -> Vec<Device> {
        self.0.borrow().devices()
    }
    fn read(&self, id: DeviceId) -> Result<DeviceSettings, BackendError> {
        self.0.borrow().read(id)
    }
    fn apply(&mut self, id: DeviceId, s: &DeviceSettings) -> Result<ApplyReport, BackendError> {
        self.0.borrow_mut().apply(id, s)
    }
    fn preview_lighting(&mut self, id: DeviceId, s: &LightingSettings) -> Result<(), BackendError> {
        self.0.borrow_mut().preview_lighting(id, s)
    }
    fn restore_lighting(&mut self, id: DeviceId) -> Result<(), BackendError> {
        self.0.borrow_mut().restore_lighting(id)
    }
}
fn setup() -> (DesktopApp, Rc<RefCell<MockBackend>>) {
    let control = Rc::new(RefCell::new(MockBackend::new()));
    let mut app = DesktopApp::demo();
    app.backend = Box::new(Shared(control.clone()));
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Performance));
    (app, control)
}
fn rate(settings: &DeviceSettings) -> u16 {
    let DeviceSettings::Mouse(s) = settings else {
        panic!()
    };
    s.polling_hz
}
fn edit(app: &mut DesktopApp, value: u16) {
    let DeviceSettings::Mouse(s) = &mut app.drafts.get_mut(&MOUSE_ID).unwrap().edited else {
        panic!()
    };
    s.polling_hz = value;
}
#[test]
fn retry_after_reconnect_tracks_the_apply_so_discard_restores_the_original_state() {
    let (mut app, control) = setup();
    edit(&mut app, 4000);
    control.borrow_mut().set_connected(MOUSE_ID, false).unwrap();
    assert_eq!(
        app.drafts
            .get_mut(&MOUSE_ID)
            .unwrap()
            .apply(MOUSE_ID, app.backend.as_mut()),
        Err(BackendError::Disconnected)
    );
    let action = app.retry_context(MOUSE_ID, RetryKind::Apply).unwrap();
    control.borrow_mut().set_connected(MOUSE_ID, true).unwrap();
    app.retry(&action).unwrap();
    assert_eq!(app.drafts[&MOUSE_ID].dock(true), DockState::AppliedNotSaved);
    app.drafts
        .get_mut(&MOUSE_ID)
        .unwrap()
        .discard(MOUSE_ID, app.backend.as_mut())
        .unwrap();
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 1000);
}
#[test]
fn retries_cannot_replay_discarded_edited_or_other_profile_intent() {
    let (mut app, _) = setup();
    edit(&mut app, 4000);
    let action = app.retry_context(MOUSE_ID, RetryKind::Apply).unwrap();
    edit(&mut app, 8000);
    assert_eq!(app.retry(&action), Err(RetryError::Stale));
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 1000);
    app.drafts
        .get_mut(&MOUSE_ID)
        .unwrap()
        .discard(MOUSE_ID, app.backend.as_mut())
        .unwrap();
    edit(&mut app, 4000);
    assert_eq!(app.retry(&action), Err(RetryError::Stale));
    app.drafts
        .get_mut(&MOUSE_ID)
        .unwrap()
        .discard(MOUSE_ID, app.backend.as_mut())
        .unwrap();
    let shooter = app.profiles[1].id;
    app.activate_profile(shooter).unwrap();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Performance));
    assert_eq!(app.retry(&action), Err(RetryError::Stale));
}
#[test]
fn saved_retry_keeps_saved_ownership_and_future_discard_restores_that_saved_value() {
    let (mut app, control) = setup();
    edit(&mut app, 4000);
    control.borrow_mut().set_connected(MOUSE_ID, false).unwrap();
    let profile = app
        .profiles
        .iter_mut()
        .find(|p| p.id == app.active_profile)
        .unwrap();
    assert_eq!(
        app.drafts
            .get_mut(&MOUSE_ID)
            .unwrap()
            .save(MOUSE_ID, profile, app.backend.as_mut()),
        Err(BackendError::Disconnected)
    );
    let action = app.retry_context(MOUSE_ID, RetryKind::Save).unwrap();
    control.borrow_mut().set_connected(MOUSE_ID, true).unwrap();
    app.retry(&action).unwrap();
    edit(&mut app, 8000);
    app.drafts
        .get_mut(&MOUSE_ID)
        .unwrap()
        .apply(MOUSE_ID, app.backend.as_mut())
        .unwrap();
    app.drafts
        .get_mut(&MOUSE_ID)
        .unwrap()
        .discard(MOUSE_ID, app.backend.as_mut())
        .unwrap();
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 4000);
}
#[test]
fn a_failed_discard_retries_the_restoration_instead_of_reapplying_the_discarded_settings() {
    use razinux_gui::app::RetryResult;
    let (mut app, control) = setup();
    edit(&mut app, 4000);
    app.drafts
        .get_mut(&MOUSE_ID)
        .unwrap()
        .apply(MOUSE_ID, app.backend.as_mut())
        .unwrap();
    control.borrow_mut().set_connected(MOUSE_ID, false).unwrap();
    assert_eq!(
        app.drafts
            .get_mut(&MOUSE_ID)
            .unwrap()
            .discard(MOUSE_ID, app.backend.as_mut()),
        Err(BackendError::Disconnected)
    );
    let action = app.retry_context(MOUSE_ID, RetryKind::Discard).unwrap();
    control.borrow_mut().set_connected(MOUSE_ID, true).unwrap();
    assert_eq!(app.retry(&action), Ok(RetryResult::Discarded));
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 1000);
}
