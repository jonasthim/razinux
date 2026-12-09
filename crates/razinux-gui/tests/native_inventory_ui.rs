use eframe::egui::{self, RawInput};
use razinux_core::{backend::*, device::*, inventory::*, settings::*};
use razinux_gui::{app::DesktopApp, ui::theme};
struct Fixed(InventoryView);
impl DeviceBackend for Fixed {
    fn inventory(&self) -> Option<&InventoryView> {
        Some(&self.0)
    }
    fn devices(&self) -> Vec<Device> {
        vec![]
    }
    fn read(&self, _: DeviceId) -> Result<DeviceSettings, BackendError> {
        Err(BackendError::NotFound)
    }
    fn apply(&mut self, _: DeviceId, _: &DeviceSettings) -> Result<ApplyReport, BackendError> {
        Err(BackendError::NotFound)
    }
    fn preview_lighting(&mut self, _: DeviceId, _: &LightingSettings) -> Result<(), BackendError> {
        Err(BackendError::PreviewUnavailable)
    }
    fn restore_lighting(&mut self, _: DeviceId) -> Result<(), BackendError> {
        Err(BackendError::PreviewUnavailable)
    }
}
fn labels(view: InventoryView) -> Vec<String> {
    let mut app = DesktopApp::native(Box::new(Fixed(view)));
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let mut labels = vec![];
    for _ in 0..3 {
        let mut out = ctx.run_ui(
            RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        if let Some(tree) = out.platform_output.accesskit_update.as_ref() {
            labels.extend(
                tree.nodes
                    .iter()
                    .filter_map(|(_, n)| n.value().or(n.label()))
                    .map(str::to_owned),
            );
        }
        out.textures_delta.clear();
    }
    labels
}
fn view(phase: InventoryPhase, observed: bool) -> InventoryView {
    InventoryView {
        status: InventoryStatus {
            phase,
            revision: u64::from(observed),
            endpoints: 0,
            observed_ago_ms: observed.then_some(100),
            refreshing: false,
            error: (phase == InventoryPhase::Unavailable)
                .then(|| "fixture discovery failure".into()),
        },
        endpoints: vec![],
    }
}
#[test]
fn native_pending_failure_disabled_and_empty_states_cannot_become_demo_or_healthy_devices() {
    for (phase, observed, expected) in [
        (
            InventoryPhase::Pending,
            false,
            "Waiting for device inventory",
        ),
        (
            InventoryPhase::Disabled,
            false,
            "Device discovery is disabled",
        ),
        (InventoryPhase::Unavailable, false, "Inventory unavailable"),
        (InventoryPhase::Ready, true, "No Razer interfaces found"),
    ] {
        let labels = labels(view(phase, observed));
        assert!(labels.iter().any(|s| s == expected), "{labels:?}");
        for forbidden in [
            "Demo",
            "Scan complete",
            "No supported devices found",
            "All connected capabilities mapped",
            "DeathAdder V3 Pro",
            "Configure",
        ] {
            assert!(
                !labels.iter().any(|s| s == forbidden),
                "{forbidden}: {labels:?}"
            );
        }
    }
}
#[test]
fn reported_interface_is_accessible_escaped_and_has_no_fabricated_configure_action() {
    let mut view = view(InventoryPhase::Ready, true);
    view.endpoints.push(HidEndpoint {
        path: b"/dev/fixture\n\xff".to_vec(),
        vendor_id: 0x1532,
        product_id: 0xffff,
        interface: -1,
        transport: HidTransport::Unknown,
        product: Some("fixture\nname".into()),
    });
    view.status.endpoints = 1;
    let labels = labels(view);
    for expected in [
        "1 Razer HID interface reported",
        "fixture\\nname",
        "1532:ffff · Unknown · interface -1",
        "/dev/fixture\\n\\xff",
        "Recognised only",
    ] {
        assert!(
            labels.iter().any(|s| s == expected),
            "{expected}: {labels:?}"
        );
    }
    for forbidden in [
        "Configure",
        "Demo",
        "Full",
        "1000 Hz",
        "All connected capabilities mapped",
    ] {
        assert!(
            !labels.iter().any(|s| s == forbidden),
            "{forbidden}: {labels:?}"
        );
    }
}
#[test]
fn failed_observation_labels_retained_data_as_cached() {
    let mut v = view(InventoryPhase::Unavailable, true);
    v.endpoints.push(HidEndpoint {
        path: b"/dev/fixture".to_vec(),
        vendor_id: 0x1532,
        product_id: 0xffff,
        interface: 1,
        transport: HidTransport::Unknown,
        product: None,
    });
    v.status.endpoints = 1;
    let labels = labels(v);
    for expected in [
        "Inventory unavailable",
        "Last successful observation (cached)",
        "fixture discovery failure",
    ] {
        assert!(labels.iter().any(|s| s == expected), "{labels:?}");
    }
    assert!(!labels.iter().any(|s| s == "No Razer interfaces found"));
}
