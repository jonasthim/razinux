use razinux_core::synapse4::{Record, Synapse4File};
use razinux_service::workspace_repository::{decode_profile, encode_profile};
use std::process::Command;

#[test]
fn original_mouse_exports_preserve_saved_performance_unassigned() {
    for (product, model, maximum, direct, stock_active, stock, edited) in [
        (
            103,
            "Razer Naga Trinity",
            16_000,
            1800,
            1,
            include_bytes!("fixtures/legacy-pro-stock-103.synapse4").as_slice(),
            include_bytes!("fixtures/legacy-pro-changed-103.synapse4").as_slice(),
        ),
        (
            122,
            "Razer Viper Ultimate",
            20_000,
            800,
            1,
            include_bytes!("fixtures/legacy-pro-stock-122.synapse4").as_slice(),
            include_bytes!("fixtures/legacy-pro-changed-122.synapse4").as_slice(),
        ),
        (
            124,
            "Razer DeathAdder V2 Pro",
            20_000,
            800,
            2,
            include_bytes!("fixtures/legacy-pro-stock-124.synapse4").as_slice(),
            include_bytes!("fixtures/legacy-pro-changed-124.synapse4").as_slice(),
        ),
        (
            165,
            "Razer Viper V2 Pro",
            30_000,
            800,
            1,
            include_bytes!("fixtures/legacy-pro-stock-165.synapse4").as_slice(),
            include_bytes!("fixtures/legacy-pro-changed-165.synapse4").as_slice(),
        ),
        (
            170,
            "Razer Basilisk V3 Pro",
            30_000,
            1800,
            2,
            include_bytes!("fixtures/legacy-pro-stock-170.synapse4").as_slice(),
            include_bytes!("fixtures/legacy-pro-changed-170.synapse4").as_slice(),
        ),
        (
            185,
            "Razer Basilisk V3 X HyperSpeed",
            18_000,
            1600,
            2,
            include_bytes!("fixtures/legacy-pro-stock-185.synapse4").as_slice(),
            include_bytes!("fixtures/legacy-pro-changed-185.synapse4").as_slice(),
        ),
    ] {
        for (changed, bytes) in [(false, stock), (true, edited)] {
            let file = Synapse4File::from_bytes(bytes).unwrap();
            assert_eq!(file.product_id, product);
            let import = file.draft_legacy_pro_mouse_profile(0).unwrap();
            assert_eq!(
                import.skipped_button_assignments,
                if product == 185 { 2 } else { 0 }
            );
            let bundle = import.bundle;
            let mouse = bundle.profile.imported_mice.values().next().unwrap();
            let performance = mouse.performance.as_ref().unwrap();
            let (limits, settings) = mouse.editable_performance().unwrap();
            assert_eq!(mouse.model, model);
            assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
            assert!(bundle.profile.mouse_macros.is_empty());
            assert_eq!(limits.dpi.max, maximum);
            assert_eq!(limits.separate_xy, product != 185);
            assert_eq!(limits.wireless_polling_hz.is_empty(), product == 103);
            assert_eq!(performance.dpi, [direct, direct]);
            assert_eq!(
                mouse.sensitivity.as_ref().unwrap().active,
                if changed { 4 } else { stock_active }
            );
            assert_eq!(
                performance.visible_dpi_stages,
                [true, !changed, true, true, true]
            );
            assert_eq!(performance.independent_dpi_stages.is_some(), product != 185);
            if let Some(modes) = &performance.independent_dpi_stages {
                assert_eq!(modes, &[false, false, false, false, changed]);
            }
            if changed {
                let y = if product == 185 {
                    maximum
                } else {
                    maximum - 50
                };
                assert_eq!(mouse.sensitivity.as_ref().unwrap().stages[4], [maximum, y]);
            }
            assert_eq!(mouse.polling_hz.unwrap(), if changed { 500 } else { 1000 });
            assert_eq!(
                performance.wireless_polling_hz,
                (product != 103).then_some(if changed { 125 } else { 1000 })
            );
            let brightness = match product {
                103 | 122 => Some(100),
                165 => None,
                _ => Some(33),
            };
            assert_eq!(mouse.brightness.map(|value| value.percent), brightness);
            assert!(settings.valid_for(limits));
            assert_eq!(
                decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
                bundle
            );
        }
    }
}

#[test]
fn imported_transport_and_axis_limits_reject_unmapped_values() {
    let mut trinity =
        Synapse4File::from_bytes(include_bytes!("fixtures/legacy-pro-stock-103.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut trinity.profiles[0] else {
        panic!("expected decoded reference");
    };
    payload["pollingRateWireless"] = 1000.into();
    assert!(trinity.draft_legacy_pro_mouse_profile(0).is_err());

    let mut basilisk =
        Synapse4File::from_bytes(include_bytes!("fixtures/legacy-pro-stock-185.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut basilisk.profiles[0] else {
        panic!("expected decoded reference");
    };
    payload["dpi"]["y"] = 1650.into();
    assert!(basilisk.draft_legacy_pro_mouse_profile(0).is_err());

    let mut ultimate =
        Synapse4File::from_bytes(include_bytes!("fixtures/legacy-pro-stock-122.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut ultimate.profiles[0] else {
        panic!("expected decoded reference");
    };
    payload
        .as_object_mut()
        .unwrap()
        .remove("pollingRateWireless");
    assert!(ultimate.draft_legacy_pro_mouse_profile(0).is_err());
}

#[test]
fn wired_profile_cli_prepares_without_a_wireless_rate() {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/legacy-pro-changed-103.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-legacy-pro-mouse")
        .arg(fixture)
        .arg("1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let bundle = decode_profile(&output.stdout).unwrap();
    let mouse = bundle.profile.imported_mice.values().next().unwrap();
    assert!(bundle.profile.devices.is_empty() && mouse.target.is_none());
    assert_eq!(
        mouse.performance.as_ref().unwrap().wireless_polling_hz,
        None
    );
    assert_eq!(
        mouse.sensitivity.as_ref().unwrap().stages[4],
        [16000, 15950]
    );
}
