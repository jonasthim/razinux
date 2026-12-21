use razinux_core::{
    synapse4::Synapse4File,
    workspace::{ImportConflict, Workspace, WorkspaceEdit},
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

fn reference(kind: &str, product: u32) -> Synapse4File {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/older-mouse-{kind}-{product}.synapse4"
    ));
    Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn older_mouse_saved_performance_matches_the_original_renderer_and_writer() {
    let standard = &[125, 500, 1000][..];
    let atheris = &[250, 500, 1000][..];
    let hyper = &[125, 500, 1000, 2000, 4000][..];
    let high = &[125, 500, 1000, 2000, 4000, 8000][..];
    let models = [
        (98, "Razer Atheris", 200, 7200, 100, false, atheris, atheris),
        (
            106,
            "D.VA Razer Abyssus Elite",
            200,
            7200,
            100,
            false,
            standard,
            &[][..],
        ),
        (
            107,
            "Razer Abyssus Essential",
            200,
            7200,
            100,
            false,
            standard,
            &[][..],
        ),
        (
            112,
            "Razer Lancehead Wireless",
            100,
            16000,
            50,
            true,
            standard,
            standard,
        ),
        (
            115,
            "Razer Mamba Wireless",
            100,
            16000,
            50,
            true,
            standard,
            standard,
        ),
        (
            116,
            "Razer Abyssus Lite",
            200,
            6400,
            100,
            false,
            standard,
            &[][..],
        ),
        (
            117,
            "Razer Turret Mouse Xbox One Edition",
            100,
            16000,
            50,
            true,
            standard,
            standard,
        ),
        (
            128,
            "Razer Pro Click",
            100,
            16000,
            50,
            false,
            standard,
            standard,
        ),
        (
            131,
            "Razer Basilisk X HyperSpeed",
            100,
            16000,
            50,
            false,
            standard,
            standard,
        ),
        (
            134,
            "Razer Basilisk Ultimate",
            100,
            20000,
            50,
            true,
            standard,
            standard,
        ),
        (
            154,
            "Razer Pro Click Mini",
            200,
            12000,
            50,
            false,
            standard,
            standard,
        ),
        (
            156,
            "Razer DeathAdder V2 X HyperSpeed",
            200,
            14000,
            100,
            false,
            standard,
            standard,
        ),
        (
            158,
            "Razer Viper Mini Signature Edition",
            100,
            30000,
            50,
            true,
            standard,
            hyper,
        ),
        (
            161,
            "Razer DeathAdder V2 Lite",
            200,
            8500,
            100,
            false,
            standard,
            &[][..],
        ),
        (
            204,
            "Razer Basilisk V3 Pro 35K",
            100,
            35000,
            1,
            true,
            standard,
            standard,
        ),
        (
            211,
            "Razer Basilisk Mobile",
            100,
            18000,
            50,
            false,
            standard,
            standard,
        ),
        (
            214,
            "Razer Basilisk V3 Pro 35K Phantom Green Edition",
            100,
            35000,
            1,
            true,
            standard,
            standard,
        ),
        (
            218,
            "Razer Cobra HyperSpeed",
            100,
            26000,
            50,
            true,
            standard,
            standard,
        ),
        (
            222,
            "Razer Viper V3 Pro SE",
            100,
            35000,
            1,
            true,
            standard,
            standard,
        ),
        (
            231,
            "Razer Naga V3 Pro",
            100,
            50000,
            1,
            true,
            standard,
            standard,
        ),
        (
            239,
            "Razer DeathAdder V4 Pro Carbon Fiber Edition",
            100,
            50000,
            1,
            true,
            high,
            high,
        ),
        (
            203,
            "Razer Basilisk V3 35K",
            100,
            35000,
            1,
            true,
            standard,
            &[][..],
        ),
        (221, "Razer Krakoff", 100, 45000, 1, true, high, high),
        (
            226,
            "Razer Basilisk V4 Pro",
            100,
            50000,
            1,
            true,
            high,
            high,
        ),
        (
            235,
            "Razer Basilisk V4 HyperSpeed",
            100,
            33000,
            1,
            true,
            high,
            standard,
        ),
        (
            45061,
            "Razer Viper V4 HyperSpeed",
            100,
            33000,
            1,
            true,
            high,
            standard,
        ),
        (
            45063,
            "Razer DeathAdder V4 HyperSpeed",
            100,
            33000,
            1,
            true,
            high,
            standard,
        ),
        (
            45066,
            "Razer Basilisk V3 Pro 35K - Xbox 25 Anniversary Edition",
            100,
            35000,
            1,
            true,
            standard,
            standard,
        ),
        (
            2594,
            "Razer Turret Mouse Gears Of War 5 Edition",
            100,
            16000,
            50,
            true,
            standard,
            standard,
        ),
    ];
    for (product, name, min, max, step, separate, wired, wireless) in models {
        let source = reference("stock", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let reference_edit = reference("editor", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let (&device, mouse) = source.profile.imported_mice.first_key_value().unwrap();
        assert_eq!(mouse.model, name);
        assert_eq!(mouse.source_product_id, Some(product));
        assert!(mouse.target.is_none() && source.profile.devices.is_empty());
        assert_eq!(
            mouse.editable_lighting().is_some(),
            matches!(
                product,
                89 | 106
                    | 107
                    | 112
                    | 115
                    | 116
                    | 117
                    | 134
                    | 161
                    | 203
                    | 204
                    | 211
                    | 214
                    | 218
                    | 221
                    | 226
                    | 231
                    | 235
                    | 2594
                    | 45066
            )
        );
        assert_eq!(
            source.profile.paired_layer_hold_layout(device).is_some(),
            matches!(
                product,
                89 | 98
                    | 106
                    | 107
                    | 112
                    | 115
                    | 116
                    | 117
                    | 128
                    | 131
                    | 134
                    | 154
                    | 156
                    | 158
                    | 161
                    | 203
                    | 204
                    | 211
                    | 214
                    | 218
                    | 221
                    | 222
                    | 226
                    | 231
                    | 235
                    | 239
                    | 2594
                    | 45061
                    | 45063
                    | 45066
            )
        );
        let (limits, baseline) = mouse.editable_performance().unwrap();
        assert_eq!(
            (limits.dpi.min, limits.dpi.max, limits.dpi.step),
            (min, max, step)
        );
        assert_eq!(limits.separate_xy, separate);
        assert_eq!(limits.polling_hz, wired);
        assert_eq!(limits.wireless_polling_hz, wireless);
        assert_eq!(limits.minimum_visible_stages, Some(2));
        let edited = reference_edit
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .editable_performance()
            .unwrap()
            .1;
        assert_eq!(edited.sensitivity.active, 4);
        assert_eq!(
            edited.sensitivity.stages[4],
            [max - step, if separate { max } else { max - step }]
        );
        assert_eq!(
            edited.dual_rate.as_ref().unwrap().visible_dpi_stages,
            [true, false, true, true, true]
        );
        assert!(baseline.permits_edit(&edited, limits));
        if !wireless.is_empty() {
            assert_ne!(baseline.polling_hz, edited.polling_hz);
            let before = baseline.dual_rate.as_ref().unwrap().wireless_polling_hz;
            let after = edited.dual_rate.as_ref().unwrap().wireless_polling_hz;
            assert_ne!(before, after);
            assert_ne!(after, Some(edited.polling_hz));
        }
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(source.clone(), ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected: baseline.clone(),
                edited: edited.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(
            reopened.profile.imported_mice[&device]
                .editable_performance()
                .unwrap()
                .1,
            edited
        );
        assert_eq!(reopened.profile.mouse_buttons, source.profile.mouse_buttons);
        assert_eq!(reopened.profile.mouse_keys, source.profile.mouse_keys);
        assert_eq!(reopened.profile.devices, source.profile.devices);

        let mut visibility = baseline.clone();
        visibility.sensitivity.active = 4;
        for (index, visible, applied) in [
            (4, false, true),
            (0, false, true),
            (2, false, true),
            (1, false, false),
            (3, false, false),
            (4, true, true),
            (0, true, true),
        ] {
            assert_eq!(
                visibility.set_stage_visibility(limits, index, visible),
                applied
            );
        }
        let measured = reference("stage-visibility", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        assert_eq!(
            visibility,
            measured
                .profile
                .imported_mice
                .values()
                .next()
                .unwrap()
                .editable_performance()
                .unwrap()
                .1
        );
    }
}

#[test]
fn lancehead_numeric_dpi_is_finer_than_its_slider() {
    let source = reference("editor", 89)
        .draft_legacy_pro_mouse_profile(0)
        .unwrap()
        .bundle;
    let exact = reference("number-editor", 89)
        .draft_legacy_pro_mouse_profile(0)
        .unwrap()
        .bundle;
    let (&device, mouse) = source.profile.imported_mice.first_key_value().unwrap();
    let (limits, baseline) = mouse.editable_performance().unwrap();
    let edited = exact
        .profile
        .imported_mice
        .values()
        .next()
        .unwrap()
        .editable_performance()
        .unwrap()
        .1;
    assert_eq!(mouse.model, "Razer Lancehead");
    assert_eq!(mouse.source_product_id, Some(89));
    assert_eq!(limits.dpi.step, 1);
    assert_eq!(limits.dpi_slider_step, Some(100));
    assert_eq!(baseline.sensitivity.stages[4], [15900, 16000]);
    assert_eq!(edited.sensitivity.stages[4], [15949, 16000]);
    let mut expected = baseline.clone();
    expected.sensitivity.stages[4][0] = 15949;
    assert_eq!(expected, edited);
    assert!(baseline.permits_edit(&edited, limits));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(source, ImportConflict::Reject)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: baseline,
            edited: edited.clone(),
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    assert_eq!(
        reopened.profile.imported_mice[&device]
            .editable_performance()
            .unwrap()
            .1,
        edited
    );
    let stock = reference("stock", 89)
        .draft_legacy_pro_mouse_profile(0)
        .unwrap()
        .bundle;
    let (_, mut visibility) = stock
        .profile
        .imported_mice
        .values()
        .next()
        .unwrap()
        .editable_performance()
        .unwrap();
    visibility.sensitivity.active = 4;
    for (index, visible, applied) in [
        (4, false, true),
        (0, false, true),
        (2, false, true),
        (1, false, false),
        (3, false, false),
        (4, true, true),
        (0, true, true),
    ] {
        assert_eq!(
            visibility.set_stage_visibility(limits, index, visible),
            applied
        );
    }
    let measured = reference("stage-visibility", 89)
        .draft_legacy_pro_mouse_profile(0)
        .unwrap()
        .bundle;
    assert_eq!(
        visibility,
        measured
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .editable_performance()
            .unwrap()
            .1
    );
}

#[test]
fn turret_receiver_polling_can_be_initially_absent() {
    let source = reference("stock", 117)
        .draft_legacy_pro_mouse_profile(0)
        .unwrap()
        .bundle;
    let (&device, mouse) = source.profile.imported_mice.first_key_value().unwrap();
    let (limits, baseline) = mouse.editable_performance().unwrap();
    assert!(limits.wireless_polling_optional);
    assert_eq!(
        baseline.dual_rate.as_ref().unwrap().wireless_polling_hz,
        None
    );
    let mut edited = baseline.clone();
    edited.dual_rate.as_mut().unwrap().wireless_polling_hz = Some(125);
    assert!(baseline.permits_edit(&edited, limits));
    assert!(!edited.permits_edit(&baseline, limits));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(source, ImportConflict::Reject)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: baseline,
            edited: edited.clone(),
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    assert_eq!(
        reopened.profile.imported_mice[&device]
            .editable_performance()
            .unwrap()
            .1,
        edited
    );
}

#[test]
fn carbon_fiber_variant_retains_independent_high_polling_preferences() {
    let source = reference("editor", 239)
        .draft_legacy_pro_mouse_profile(0)
        .unwrap()
        .bundle;
    let bytes = include_bytes!("fixtures/newer-mouse-high-polling-editor-239.synapse4");
    let reference = Synapse4File::from_bytes(bytes)
        .unwrap()
        .draft_legacy_pro_mouse_profile(0)
        .unwrap()
        .bundle;
    let (&device, mouse) = source.profile.imported_mice.first_key_value().unwrap();
    let (limits, baseline) = mouse.editable_performance().unwrap();
    let high = reference
        .profile
        .imported_mice
        .values()
        .next()
        .unwrap()
        .editable_performance()
        .unwrap()
        .1;
    let mut expected = baseline.clone();
    expected.polling_hz = 8000;
    expected.dual_rate.as_mut().unwrap().wireless_polling_hz = Some(4000);
    assert_eq!(expected, high);
    assert!(baseline.permits_edit(&high, limits));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(source, ImportConflict::Reject)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: baseline,
            edited: high.clone(),
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    assert_eq!(
        reopened.profile.imported_mice[&device]
            .editable_performance()
            .unwrap()
            .1,
        high
    );
}

#[test]
fn modern_mouse_high_wired_and_receiver_rates_match_original_exports() {
    for (product, wireless) in [
        (221, 4000),
        (226, 4000),
        (235, 500),
        (45061, 500),
        (45063, 500),
    ] {
        let source = reference("editor", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let exact = reference("high-polling-editor", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let (&device, mouse) = source.profile.imported_mice.first_key_value().unwrap();
        let (limits, baseline) = mouse.editable_performance().unwrap();
        let high = exact
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .editable_performance()
            .unwrap()
            .1;
        let mut expected = baseline.clone();
        expected.polling_hz = 8000;
        expected.dual_rate.as_mut().unwrap().wireless_polling_hz = Some(wireless);
        assert_eq!(expected, high);
        assert!(baseline.permits_edit(&high, limits));
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(source, ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected: baseline,
                edited: high.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(
            reopened.profile.imported_mice[&device]
                .editable_performance()
                .unwrap()
                .1,
            high
        );
    }
}
