use razinux_core::{
    synapse4::{Record, Synapse4File},
    workspace::{
        ImportConflict, NagaV2WheelMode, SavedNagaV2WheelDirection, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_profile, decode_workspace, encode_workspace};
use serde_json::json;
use std::{path::Path, process::Command};

const FIXTURE: &[u8] = include_bytes!("fixtures/naga-v2-pro-wheel.synapse4");

#[test]
fn naga_v2_wheel_matches_reference_and_survives_workspace_edits() {
    use NagaV2WheelMode::{Adaptive, Custom, Distinct, Fine, Smooth, Standard};

    let file = Synapse4File::from_bytes(FIXTURE).unwrap();
    let modes = [Standard, Distinct, Fine, Adaptive, Smooth, Custom];
    let expected_active = [Standard, Distinct, Custom, Standard, Smooth, Standard];
    assert_eq!(file.profiles.len(), expected_active.len());
    let mut workspace = Workspace::default();
    let mut imported = Vec::new();
    for (index, active_mode) in expected_active.into_iter().enumerate() {
        let Record::Decoded { payload, .. } = &file.profiles[index] else {
            panic!("Invalid reference record {index}");
        };
        let import = file.draft_naga_v2_pro_profile(index).unwrap();
        let draft = import.bundle;
        assert_eq!(import.skipped_button_assignments, 0);
        assert!(draft.profile.devices.is_empty());
        let (&device, mouse) = draft.profile.imported_mice.first_key_value().unwrap();
        assert!(!mouse.is_naga());
        assert_eq!(mouse.model, "Razer Naga V2 Pro");
        assert_eq!(mouse.target, None);
        assert_eq!(mouse.displayed_dpi(), Some([1600, 1600]));
        assert_eq!(mouse.polling_hz.unwrap(), 1000);
        assert_eq!(
            mouse
                .performance
                .as_ref()
                .unwrap()
                .wireless_polling_hz
                .unwrap(),
            1000
        );
        assert_eq!(mouse.brightness.unwrap().percent, 33);

        let wheel = mouse.naga_v2_wheel.as_ref().unwrap();
        assert_eq!(wheel.active_mode, active_mode);
        assert_eq!(
            wheel
                .modes
                .iter()
                .map(|stage| stage.mode)
                .collect::<Vec<_>>(),
            modes
        );
        assert_eq!(wheel.modes.last().unwrap().enabled, matches!(index, 2 | 3));
        assert_eq!(wheel.acceleration, index == 1);
        assert_eq!(wheel.high_resolution, index == 5);
        assert_eq!(wheel.browser_detection, index == 5);
        assert_eq!(wheel.browsing_apps.len(), usize::from(index == 5));
        if let [app] = wheel.browsing_apps.as_slice() {
            assert_eq!(app.name, "Example Browser");
            assert_eq!(app.path, "C:/Example/Browser.exe");
        }
        assert_eq!(wheel.custom.linked, index != 2);
        let reference = &payload["scrollWheelStages"]["scrollWheelStages"][5];
        for (direction, key) in [
            (&wheel.custom.up, "upDirection"),
            (&wheel.custom.down, "downDirection"),
        ] {
            let retained: SavedNagaV2WheelDirection =
                serde_json::from_value(reference[key].clone()).unwrap();
            assert_eq!(*direction, retained);
        }
        if index == 2 {
            assert_eq!((wheel.custom.up.tension, wheel.custom.up.steps), (0, 8));
            assert_eq!(
                (wheel.custom.down.tension, wheel.custom.down.steps),
                (100, 96)
            );
            assert_eq!(wheel.custom.up.coordinates.middle.y.as_u64(), Some(75));
        }

        let (_, expected) = mouse.editable_performance().unwrap();
        let profile = workspace
            .import_profile(draft.clone(), ImportConflict::Reject)
            .unwrap();
        let mut edited = expected.clone();
        edited.polling_hz = 125;
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected,
                edited,
            })
            .unwrap();
        let mut wanted = draft;
        wanted
            .profile
            .imported_mice
            .get_mut(&device)
            .unwrap()
            .polling_hz = Some(125);
        imported.push((profile, wanted));
    }

    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    for (profile, wanted) in imported {
        assert_eq!(reopened.export_profile(profile).unwrap(), wanted);
    }
}

