use razinux_core::{
    synapse4::{Record, Synapse4File},
    workspace::ProfileBundle,
};
use razinux_service::workspace_repository::{decode_profile, encode_profile};
use std::process::Command;

#[test]
fn vendor_stock_and_changed_exports_round_trip() {
    for (product, model, maximum, direct, stock, edited) in [
        (
            180,
            "Razer Naga V2 HyperSpeed",
            30_000,
            1600,
            include_bytes!("fixtures/hyperspeed-stock-180.synapse4").as_slice(),
            include_bytes!("fixtures/hyperspeed-edited-180.synapse4").as_slice(),
        ),
        (
            148,
            "Razer Orochi V2",
            18_000,
            1800,
            include_bytes!("fixtures/hyperspeed-stock-148.synapse4").as_slice(),
            include_bytes!("fixtures/hyperspeed-edited-148.synapse4").as_slice(),
        ),
        (
            224,
            "Razer Orochi V2",
            18_000,
            1800,
            include_bytes!("fixtures/hyperspeed-stock-224.synapse4").as_slice(),
            include_bytes!("fixtures/hyperspeed-edited-224.synapse4").as_slice(),
        ),
    ] {
        for (changed, bytes) in [(false, stock), (true, edited)] {
            let file = Synapse4File::from_bytes(bytes).unwrap();
            assert_eq!(file.product_id, product);
            let import = file.draft_hyperspeed_mouse_profile(0).unwrap();
            assert_eq!(import.skipped_button_assignments, 0);
            let bundle = import.bundle;
            let mouse = bundle.profile.imported_mice.values().next().unwrap();
            let performance = mouse.performance.as_ref().unwrap();
            let (limits, settings) = mouse.editable_performance().unwrap();
            assert_eq!(mouse.model, model);
            assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
            assert_eq!(limits.dpi.max, maximum);
            assert_eq!(limits.separate_xy, product == 180);
            assert_eq!(performance.dpi, [direct, direct]);
            assert_eq!(
                mouse.sensitivity.as_ref().unwrap().active,
                if changed { 4 } else { 2 }
            );
            assert_eq!(
                performance.visible_dpi_stages,
                [true, !changed, true, true, true]
            );
            let axis_modes = [false, false, false, false, changed];
            assert_eq!(
                performance.independent_dpi_stages.as_deref(),
                if product == 180 {
                    Some(axis_modes.as_slice())
                } else {
                    None
                }
            );
            assert_eq!(
                mouse.sensitivity.as_ref().unwrap().stages[4],
                if changed {
                    [
                        maximum,
                        if product == 180 {
                            maximum - 50
                        } else {
                            maximum
                        },
                    ]
                } else {
                    [6400, 6400]
                }
            );
            assert_eq!(
                (
                    mouse.polling_hz.unwrap(),
                    performance.wireless_polling_hz.unwrap()
                ),
                if changed { (500, 125) } else { (1000, 1000) }
            );
            assert!(settings.valid_for(limits));
            assert_eq!(
                decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
                bundle
            );
        }
    }
}

#[test]
fn orochi_rejects_unrecovered_values() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/hyperspeed-edited-148.synapse4"))
            .unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected decoded reference")
    };
    payload["dpi"]["y"] = 1850.into();
    assert!(file.draft_hyperspeed_mouse_profile(0).is_err());
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!()
    };
    payload["dpi"]["y"] = 1800.into();
    payload["dpiStages"]["stages"][4]["independent"] = true.into();
    assert!(file.draft_hyperspeed_mouse_profile(0).is_err());
}

#[test]
fn cli_prepares_unassigned_vendor_import() {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/hyperspeed-edited-180.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-hyperspeed-mouse")
        .arg(source)
        .arg("1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let bundle: ProfileBundle = decode_profile(&output.stdout).unwrap();
    assert!(bundle.profile.devices.is_empty());
    assert_eq!(
        bundle
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .sensitivity
            .as_ref()
            .unwrap()
            .active,
        4
    );
}
