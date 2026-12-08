use eframe::Storage;
use razinux_core::{
    backend::*,
    device::*,
    mock::{HEADSET_ID, MOUSE_ID, MockBackend},
    settings::*,
};
use razinux_gui::ui::screens::home::*;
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
fn view_preference_survives_storage_and_defaults_without_it() {
    let mut storage = Memory::default();
    HomeView::List.save(&mut storage);
    assert_eq!(HomeView::load(Some(&storage)), HomeView::List);
    HomeView::Tile.save(&mut storage);
    assert_eq!(HomeView::load(Some(&storage)), HomeView::Tile);
    assert_eq!(HomeView::load(None), HomeView::Tile);
}
#[test]
fn home_inventory_omits_disconnected_devices_without_losing_backend_identity() {
    let mut backend = MockBackend::new();
    backend.set_connected(MOUSE_ID, false).unwrap();
    let gear = inventory(&backend);
    assert_eq!(gear.len(), 2);
    assert!(
        gear.iter()
            .all(|g| g.device.connected && g.device.id != MOUSE_ID)
    );
    assert_eq!(backend.devices().len(), 3);
}
#[test]
fn active_summary_uses_current_capabilities_and_axis_values() {
    let backend = MockBackend::new();
    let mut device = backend
        .devices()
        .into_iter()
        .find(|d| d.id == MOUSE_ID)
        .unwrap();
    let mut settings = backend.read(MOUSE_ID).unwrap();
    let DeviceSettings::Mouse(s) = &mut settings else {
        panic!()
    };
    s.sensitivity.separate_xy = true;
    s.sensitivity.stages[s.sensitivity.active] = [2000, 1500];
    s.polling_hz = 4000;
    s.lighting.zones[0].effect = Effect::Breathing;
    assert_eq!(
        active_summary(&device, &settings),
        "2000 × 1500 DPI · 4000 Hz · Breathing"
    );
    device
        .capabilities
        .insert(Capability::Sensitivity, CapLevel::NotYet);
    assert_eq!(active_summary(&device, &settings), "4000 Hz · Breathing");
}
#[test]
fn mapping_help_is_derived_from_the_first_unmapped_capability() {
    let backend = MockBackend::new();
    let mut gear = inventory(&backend);
    assert_eq!(first_unmapped(&gear), Some((HEADSET_ID, Capability::Audio)));
    gear[0]
        .device
        .capabilities
        .insert(Capability::Buttons, CapLevel::NotYet);
    assert_eq!(first_unmapped(&gear), Some((MOUSE_ID, Capability::Buttons)));
}
#[test]
fn setup_checks_mark_demo_results_and_never_offer_invented_input_or_service_commands() {
    let mut backend = MockBackend::new();
    let report = backend.setup_checks().unwrap();
    assert!(report.demonstration);
    assert_eq!(report.checks.len(), 3);
    let policy = report
        .checks
        .iter()
        .find(|c| c.kind == SetupKind::UsbPolicy)
        .unwrap();
    assert_eq!(
        policy.command.as_deref(),
        Some("razinux-setup check-access")
    );
    for check in report
        .checks
        .iter()
        .filter(|c| c.kind != SetupKind::UsbPolicy)
    {
        assert_eq!(check.state, CheckState::NotYet);
        assert!(check.command.is_none());
    }
}