#[test]
fn naga_v2_wheel_rejects_bad_modes_and_protects_device_identity() {
    let mut file = Synapse4File::from_bytes(FIXTURE).unwrap();
    assert!(file.draft_unbound_naga_wired_profile(0, false).is_err());
    file.product_id = 143;
    assert!(file.draft_naga_v2_pro_profile(0).is_err());
    file.product_id = 167;

    let mut draft = file.draft_naga_v2_pro_profile(0).unwrap().bundle;
    let mouse = draft.profile.imported_mice.values_mut().next().unwrap();
    mouse.model = "Razer Naga Pro".to_owned();
    mouse.performance = None;
    assert!(draft.validate().is_err());

    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("Invalid reference record");
    };
    payload["mappings"] = json!([{}]);
    payload["sidePanelMappings"]["12ButtonSide"] = json!([{}, {}]);
    assert_eq!(
        file.draft_naga_v2_pro_profile(0)
            .unwrap()
            .skipped_button_assignments,
        3
    );

    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!();
    };
    payload["scrollWheelStages"]["activeStage"] = json!("SW_CUSTOM");
    assert!(file.draft_naga_v2_pro_profile(0).is_err());

    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!();
    };
    payload["scrollWheelStages"]["activeStage"] = json!("SW_STANDARD");
    payload["scrollWheelStages"]["scrollWheelStages"][1]["id"] = json!("SW_STANDARD");
    assert!(file.draft_naga_v2_pro_profile(0).is_err());
}

#[test]
fn naga_v2_cli_prepares_numbered_unassigned_profile() {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/naga-v2-pro-wheel.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .args(["prepare-synapse4-naga-v2-pro"])
        .arg(fixture)
        .arg("3")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let profile = decode_profile(&output.stdout).unwrap().profile;
    assert_eq!(profile.name, "Naga V2 Pro independent Custom");
    assert!(profile.devices.is_empty());
    let wheel = profile
        .imported_mice
        .values()
        .next()
        .unwrap()
        .naga_v2_wheel
        .as_ref()
        .unwrap();
    assert_eq!(wheel.active_mode, NagaV2WheelMode::Custom);
    assert!(!wheel.custom.linked);
}

#[test]
fn naga_v2_wheel_preserves_dragged_coordinates_and_ordered_modes() {
    use NagaV2WheelMode::{Adaptive, Custom, Distinct, Fine, Smooth, Standard};

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-v2-pro-wheel-editor.synapse4"))
            .unwrap();
    let mut workspace = Workspace::default();
    let mut saved = Vec::new();
    for (index, record) in file.profiles.iter().enumerate() {
        let Record::Decoded { payload, .. } = record else {
            panic!("Invalid renderer-edited reference record {index}");
        };
        let bundle = file.draft_naga_v2_pro_profile(index).unwrap().bundle;
        let wheel = bundle
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .naga_v2_wheel
            .as_ref()
            .unwrap();
        if index < 2 {
            assert_eq!(wheel.active_mode, Custom);
            let custom = wheel.custom.compile_device_mode().unwrap();
            assert_eq!(custom.metadata().linked, index == 1);
            assert_eq!(
                custom.generator().points,
                if index == 0 { [48, 19, 3] } else { [38, 38, 3] },
            );
            let curves = &payload["scrollWheelStages"]["scrollWheelStages"][5];
            for (direction, key, midpoint) in [
                (
                    &wheel.custom.up,
                    "upDirection",
                    if index == 0 { 260 } else { 362 },
                ),
                (
                    &wheel.custom.down,
                    "downDirection",
                    if index == 0 { 370 } else { 158 },
                ),
            ] {
                assert_eq!(direction.coordinates.middle.x.as_u64(), Some(midpoint));
                assert_eq!(
                    serde_json::to_value(&direction.coordinates.middle).unwrap()["id"],
                    "pMid"
                );
                let expected: SavedNagaV2WheelDirection =
                    serde_json::from_value(curves[key].clone()).unwrap();
                assert_eq!(*direction, expected);
            }
        } else {
            assert_eq!(wheel.active_mode, Distinct);
            assert_eq!(
                wheel
                    .modes
                    .iter()
                    .map(|stage| stage.mode)
                    .collect::<Vec<_>>(),
                [Standard, Fine, Adaptive, Smooth, Distinct, Custom]
            );
        }
        use razinux_protocol::haptic_wheel25::Preset;
        let device_modes = wheel.device_modes().unwrap();
        assert_eq!(
            device_modes.active(),
            if index < 2 {
                Preset::Custom
            } else {
                Preset::Distinct
            }
        );
        let stock = [
            Preset::Standard,
            Preset::Distinct,
            Preset::Fine,
            Preset::Adaptive,
            Preset::Smooth,
            Preset::Custom,
        ];
        let reordered = [
            Preset::Standard,
            Preset::Fine,
            Preset::Adaptive,
            Preset::Smooth,
            Preset::Distinct,
        ];
        assert_eq!(
            device_modes.presets(),
            if index < 2 {
                stock.as_slice()
            } else {
                reordered.as_slice()
            }
        );
        let id = workspace
            .import_profile(bundle.clone(), ImportConflict::Reject)
            .unwrap();
        saved.push((id, bundle));
    }
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    for (id, bundle) in saved {
        assert_eq!(reopened.export_profile(id).unwrap(), bundle);
    }
}

