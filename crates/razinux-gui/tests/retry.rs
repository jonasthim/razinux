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
    let shooter = app.workspace.profiles[1].id;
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
        .workspace
        .profiles
        .iter_mut()
        .find(|p| Some(p.id) == app.workspace.active_profile)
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

#[test]
fn mouse_edits_are_drafts_and_lighting_edits_preview_only_lighting() {
    use razinux_gui::ui::screens::mouse_edit::*;
    let (mut app, control) = setup();
    let original = control.borrow().read(MOUSE_ID).unwrap();
    app.mouse_edit(MOUSE_ID, MouseEdit::Polling(500)).unwrap();
    assert_eq!(control.borrow().read(MOUSE_ID).unwrap(), original);
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
    app.lighting_edit(
        MOUSE_ID,
        &["logo".into()],
        LightingEdit::Colour([10, 20, 30]),
    )
    .unwrap();
    let observed = control.borrow().read(MOUSE_ID).unwrap();
    assert_eq!(rate(&observed), 1000);
    assert_eq!(observed.lighting().zones[0].color, [10, 20, 30]);
    assert!(app.drafts[&MOUSE_ID].has_preview());
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Buttons));
    assert_eq!(control.borrow().read(MOUSE_ID).unwrap(), original);
    assert_eq!(rate(&app.drafts[&MOUSE_ID].edited), 500);
}
#[test]
fn failed_navigation_restore_keeps_the_page_and_offers_a_typed_restore_retry() {
    use razinux_gui::ui::screens::mouse_edit::*;
    let (mut app, control) = setup();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
    app.lighting_edit(
        MOUSE_ID,
        &["logo".into()],
        LightingEdit::Colour([10, 20, 30]),
    )
    .unwrap();
    control.borrow_mut().set_connected(MOUSE_ID, false).unwrap();
    app.navigate(Route::Page(RailPage::Gear));
    assert_eq!(app.route, Route::Device(MOUSE_ID, DeviceSection::Lighting));
    let retry = app.notices.items.last().unwrap().retry.clone().unwrap();
    assert_eq!(retry.kind, RetryKind::StopPreview);
    control.borrow_mut().set_connected(MOUSE_ID, true).unwrap();
    app.retry(&retry).unwrap();
    assert!(!app.drafts[&MOUSE_ID].has_preview());
    app.navigate(Route::Page(RailPage::Gear));
    assert_eq!(app.route, Route::Page(RailPage::Gear));
}
#[test]
fn preview_retry_is_stale_after_other_edits_or_leaving_the_lighting_page() {
    use razinux_gui::ui::screens::mouse_edit::*;
    let (mut app, control) = setup();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
    control.borrow_mut().set_connected(MOUSE_ID, false).unwrap();
    // Offline editing keeps intent without pretending a preview was sent.
    app.lighting_edit(
        MOUSE_ID,
        &["logo".into()],
        LightingEdit::Colour([10, 20, 30]),
    )
    .unwrap();
    assert!(app.preview_lighting(MOUSE_ID).is_err());
    let retry = app.notices.items.last().unwrap().retry.clone().unwrap();
    assert_eq!(retry.kind, RetryKind::Preview);
    control.borrow_mut().set_connected(MOUSE_ID, true).unwrap();
    app.mouse_edit(MOUSE_ID, MouseEdit::Polling(500)).unwrap();
    assert_eq!(app.retry(&retry), Err(RetryError::Stale));
    let retry = app.retry_context(MOUSE_ID, RetryKind::Preview).unwrap();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Buttons));
    assert_eq!(app.retry(&retry), Err(RetryError::Stale));
}

#[test]
fn closing_the_app_restores_owned_lighting_previews() {
    use razinux_gui::ui::screens::mouse_edit::*;
    let (mut app, control) = setup();
    let original = control.borrow().read(MOUSE_ID).unwrap();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
    app.lighting_edit(
        MOUSE_ID,
        &["logo".into()],
        LightingEdit::Colour([10, 20, 30]),
    )
    .unwrap();
    eframe::App::on_exit(&mut app, None);
    assert_eq!(control.borrow().read(MOUSE_ID).unwrap(), original);
}
