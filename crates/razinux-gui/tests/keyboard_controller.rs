use razinux_core::{
    backend::*,
    device::*,
    mock::{KEYBOARD_ID, MockBackend},
    settings::*,
};
use razinux_gui::{
    app::{DesktopApp, RetryError},
    ui::{screens::keyboard_edit::*, state::*},
};
use std::{cell::RefCell, rc::Rc};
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
fn setup(section: DeviceSection) -> (DesktopApp, Rc<RefCell<MockBackend>>) {
    let mut app = DesktopApp::demo();
    let b = Rc::new(RefCell::new(MockBackend::new()));
    app.backend = Box::new(Shared(b.clone()));
    app.navigate(Route::Device(KEYBOARD_ID, section));
    (app, b)
}
#[test]
fn keyboard_assignments_and_game_mode_stay_drafts_until_explicit_application() {
    let (mut app, b) = setup(DeviceSection::Keys);
    let original = b.borrow().read(KEYBOARD_ID).unwrap();
    app.keyboard_edit(KEYBOARD_ID, KeyboardEdit::GameMode(true))
        .unwrap();
    app.keyboard_edit(KEYBOARD_ID, KeyboardEdit::Polling(500))
        .unwrap();
    app.keyboard_edit(
        KEYBOARD_ID,
        KeyboardEdit::Remap {
            layer: 1,
            key: "KeyA".into(),
            tap: Assignment::Disabled,
            hold: None,
        },
    )
    .unwrap();
    assert_eq!(b.borrow().read(KEYBOARD_ID).unwrap(), original);
    let report = app
        .drafts
        .get_mut(&KEYBOARD_ID)
        .unwrap()
        .apply(KEYBOARD_ID, app.backend.as_mut())
        .unwrap();
    assert!(
        report
            .capabilities
            .iter()
            .all(|c| c.outcome == ApplyOutcome::Applied)
    );
    assert!(
        report
            .capabilities
            .iter()
            .any(|c| c.capability == Capability::FnLayer)
    );
    app.drafts
        .get_mut(&KEYBOARD_ID)
        .unwrap()
        .discard(KEYBOARD_ID, app.backend.as_mut())
        .unwrap();
    assert_eq!(b.borrow().read(KEYBOARD_ID).unwrap(), original);
}
#[test]
fn layer_preview_does_not_apply_game_mode_and_navigation_restores_actual_lighting() {
    let (mut app, b) = setup(DeviceSection::Lighting);
    let original = b.borrow().read(KEYBOARD_ID).unwrap();
    let layer = original.lighting().layers[2].id;
    app.keyboard_edit(KEYBOARD_ID, KeyboardEdit::GameMode(true))
        .unwrap();
    app.layer_edit(
        KEYBOARD_ID,
        LayerEdit::Colour {
            id: layer,
            value: [1, 2, 3],
        },
    )
    .unwrap();
    let observed = b.borrow().read(KEYBOARD_ID).unwrap();
    let DeviceSettings::Keyboard(s) = observed else {
        panic!()
    };
    assert!(!s.game_mode);
    assert_eq!(s.lighting.layers[2].color, [1, 2, 3]);
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Keys));
    assert_eq!(b.borrow().read(KEYBOARD_ID).unwrap(), original);
    assert!(!app.drafts[&KEYBOARD_ID].has_preview());
}
#[test]
fn removing_all_layers_is_a_temporary_off_intent_and_discard_restores_them() {
    let (mut app, b) = setup(DeviceSection::Lighting);
    let original = b.borrow().read(KEYBOARD_ID).unwrap();
    let profile = app.workspace.profiles[0].clone();
    for id in original.lighting().layers.iter().map(|l| l.id) {
        app.layer_edit(KEYBOARD_ID, LayerEdit::Remove(id)).unwrap();
    }
    assert!(
        b.borrow()
            .read(KEYBOARD_ID)
            .unwrap()
            .lighting()
            .layers
            .is_empty()
    );
    assert_eq!(app.workspace.profiles[0], profile);
    app.drafts
        .get_mut(&KEYBOARD_ID)
        .unwrap()
        .discard(KEYBOARD_ID, app.backend.as_mut())
        .unwrap();
    assert_eq!(b.borrow().read(KEYBOARD_ID).unwrap(), original);
}
#[test]
fn offline_layer_intent_is_saved_without_a_preview_and_retries_reject_new_remaps() {
    let (mut app, b) = setup(DeviceSection::Lighting);
    let layer = app.drafts[&KEYBOARD_ID].edited.lighting().layers[0].id;
    b.borrow_mut().set_connected(KEYBOARD_ID, false).unwrap();
    app.layer_edit(
        KEYBOARD_ID,
        LayerEdit::Enabled {
            id: layer,
            value: true,
        },
    )
    .unwrap();
    assert!(!app.drafts[&KEYBOARD_ID].has_preview());
    assert!(app.preview_lighting(KEYBOARD_ID).is_err());
    let retry = app.retry_context(KEYBOARD_ID, RetryKind::Preview).unwrap();
    b.borrow_mut().set_connected(KEYBOARD_ID, true).unwrap();
    app.keyboard_edit(KEYBOARD_ID, KeyboardEdit::GameMode(true))
        .unwrap();
    assert_eq!(app.retry(&retry), Err(RetryError::Stale));
    b.borrow_mut().set_connected(KEYBOARD_ID, false).unwrap();
    assert_eq!(
        app.drafts.get_mut(&KEYBOARD_ID).unwrap().save(
            KEYBOARD_ID,
            &mut app.workspace.profiles[0],
            app.backend.as_mut()
        ),
        Err(BackendError::Disconnected)
    );
    assert_eq!(
        app.workspace.profiles[0].devices[&KEYBOARD_ID],
        app.drafts[&KEYBOARD_ID].edited
    );
}