#[test]
fn saved_naga_v2_wheel_edits_match_reference_and_save_atomically() {
    use NagaV2WheelMode::{Adaptive, Custom, Distinct, Fine, Smooth, Standard};
    use razinux_core::workspace::NagaV2WheelDirection::{Down, Up};

    let file = Synapse4File::from_bytes(FIXTURE).unwrap();
    let mut workspace = Workspace::default();
    let bundle = file.draft_naga_v2_pro_profile(0).unwrap().bundle;
    let device = *bundle.profile.imported_mice.first_key_value().unwrap().0;
    let profile = workspace
        .import_profile(bundle, ImportConflict::Reject)
        .unwrap();
    let (limits, expected) = workspace.profiles[0].imported_mice[&device]
        .editable_performance()
        .unwrap();
    let mut edited = expected.clone();
    let wheel = edited.naga_v2_wheel.as_mut().unwrap();
    wheel.select_mode(Custom);
    assert_eq!(wheel.active_mode, Standard);
    wheel.select_mode(Distinct);
    wheel.enable_mode(1, false);
    assert_eq!(wheel.active_mode, Fine);
    wheel.enable_mode(1, true);
    assert_eq!(wheel.active_mode, Fine);
    wheel.select_mode(Smooth);
    wheel.enable_mode(4, false);
    assert_eq!(wheel.active_mode, Standard);
    for index in 1..wheel.modes.len() {
        wheel.enable_mode(index, false);
    }
    wheel.enable_mode(0, false);
    assert!(wheel.modes[0].enabled);
    assert_eq!(wheel.active_mode, Standard);
    wheel.enable_mode(1, true);
    wheel.select_mode(Distinct);
    wheel.move_mode(1, 4);
    assert_eq!(wheel.active_mode, Distinct);
    assert_eq!(
        wheel
            .modes
            .iter()
            .map(|stage| stage.mode)
            .collect::<Vec<_>>(),
        [Standard, Fine, Adaptive, Smooth, Distinct, Custom]
    );

    let original = wheel.custom.clone();
    wheel.custom.set_linked(false, &original);
    wheel.custom.set_tension(Up, 55);
    wheel.custom.set_steps(Down, 80);
    assert_eq!((wheel.custom.up.tension, wheel.custom.down.steps), (55, 80));
    wheel.custom.set_linked(true, &original);
    assert_eq!(
        (wheel.custom.up.tension, wheel.custom.down.tension),
        (55, original.up.tension)
    );
    wheel.custom.set_tension(Up, 60);
    assert_eq!(
        (wheel.custom.up.tension, wheel.custom.down.tension),
        (60, 60)
    );

    assert!(expected.permits_edit(&edited, limits));
    let mut injected = edited.clone();
    injected.naga_v2_wheel = None;
    assert!(!expected.permits_edit(&injected, limits));
    workspace
        .edit(WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: expected.clone(),
            edited: edited.clone(),
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    let mouse = &reopened.profiles[0].imported_mice[&device];
    assert_eq!(mouse.editable_performance().unwrap().1, edited);
    assert!(mouse.target.is_none());
    assert!(
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected,
                edited
            })
            .is_err()
    );
}

