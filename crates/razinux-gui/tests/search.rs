use razinux_core::{
    backend::DeviceBackend,
    device::*,
    mock::{HEADSET_ID, KEYBOARD_ID, MOUSE_ID, MockBackend},
};
use razinux_gui::{
    app::DesktopApp,
    search::{self, Command, Selection},
    ui::state::*,
};
#[test]
fn search_uses_real_capability_metadata_and_matches_all_query_words() {
    let mut b = MockBackend::new();
    let app = DesktopApp::demo();
    let mut devices = b.devices();
    let entries = search::entries(&devices, &app.workspace);
    let results = search::matching(&entries, "light");
    assert_eq!(results.len(), 5);
    assert!(
        results
            .iter()
            .any(|e| e.command == Command::Go(Route::Device(HEADSET_ID, DeviceSection::Lighting)))
    );
    assert_eq!(search::matching(&entries, "KRAKEN light").len(), 1);
    assert!(
        search::matching(&entries, "theme accent")
            .iter()
            .any(|e| e.command == Command::Go(Route::Page(RailPage::Settings)))
    );
    devices
        .iter_mut()
        .find(|d| d.id == MOUSE_ID)
        .unwrap()
        .capabilities
        .insert(Capability::Lighting, CapLevel::Absent);
    let entries = search::entries(&devices, &app.workspace);
    assert!(
        !entries
            .iter()
            .any(|e| e.command == Command::Go(Route::Device(MOUSE_ID, DeviceSection::Lighting)))
    );
    b.set_connected(HEADSET_ID, false).unwrap();
    assert!(
        search::entries(&b.devices(), &app.workspace)
            .iter()
            .any(|e| e.command == Command::Go(Route::Device(HEADSET_ID, DeviceSection::Lighting)))
    );
}
#[test]
fn selection_survives_refreshes_by_identity_and_clamps_after_deletion() {
    let app = DesktopApp::demo();
    let all = search::entries(&app.backend.devices(), &app.workspace);
    let results = search::matching(&all, "light");
    let mut s = Selection::default();
    s.reconcile(&results);
    let first = s.command.unwrap();
    s.step(&results, 1);
    assert_ne!(s.command, Some(first));
    let selected = s.command;
    s.reconcile(&results);
    assert_eq!(s.command, selected);
    let shortened = results
        .iter()
        .copied()
        .filter(|e| Some(e.command) != selected)
        .collect::<Vec<_>>();
    s.reconcile(&shortened);
    assert_ne!(s.command, selected);
    s.reconcile(&[]);
    assert!(s.command.is_none());
}
#[test]
fn search_navigates_without_activating_profiles_and_preserves_a_dirty_macro() {
    let mut app = DesktopApp::demo();
    let profile = app.workspace.profiles[1].id;
    let active = app.workspace.active_profile;
    app.execute_search(Command::Profile(profile)).unwrap();
    assert_eq!(app.route, Route::Page(RailPage::Profiles));
    assert_eq!(app.profile_pages.focus_profile, Some(profile));
    assert_eq!(app.workspace.active_profile, active);
    let a = app.workspace.macros[0].id;
    let b = app.workspace.macros[1].id;
    app.execute_search(Command::Macro(a)).unwrap();
    app.macro_editor.draft.as_mut().unwrap().edited.name = "Unfinished edit".into();
    let route = app.route;
    assert!(app.execute_search(Command::Macro(b)).is_err());
    assert_eq!(app.macro_editor.selected, Some(a));
    assert_eq!(app.route, route);
    assert_eq!(
        app.macro_editor.draft.as_ref().unwrap().edited.name,
        "Unfinished edit"
    );
    assert!(
        app.execute_search(Command::Go(Route::Device(
            uuid_nil(),
            DeviceSection::Lighting
        )))
        .is_err()
    );
}
fn uuid_nil() -> DeviceId {
    razinux_core::ProfileId::nil()
}
#[test]
fn all_lighting_off_stages_only_lighting_and_keeps_saved_and_observed_state_unchanged() {
    let mut app = DesktopApp::demo();
    let workspace = app.workspace.clone();
    let before = app
        .backend
        .devices()
        .into_iter()
        .map(|d| (d.id, app.backend.read(d.id).unwrap()))
        .collect::<Vec<_>>();
    app.execute_search(Command::AllLightingOff).unwrap();
    for (id, old) in before {
        assert_eq!(app.backend.read(id).unwrap(), old);
        let next = &app.drafts[&id].edited;
        let mut expected = old.clone();
        for z in &mut expected.lighting_mut().zones {
            z.brightness_pct = 0;
        }
        for l in &mut expected.lighting_mut().layers {
            l.enabled = false;
        }
        assert_eq!(*next, expected);
    }
    assert_eq!(app.workspace, workspace);
    assert!(matches!(
        app.route,
        Route::Device(_, DeviceSection::Lighting)
    ));
    assert!(app.drafts.values().all(|d| !d.has_preview()));
}
#[test]
fn matching_stages_the_source_layer_colour_without_replacing_other_settings_or_the_source() {
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Lighting));
    let source = app.drafts.get_mut(&KEYBOARD_ID).unwrap();
    let layer = source
        .edited
        .lighting_mut()
        .layers
        .iter_mut()
        .rev()
        .find(|l| l.enabled)
        .unwrap();
    layer.color = [11, 22, 33];
    layer.brightness_pct = 72;
    let source_before = source.edited.clone();
    let observed = app.backend.read(MOUSE_ID).unwrap();
    app.execute_search(Command::MatchLighting(KEYBOARD_ID))
        .unwrap();
    assert_eq!(app.drafts[&KEYBOARD_ID].edited, source_before);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), observed);
    for id in [MOUSE_ID, HEADSET_ID] {
        for zone in &app.drafts[&id].edited.lighting().zones {
            assert_eq!(zone.color, [11, 22, 33]);
            assert_eq!(zone.brightness_pct, 72);
        }
    }
}
#[test]
fn palette_cannot_open_over_capture_profile_or_macro_dialogs_or_during_recording() {
    let mut app = DesktopApp::demo();
    assert!(app.open_search());
    assert!(app.search_open);
    app.search_open = false;
    app.capture_pages.open_export();
    assert!(!app.open_search());
    app.capture_pages.close_dialog();
    app.profile_pages
        .open(razinux_gui::ui::screens::profiles::Dialog::New {
            name: String::new(),
            description: String::new(),
            source: Default::default(),
        });
    assert!(!app.open_search());
    app.profile_pages.dialog = None;
    let id = app.workspace.macros[0].id;
    app.macro_editor.select(&app.workspace, id).unwrap();
    app.macro_editor.record(0).unwrap();
    assert!(!app.open_search());
    app.macro_editor.stop_recording(1).unwrap();
    assert!(app.open_search());
}
struct StopFailure(MockBackend);
impl DeviceBackend for StopFailure {
    fn devices(&self) -> Vec<Device> {
        self.0.devices()
    }
    fn read(
        &self,
        id: DeviceId,
    ) -> Result<razinux_core::settings::DeviceSettings, razinux_core::backend::BackendError> {
        self.0.read(id)
    }
    fn apply(
        &mut self,
        id: DeviceId,
        s: &razinux_core::settings::DeviceSettings,
    ) -> Result<razinux_core::backend::ApplyReport, razinux_core::backend::BackendError> {
        self.0.apply(id, s)
    }
    fn preview_lighting(
        &mut self,
        id: DeviceId,
        s: &razinux_core::settings::LightingSettings,
    ) -> Result<(), razinux_core::backend::BackendError> {
        self.0.preview_lighting(id, s)
    }
    fn restore_lighting(
        &mut self,
        id: DeviceId,
    ) -> Result<(), razinux_core::backend::BackendError> {
        self.0.restore_lighting(id)
    }
    fn start_capture(
        &mut self,
        id: DeviceId,
    ) -> Result<razinux_core::capture::CaptureHandle, razinux_core::backend::BackendError> {
        self.0.start_capture(id)
    }
    fn poll_capture(
        &mut self,
        h: razinux_core::capture::CaptureHandle,
        now: u64,
        limit: usize,
    ) -> Result<Vec<razinux_core::workspace::Report>, razinux_core::backend::BackendError> {
        self.0.poll_capture(h, now, limit)
    }
    fn stop_capture(
        &mut self,
        _: razinux_core::capture::CaptureHandle,
    ) -> Result<(), razinux_core::backend::BackendError> {
        Err(razinux_core::backend::BackendError::Busy)
    }
}
#[test]
fn a_failed_navigation_cleanup_does_not_publish_any_of_the_lighting_drafts() {
    let mut app = DesktopApp::demo();
    app.backend = Box::new(StopFailure(MockBackend::new()));
    app.begin_capture(HEADSET_ID, 0).unwrap();
    assert!(app.drafts.is_empty());
    assert!(app.execute_search(Command::AllLightingOff).is_err());
    assert!(app.drafts.is_empty());
    assert!(app.capture.active());
    assert_eq!(app.route, Route::Capture(HEADSET_ID));
}
