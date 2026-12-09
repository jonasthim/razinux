use eframe::{Storage, egui};
use razinux_core::{
    backend::DeviceBackend,
    mock::{MOUSE_ID, MockBackend},
};
use razinux_gui::{
    app::DesktopApp,
    preferences::UiPreferences,
    ui::{state::*, theme::Accent},
};
use std::collections::BTreeMap;
#[derive(Default)]
struct Memory(BTreeMap<String, String>);
impl Storage for Memory {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.into(), value);
    }
    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }
    fn flush(&mut self) {}
}
#[test]
fn accent_preferences_round_trip_through_the_actual_desktop_save_and_restore_path() {
    for accent in Accent::ALL {
        let ctx = egui::Context::default();
        DesktopApp::configure(&ctx);
        let mut app = DesktopApp::demo();
        app.set_ui_accent(accent, &ctx);
        let mut store = Memory::default();
        eframe::App::save(&mut app, &mut store);
        let mut reopened = DesktopApp::demo();
        reopened.restore_preferences(Some(&store));
        assert_eq!(reopened.preferences.accent(), accent);
        assert_eq!(ctx.global_style().visuals.hyperlink_color, accent.color());
        assert_eq!(ctx.global_style().visuals.selection.bg_fill, accent.tint());
    }
}
#[test]
fn unknown_accent_preferences_remain_unchanged_until_an_explicit_selection() {
    let mut store = Memory::default();
    store.set_string("razinux.theme.accent", "unknown-future-value".into());
    let mut pref = UiPreferences::load(Some(&store));
    assert!(pref.error().is_some());
    pref.save(&mut store);
    assert_eq!(
        store.get_string("razinux.theme.accent").as_deref(),
        Some("unknown-future-value")
    );
    pref.set_accent(Accent::Coral);
    assert!(pref.error().is_none());
    pref.save(&mut store);
    assert_eq!(
        store.get_string("razinux.theme.accent").as_deref(),
        Some("coral")
    );
}
#[test]
fn changing_ui_accent_does_not_change_configured_device_lighting_or_draft_intent() {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
    let before = app.backend.read(MOUSE_ID).unwrap();
    let draft = app.drafts[&MOUSE_ID].edited.clone();
    let workspace = app.workspace.clone();
    app.set_ui_accent(Accent::Cyan, &ctx);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), before);
    assert_eq!(app.drafts[&MOUSE_ID].edited, draft);
    assert_eq!(app.workspace, workspace);
    assert_eq!(before, MockBackend::new().read(MOUSE_ID).unwrap());
}