#[test]
fn naga_v2_wheel_curve_drags_match_reference_coordinates() {
    use razinux_core::workspace::{
        NagaV2WheelDirection::{Down, Up},
        NagaV2WheelPointId,
    };

    #[derive(serde::Deserialize)]
    struct Gesture {
        linked: bool,
        point: NagaV2WheelPointId,
        x: f64,
        y: f64,
        up: [[f64; 2]; 5],
        down: [[f64; 2]; 5],
    }
    let gestures: Vec<Gesture> =
        serde_json::from_slice(include_bytes!("fixtures/naga-v2-pro-wheel-gestures.json")).unwrap();
    assert_eq!(gestures.len(), 16);
    let file = Synapse4File::from_bytes(FIXTURE).unwrap();
    let source = file.draft_naga_v2_pro_profile(2).unwrap().bundle.profile;
    let baseline = &source
        .imported_mice
        .values()
        .next()
        .unwrap()
        .naga_v2_wheel
        .as_ref()
        .unwrap()
        .custom;
    for (index, gesture) in gestures.into_iter().enumerate() {
        let mut curve = baseline.clone();
        curve.set_linked(gesture.linked, baseline);
        curve.move_point(Up, gesture.point, gesture.x, gesture.y);
        for (direction, expected) in [(Up, gesture.up), (Down, gesture.down)] {
            for ((point, label), coords) in NagaV2WheelPointId::POINTS.into_iter().zip(expected) {
                let actual = curve
                    .direction(direction)
                    .coordinates
                    .point(point)
                    .position();
                assert!(
                    (actual[0] - coords[0]).abs() < 1e-8 && (actual[1] - coords[1]).abs() < 1e-8,
                    "{index} {direction:?} {label}: {actual:?} != {coords:?}"
                );
            }
        }
    }
}

#[test]
fn naga_v2_browsing_mode_targets_match_the_reference_foreground_policy() {
    use razinux_core::workspace::NagaV2BrowserEvent;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Case {
        name: String,
        event: String,
        app: String,
        detection: bool,
        high_resolution: bool,
        apps: Vec<razinux_core::workspace::SavedNagaV2WheelApp>,
        desired: Option<bool>,
    }

    let cases: Vec<Case> =
        serde_json::from_str(include_str!("fixtures/naga-v2-browser-policy.json")).unwrap();
    assert_eq!(cases.len(), 19);
    let mut profile = Synapse4File::from_bytes(FIXTURE)
        .unwrap()
        .draft_naga_v2_pro_profile(5)
        .unwrap()
        .bundle
        .profile;
    let saved = profile
        .imported_mice
        .values_mut()
        .next()
        .unwrap()
        .naga_v2_wheel
        .as_mut()
        .unwrap();
    for case in cases {
        saved.browser_detection = case.detection;
        saved.high_resolution = case.high_resolution;
        saved.browsing_apps = case.apps;
        let event = match case.event.as_str() {
            "focus" => NagaV2BrowserEvent::ForegroundProcess(&case.app),
            "enable" | "disable" => NagaV2BrowserEvent::PreferenceSaved,
            other => panic!("Unknown event {other}"),
        };
        assert_eq!(
            saved.browser_mode_target(event),
            case.desired,
            "{}",
            case.name
        );
    }
}

#[test]
fn saved_browser_apps_replay_reference_edits_and_reopen() {
    use razinux_core::workspace::{NagaV2BrowserAppError, SavedNagaV2WheelApp};

    #[derive(serde::Deserialize)]
    #[serde(tag = "action", rename_all = "snake_case")]
    enum Edit {
        Add {
            paths: Vec<String>,
            dispatched: bool,
            after: Vec<SavedNagaV2WheelApp>,
        },
        Remove {
            index: usize,
            after: Vec<SavedNagaV2WheelApp>,
        },
    }

    let cases: Vec<Edit> =
        serde_json::from_str(include_str!("fixtures/naga-v2-browser-list.json")).unwrap();
    assert_eq!(cases.len(), 8);
    let input = Synapse4File::from_bytes(FIXTURE).unwrap();
    let bundle = input.draft_naga_v2_pro_profile(0).unwrap().bundle;
    let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
    let (_, expected) = mouse.editable_performance().unwrap();
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle, ImportConflict::Reject)
        .unwrap();
    let mut edited = expected.clone();
    let wheel = edited.naga_v2_wheel.as_mut().unwrap();
    wheel.browser_detection = true;
    assert_eq!(
        wheel.add_browsing_app(r"C:\Tools\Readme.txt"),
        Err(NagaV2BrowserAppError::InvalidExecutable)
    );
    for case in cases {
        match case {
            Edit::Add {
                paths,
                dispatched,
                after,
            } => {
                match paths.as_slice() {
                    [] => assert!(!dispatched),
                    [path] if dispatched => assert_eq!(wheel.add_browsing_app(path), Ok(())),
                    [path] => assert_eq!(
                        wheel.add_browsing_app(path),
                        Err(NagaV2BrowserAppError::AlreadyListed)
                    ),
                    _ => panic!("the reference fixture must select at most one file each time"),
                }
                assert_eq!(wheel.browsing_apps, after);
            }
            Edit::Remove { index, after } => {
                wheel.browsing_apps.remove(index);
                assert_eq!(wheel.browsing_apps, after);
            }
        }
    }
    wheel.browser_detection = false;
    workspace
        .edit(WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected,
            edited: edited.clone(),
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.profiles[0].id, profile);
    let (_, saved) = reopened.profiles[0].imported_mice[&device]
        .editable_performance()
        .unwrap();
    assert_eq!(saved, edited);
}

#[test]
fn linux_browsing_classes_match_observed_window_identity_after_save() {
    use razinux_core::workspace::{NagaV2BrowserAppError, NagaV2BrowserEvent};

    let samples: Vec<Option<&str>> =
        serde_json::from_str(include_str!("fixtures/naga-v2-linux-browser-classes.json")).unwrap();
    let [browser, other, renamed, no_window] = samples.as_slice() else {
        panic!("expected three window classes and an observation with no active window");
    };
    let input = Synapse4File::from_bytes(FIXTURE).unwrap();
    let bundle = input.draft_naga_v2_pro_profile(5).unwrap().bundle;
    let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
    let (_, expected) = mouse.editable_performance().unwrap();
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle, ImportConflict::Reject)
        .unwrap();
    let mut edited = expected.clone();
    let wheel = edited.naga_v2_wheel.as_mut().unwrap();
    assert!(wheel.browser_detection);
    let linux = NagaV2BrowserEvent::ForegroundWindowClass;
    assert_eq!(wheel.browser_mode_target(linux(*browser)), Some(false));
    let imported_path = "C:/Example/Browser.exe";
    assert_eq!(
        wheel.browser_mode_target(NagaV2BrowserEvent::ForegroundProcess(imported_path)),
        Some(true)
    );
    assert_eq!(
        wheel.browser_mode_target(linux(Some(imported_path))),
        Some(false)
    );
    assert_eq!(
        wheel.add_browsing_window_class("browser\nnext"),
        Err(NagaV2BrowserAppError::InvalidWindowClass)
    );
    assert_eq!(wheel.add_browsing_window_class(browser.unwrap()), Ok(()));
    assert_eq!(
        wheel.add_browsing_window_class(browser.unwrap()),
        Err(NagaV2BrowserAppError::AlreadyListed)
    );
    assert_eq!(wheel.add_browsing_window_class(renamed.unwrap()), Ok(()));
    workspace
        .edit(WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: expected.clone(),
            edited: edited.clone(),
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    let (_, saved) = reopened.profiles[0].imported_mice[&device]
        .editable_performance()
        .unwrap();
    assert_eq!(saved, edited);
    let mut wheel = saved.naga_v2_wheel.unwrap();
    assert_eq!(
        wheel.browsing_apps,
        expected.naga_v2_wheel.unwrap().browsing_apps
    );
    assert_eq!(wheel.browser_mode_target(linux(*browser)), Some(true));
    assert_eq!(wheel.browser_mode_target(linux(*other)), Some(false));
    assert_eq!(wheel.browser_mode_target(linux(*renamed)), Some(true));
    assert_eq!(wheel.browser_mode_target(linux(*no_window)), Some(false));
    wheel.browser_detection = false;
    assert_eq!(wheel.browser_mode_target(linux(*browser)), None);
}
