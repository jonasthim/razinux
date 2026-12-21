use razinux_core::{
    synapse4::{Record, Synapse4File},
    workspace::{
        DigitalKeyboardModel, ImportConflict, MacroBindingPlayback, ProfileBundle,
        SavedGameModeEdit, SavedGameModeSetting, SavedGameModeState, SavedKeyboardAction,
        SavedKeyboardLayer, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

#[test]
fn original_keyboard_exports_reopen_with_the_correct_family_and_assignments() {
    for (product, model, input_count, stock, edited) in [
        (
            590,
            DigitalKeyboardModel::BlackWidowV3,
            102,
            include_bytes!("fixtures/keyboard-family-stock-590.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-590.synapse4").as_slice(),
        ),
        (
            600,
            DigitalKeyboardModel::BlackWidowV3MiniHyperSpeed,
            66,
            include_bytes!("fixtures/keyboard-family-stock-600.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-600.synapse4").as_slice(),
        ),
        (
            602,
            DigitalKeyboardModel::BlackWidowV3Pro,
            102,
            include_bytes!("fixtures/keyboard-family-stock-602.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-602.synapse4").as_slice(),
        ),
        (
            659,
            DigitalKeyboardModel::BlackWidowV4X,
            102,
            include_bytes!("fixtures/keyboard-family-stock-659.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-659.synapse4").as_slice(),
        ),
        (
            661,
            DigitalKeyboardModel::DeathStalkerV2,
            102,
            include_bytes!("fixtures/keyboard-family-stock-661.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-661.synapse4").as_slice(),
        ),
        (
            677,
            DigitalKeyboardModel::BlackWidowV475,
            79,
            include_bytes!("fixtures/keyboard-family-stock-677.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-677.synapse4").as_slice(),
        ),
        (
            619,
            DigitalKeyboardModel::HuntsmanV2Tenkeyless,
            85,
            include_bytes!("fixtures/keyboard-family-stock-619.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-619.synapse4").as_slice(),
        ),
        (
            620,
            DigitalKeyboardModel::HuntsmanV2,
            102,
            include_bytes!("fixtures/keyboard-family-stock-620.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-620.synapse4").as_slice(),
        ),
        (
            655,
            DigitalKeyboardModel::OrnataV3,
            102,
            include_bytes!("fixtures/keyboard-family-stock-655.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-655.synapse4").as_slice(),
        ),
        (
            658,
            DigitalKeyboardModel::DeathStalkerV2Pro,
            102,
            include_bytes!("fixtures/keyboard-family-stock-658.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-658.synapse4").as_slice(),
        ),
        (
            664,
            DigitalKeyboardModel::DeathStalkerV2ProTenkeyless,
            82,
            include_bytes!("fixtures/keyboard-family-stock-664.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-664.synapse4").as_slice(),
        ),
        (
            675,
            DigitalKeyboardModel::OrnataV3Tenkeyless,
            82,
            include_bytes!("fixtures/keyboard-family-stock-675.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-675.synapse4").as_slice(),
        ),
        (
            515,
            DigitalKeyboardModel::BlackWidowChroma,
            102,
            include_bytes!("fixtures/keyboard-family-stock-515.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-515.synapse4").as_slice(),
        ),
        (
            521,
            DigitalKeyboardModel::BlackWidowTeChroma,
            85,
            include_bytes!("fixtures/keyboard-family-stock-521.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-521.synapse4").as_slice(),
        ),
        (
            550,
            DigitalKeyboardModel::HuntsmanElite,
            102,
            include_bytes!("fixtures/keyboard-family-stock-550.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-550.synapse4").as_slice(),
        ),
        (
            551,
            DigitalKeyboardModel::Huntsman,
            102,
            include_bytes!("fixtures/keyboard-family-stock-551.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-551.synapse4").as_slice(),
        ),
        (
            552,
            DigitalKeyboardModel::BlackWidowElite,
            102,
            include_bytes!("fixtures/keyboard-family-stock-552.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-552.synapse4").as_slice(),
        ),
        (
            579,
            DigitalKeyboardModel::HuntsmanTournamentEdition,
            85,
            include_bytes!("fixtures/keyboard-family-stock-579.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-579.synapse4").as_slice(),
        ),
        (
            605,
            DigitalKeyboardModel::OrnataV2,
            102,
            include_bytes!("fixtures/keyboard-family-stock-605.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-605.synapse4").as_slice(),
        ),
        (
            606,
            DigitalKeyboardModel::CynosaV2,
            102,
            include_bytes!("fixtures/keyboard-family-stock-606.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-606.synapse4").as_slice(),
        ),
        (
            529,
            DigitalKeyboardModel::BlackWidowChromaOverwatch,
            102,
            include_bytes!("fixtures/keyboard-family-stock-529.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-529.synapse4").as_slice(),
        ),
        (
            534,
            DigitalKeyboardModel::BlackWidowXChroma,
            102,
            include_bytes!("fixtures/keyboard-family-stock-534.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-534.synapse4").as_slice(),
        ),
        (
            542,
            DigitalKeyboardModel::OrnataChroma,
            102,
            include_bytes!("fixtures/keyboard-family-stock-542.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-542.synapse4").as_slice(),
        ),
        (
            545,
            DigitalKeyboardModel::BlackWidowChromaV2,
            102,
            include_bytes!("fixtures/keyboard-family-stock-545.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-545.synapse4").as_slice(),
        ),
        (
            554,
            DigitalKeyboardModel::CynosaChroma,
            102,
            include_bytes!("fixtures/keyboard-family-stock-554.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-554.synapse4").as_slice(),
        ),
        (
            556,
            DigitalKeyboardModel::CynosaChromaPro,
            102,
            include_bytes!("fixtures/keyboard-family-stock-556.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-556.synapse4").as_slice(),
        ),
        (
            567,
            DigitalKeyboardModel::BlackWidowEssential,
            102,
            include_bytes!("fixtures/keyboard-family-stock-567.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-567.synapse4").as_slice(),
        ),
        (
            575,
            DigitalKeyboardModel::CynosaLite,
            102,
            include_bytes!("fixtures/keyboard-family-stock-575.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-575.synapse4").as_slice(),
        ),
        (
            577,
            DigitalKeyboardModel::BlackWidow,
            102,
            include_bytes!("fixtures/keyboard-family-stock-577.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-577.synapse4").as_slice(),
        ),
        (
            591,
            DigitalKeyboardModel::BlackWidowXTenkeyless,
            85,
            include_bytes!("fixtures/keyboard-family-stock-591.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-591.synapse4").as_slice(),
        ),
        (
            592,
            DigitalKeyboardModel::HuntsmanEssential,
            102,
            include_bytes!("fixtures/keyboard-family-stock-592.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-592.synapse4").as_slice(),
        ),
        (
            593,
            DigitalKeyboardModel::PokemonPikachuBacklit,
            102,
            include_bytes!("fixtures/keyboard-family-stock-593.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-593.synapse4").as_slice(),
        ),
        (
            660,
            DigitalKeyboardModel::OrnataV3XProduct660,
            102,
            include_bytes!("fixtures/keyboard-family-stock-660.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-660.synapse4").as_slice(),
        ),
        (
            673,
            DigitalKeyboardModel::OrnataV3Product673,
            102,
            include_bytes!("fixtures/keyboard-family-stock-673.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-673.synapse4").as_slice(),
        ),
        (
            674,
            DigitalKeyboardModel::OrnataV3XProduct674,
            102,
            include_bytes!("fixtures/keyboard-family-stock-674.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-674.synapse4").as_slice(),
        ),
        (
            689,
            DigitalKeyboardModel::HuntsmanV3XTenkeyless,
            85,
            include_bytes!("fixtures/keyboard-family-stock-689.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-689.synapse4").as_slice(),
        ),
        (
            2596,
            DigitalKeyboardModel::BlackWidowV3Tenkeyless,
            85,
            include_bytes!("fixtures/keyboard-family-stock-2596.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-2596.synapse4").as_slice(),
        ),
        (
            565,
            DigitalKeyboardModel::BlackWidowLite,
            85,
            include_bytes!("fixtures/keyboard-family-stock-565.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-565.synapse4").as_slice(),
        ),
        (
            585,
            DigitalKeyboardModel::ProType,
            102,
            include_bytes!("fixtures/keyboard-family-stock-585.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-585.synapse4").as_slice(),
        ),
        (
            574,
            DigitalKeyboardModel::TurretXboxOne,
            84,
            include_bytes!("fixtures/keyboard-family-stock-574.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-574.synapse4").as_slice(),
        ),
        (
            2595,
            DigitalKeyboardModel::TurretGearsOfWar5,
            84,
            include_bytes!("fixtures/keyboard-family-stock-2595.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-2595.synapse4").as_slice(),
        ),
        (
            599,
            DigitalKeyboardModel::HuntsmanMini,
            59,
            include_bytes!("fixtures/keyboard-family-stock-599.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-599.synapse4").as_slice(),
        ),
        (
            617,
            DigitalKeyboardModel::HuntsmanMiniJapanese,
            63,
            include_bytes!("fixtures/keyboard-family-stock-617.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-617.synapse4").as_slice(),
        ),
        (
            631,
            DigitalKeyboardModel::ProTypeUltra,
            102,
            include_bytes!("fixtures/keyboard-family-stock-631.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-631.synapse4").as_slice(),
        ),
        (
            654,
            DigitalKeyboardModel::CynosaPro,
            102,
            include_bytes!("fixtures/keyboard-family-stock-654.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-654.synapse4").as_slice(),
        ),
        (
            697,
            DigitalKeyboardModel::BlackWidowV4MiniHyperSpeed,
            66,
            include_bytes!("fixtures/keyboard-family-stock-697.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-697.synapse4").as_slice(),
        ),
        (
            717,
            DigitalKeyboardModel::Joro,
            81,
            include_bytes!("fixtures/keyboard-family-stock-717.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-717.synapse4").as_slice(),
        ),
        (
            653,
            DigitalKeyboardModel::BlackWidowV4Pro,
            102,
            include_bytes!("fixtures/keyboard-family-stock-653.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-653.synapse4").as_slice(),
        ),
        (
            691,
            DigitalKeyboardModel::BlackWidowV4Pro75,
            79,
            include_bytes!("fixtures/keyboard-family-stock-691.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-691.synapse4").as_slice(),
        ),
        (
            716,
            DigitalKeyboardModel::BlackWidowV4LowProfileHyperSpeed,
            101,
            include_bytes!("fixtures/keyboard-family-stock-716.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-716.synapse4").as_slice(),
        ),
        (
            724,
            DigitalKeyboardModel::BlackWidowV4LowProfileTenkeylessHyperSpeed,
            81,
            include_bytes!("fixtures/keyboard-family-stock-724.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-724.synapse4").as_slice(),
        ),
        (
            727,
            DigitalKeyboardModel::BlackWidowV4TenkeylessHyperSpeed,
            82,
            include_bytes!("fixtures/keyboard-family-stock-727.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-727.synapse4").as_slice(),
        ),
        (
            708,
            DigitalKeyboardModel::ProTypeErgo,
            99,
            include_bytes!("fixtures/keyboard-family-stock-708.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-708.synapse4").as_slice(),
        ),
        (
            739,
            DigitalKeyboardModel::ReclusaXMini,
            66,
            include_bytes!("fixtures/keyboard-family-stock-739.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-739.synapse4").as_slice(),
        ),
        (
            752,
            DigitalKeyboardModel::BlackWidowV475Xbox,
            78,
            include_bytes!("fixtures/keyboard-family-stock-752.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-752.synapse4").as_slice(),
        ),
    ] {
        for (is_edited, bytes) in [(false, stock), (true, edited)] {
            let file = Synapse4File::from_bytes(bytes).unwrap();
            assert_eq!(file.product_id, product);
            let import = file.draft_digital_keyboard_family_profile(0).unwrap();
            assert_eq!(import.skipped_assignments, 0, "product {product}");
            let bundle = import.bundle;
            let (&device, keyboard) = bundle.profile.imported_keyboards.first_key_value().unwrap();
            assert_eq!(keyboard.digital_family(), Some(model));
            assert_eq!(model.input_usages().len(), input_count);
            assert!(bundle.profile.devices.is_empty());
            if !model.supports_saved_brightness() {
                assert!(keyboard.brightness().is_none());
            }
            if !model.supports_saved_effects() {
                assert!(keyboard.quick_effect().is_none());
            }
            let mode = keyboard.game_mode();
            if [565, 585, 631].contains(&product) || !model.supports_saved_game_mode() {
                assert!(mode.is_none());
            } else {
                let mode = mode.as_ref().unwrap();
                assert_eq!(
                    mode.state,
                    if is_edited {
                        SavedGameModeState::InGame
                    } else {
                        SavedGameModeState::Off
                    }
                );
                assert_eq!(mode.alt_tab_disabled, Some(is_edited));
                assert_eq!(mode.alt_f4_disabled, Some(is_edited));
            }
            if !is_edited {
                let preset =
                    ProfileBundle::keyboard_default_profile("Saved defaults".into(), product)
                        .unwrap();
                assert_eq!(
                    preset.profile.imported_keyboards.values().next(),
                    Some(keyboard)
                );
                assert!(preset.profile.devices.is_empty() && preset.macros.is_empty());
                assert!(keyboard.assignments().is_empty());
                continue;
            }
            assert_eq!(keyboard.assignments().len(), 4);
            let macro_id = bundle.macros[0].id;
            let original = keyboard.assignments().to_vec();
            assert!(original.iter().any(|row| {
                row.input_id == "KEY_A"
                    && row.layer == SavedKeyboardLayer::Second
                    && row.action
                        == SavedKeyboardAction::Key {
                            usage: 6,
                            modifiers: if [590, 600, 602, 659, 661, 677].contains(&product) {
                                vec![224]
                            } else {
                                vec![]
                            },
                            repeat_per_second: [590, 600, 602, 659, 661, 677]
                                .contains(&product)
                                .then_some(7),
                        }
            }));
            assert!(original.iter().any(|row| row.input_id == "KEY_D"
                && row.action
                    == SavedKeyboardAction::Macro {
                        macro_id,
                        playback: MacroBindingPlayback::Once
                    }));
            let mut changed = original.clone();
            changed
                .iter_mut()
                .find(|row| row.input_id == "KEY_A" && row.layer == SavedKeyboardLayer::Base)
                .unwrap()
                .action = SavedKeyboardAction::Disabled;
            let mut workspace = Workspace::default();
            let profile = workspace
                .import_profile(bundle, ImportConflict::Reject)
                .unwrap();
            workspace
                .edit(WorkspaceEdit::EditBlackWidowSettings {
                    profile,
                    device,
                    expected: original,
                    assignments: changed.clone(),
                    game_mode: mode.clone().map(|expected| SavedGameModeEdit {
                        expected,
                        changes: vec![SavedGameModeSetting::Enabled(false)],
                    }),
                    brightness: None,
                    quick_effect: None,
                })
                .unwrap();
            let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
            assert_eq!(reopened, workspace);
            let keyboard = &reopened.profiles[0].imported_keyboards[&device];
            assert_eq!(keyboard.assignments(), changed);
            assert_eq!(
                keyboard.game_mode().map(|mode| mode.state),
                mode.map(|_| SavedGameModeState::Off)
            );
        }
    }
}

#[test]
fn mini_import_reports_unavailable_physical_inputs() {
    let mut file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/keyboard-family-edited-600.synapse4"
    ))
    .unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected decoded reference")
    };
    let mut absent = payload["mappings"][0].clone();
    absent["inputID"] = "KEY_F1".into();
    absent["keyInput"]["HID"] = "58".into();
    payload["mappings"].as_array_mut().unwrap().push(absent);
    let imported = file.draft_digital_keyboard_family_profile(0).unwrap();
    assert_eq!(imported.skipped_assignments, 1);
    assert_eq!(
        imported
            .bundle
            .profile
            .imported_keyboards
            .values()
            .next()
            .unwrap()
            .assignments()
            .len(),
        4
    );
}

#[test]
fn saved_keyboard_brightness_preserves_other_saved_settings_and_rejects_stale_edits() {
    use razinux_core::workspace::{
        SavedBrightness, SavedBrightnessEdit, SavedBrightnessSlider, WorkspaceError,
    };
    for product in [
        515, 521, 529, 534, 542, 545, 551, 552, 554, 556, 567, 575, 577, 579, 591, 592, 593, 590,
        600, 602, 605, 606, 619, 620, 647, 655, 658, 659, 661, 664, 675, 677, 678, 660, 673, 674,
        689, 2596, 565, 585, 574, 2595, 599, 617, 631, 654, 697, 717, 653, 716, 724, 727, 691, 739,
        752, 719, 720, 721, 728, 740, 741, 742, 746, 756, 614, 679,
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/keyboard-family-brightness-{product}.synapse4"
        ));
        let file = Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        let bundle = lighting_profile(&file, product);
        let (&device, keyboard) = bundle.profile.imported_keyboards.first_key_value().unwrap();
        let baseline = SavedBrightness {
            enabled: false,
            percent: 100,
        };
        assert_eq!(keyboard.brightness(), Some(baseline));
        let original = keyboard.clone();
        let assignments = keyboard.assignments().to_vec();
        let mut next = baseline;
        SavedBrightnessSlider::SetSwitchFromLevel.set_level(&mut next, 25);
        assert_eq!(
            next,
            SavedBrightness {
                enabled: true,
                percent: 25
            }
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle, ImportConflict::Reject)
            .unwrap();
        let edit = |expected, edited| {
            let brightness = Some(SavedBrightnessEdit { expected, edited });
            keyboard_lighting_edit(product, profile, device, &assignments, brightness, None)
        };
        workspace.edit(edit(baseline, next)).unwrap();
        let before = workspace.clone();
        assert!(matches!(
            workspace.edit(edit(baseline, next)),
            Err(WorkspaceError::Conflict)
        ));
        assert!(
            workspace
                .edit(edit(
                    next,
                    SavedBrightness {
                        enabled: true,
                        percent: 101
                    }
                ))
                .is_err()
        );
        assert_eq!(workspace, before);
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        let mut expected = original;
        *expected.brightness_mut().unwrap() = next;
        assert_eq!(reopened.profiles[0].imported_keyboards[&device], expected);
    }
}

#[test]
fn saved_keyboard_effects_match_all_measured_original_exports() {
    use razinux_core::workspace::{
        SavedAmbientScreen as Screen, SavedAudioGain, SavedEffectColor as Color, SavedEffectEdit,
        SavedEffectLimits, SavedLightingEffect as Effect, SavedLightingEffectKind as Kind,
        SavedReactiveDuration as Duration, SavedTidalDirection as Tidal,
        SavedWaveDirection as Wave, SavedWheelDirection as Wheel,
    };
    let limits = SavedEffectLimits::DIGITAL_KEYBOARD;
    let custom = [0x24, 0x68, 0xac];
    let first = Color::Rgb(custom);
    let second = Color::Rgb([0xac, 0x68, 0x24]);
    let breathe = |second, random| Effect::Breathing {
        first,
        second,
        random,
    };
    let star = |second, random, duration| Effect::Starlight {
        first,
        second,
        random,
        duration,
    };
    let tidal = |second, random, direction| Effect::Tidal {
        first,
        second,
        random,
        direction,
    };
    let default_kinds = [
        Kind::Ambient,
        Kind::Audio,
        Kind::Breathing,
        Kind::Fire,
        Kind::Reactive,
        Kind::Ripple,
        Kind::Spectrum,
        Kind::Starlight,
        Kind::Static,
        Kind::Tidal,
        Kind::Wave,
        Kind::Wheel,
    ];
    let mut expected: Vec<_> = default_kinds
        .into_iter()
        .map(|kind| limits.default_effect(kind))
        .collect();
    expected.extend([
        Effect::Wave {
            direction: Wave::Left,
        },
        Effect::Wave {
            direction: Wave::Right,
        },
        Effect::Static { color: custom },
        breathe(Color::Blank, false),
        breathe(second, false),
        breathe(second, true),
        breathe(second, false),
        Effect::Reactive {
            color: custom,
            duration: Duration::Medium,
        },
        Effect::Reactive {
            color: custom,
            duration: Duration::Long,
        },
        Effect::Ripple { color: custom },
        Effect::Wheel {
            direction: Wheel::Anticlockwise,
        },
        Effect::Wheel {
            direction: Wheel::Clockwise,
        },
        Effect::Ambient {
            screen: Screen::Full,
        },
        Effect::Ambient {
            screen: Screen::Left,
        },
        Effect::Ambient {
            screen: Screen::Top,
        },
        Effect::Ambient {
            screen: Screen::Right,
        },
        Effect::Ambient {
            screen: Screen::Bottom,
        },
        star(Color::Blank, false, Duration::Medium),
        star(second, false, Duration::Medium),
        star(second, true, Duration::Medium),
        star(second, false, Duration::Medium),
        star(second, false, Duration::Long),
        Effect::Audio {
            color: None,
            gain: SavedAudioGain::try_from(7).unwrap(),
        },
        tidal(Color::Rgb([0, 0, 255]), false, Tidal::Out),
        tidal(second, false, Tidal::Out),
        tidal(second, true, Tidal::Out),
        tidal(second, false, Tidal::Out),
        tidal(second, false, Tidal::In),
    ]);
    for product in [
        515, 521, 529, 534, 542, 545, 551, 552, 554, 556, 577, 579, 590, 600, 602, 605, 606, 619,
        620, 647, 655, 658, 659, 661, 664, 675, 677, 678, 673, 689, 2596, 574, 2595, 599, 617, 697,
        653, 716, 724, 727, 691, 739, 752, 719, 720, 721, 728, 740, 741, 742, 746, 756, 614, 679,
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/keyboard-family-effects-{product}.json"
        ));
        let records: Vec<serde_json::Value> =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let mut expected = expected.clone();
        let has_radiate = razinux_core::workspace::AnalogKeyboardModel::from_product(product)
            .is_some_and(|model| model.saved_effect_limits().kinds.contains(&Kind::Radiate));
        if has_radiate {
            expected.insert(4, limits.default_effect(Kind::Radiate));
            expected.splice(
                15..15,
                [
                    Effect::Radiate {
                        color: custom,
                        gradient: false,
                    },
                    Effect::Radiate {
                        color: custom,
                        gradient: true,
                    },
                    Effect::Radiate {
                        color: custom,
                        gradient: false,
                    },
                ],
            );
        }
        if [675, 673].contains(&product) {
            expected.retain(|effect| effect.kind() != Kind::Wheel);
        }
        assert_eq!(records.len(), expected.len());
        let decode = |record: &serde_json::Value| {
            lighting_profile(
                &Synapse4File::from_bytes(&serde_json::to_vec(record).unwrap()).unwrap(),
                product,
            )
        };
        let initial = decode(&records[if has_radiate { 7 } else { 6 }]);
        let (&device, original) = initial
            .profile
            .imported_keyboards
            .first_key_value()
            .unwrap();
        assert_eq!(original.quick_effect(), Some(Effect::Spectrum));
        let original = original.clone();
        let assignments = original.assignments().to_vec();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(initial, ImportConflict::Reject)
            .unwrap();
        let mut current = Effect::Spectrum;
        for (record, &effect) in records.iter().zip(&expected) {
            let measured = decode(record);
            assert_eq!(
                measured
                    .profile
                    .imported_keyboards
                    .values()
                    .next()
                    .unwrap()
                    .quick_effect(),
                Some(effect)
            );
            workspace
                .edit(keyboard_lighting_edit(
                    product,
                    profile,
                    device,
                    &assignments,
                    None,
                    Some(SavedEffectEdit {
                        expected: Some(current),
                        edited: effect,
                    }),
                ))
                .unwrap();
            current = effect;
        }
        let before = workspace.clone();
        let mut invalid_effects = vec![
            Effect::Wave {
                direction: Wave::Up,
            },
            Effect::Wave {
                direction: Wave::Clockwise,
            },
        ];
        if !has_radiate {
            invalid_effects.push(Effect::Radiate {
                color: custom,
                gradient: true,
            });
        }
        if [675, 673].contains(&product) {
            invalid_effects.push(Effect::Wheel {
                direction: Wheel::Clockwise,
            });
        }
        for invalid in invalid_effects {
            assert!(
                workspace
                    .edit(keyboard_lighting_edit(
                        product,
                        profile,
                        device,
                        &assignments,
                        None,
                        Some(SavedEffectEdit {
                            expected: Some(current),
                            edited: invalid
                        })
                    ))
                    .is_err()
            );
        }
        assert_eq!(workspace, before);
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        let mut wanted = original;
        *wanted.quick_effect_mut() = Some(current);
        assert_eq!(reopened.profiles[0].imported_keyboards[&device], wanted);
    }
}

fn lighting_profile(file: &Synapse4File, product: u32) -> razinux_core::workspace::ProfileBundle {
    match product {
        647 => file.draft_blackwidow_v4_profile(0).unwrap().bundle,
        product
            if razinux_core::workspace::AnalogKeyboardModel::from_product(product).is_some() =>
        {
            file.draft_huntsman_actuation_profile(0).unwrap()
        }
        _ => {
            file.draft_digital_keyboard_family_profile(0)
                .unwrap()
                .bundle
        }
    }
}

fn keyboard_lighting_edit(
    product: u32,
    profile: razinux_core::ProfileId,
    device: razinux_core::device::DeviceId,
    assignments: &[razinux_core::workspace::SavedKeyboardAssignment],
    brightness: Option<razinux_core::workspace::SavedBrightnessEdit>,
    quick_effect: Option<razinux_core::workspace::SavedEffectEdit>,
) -> WorkspaceEdit {
    if razinux_core::workspace::AnalogKeyboardModel::from_product(product).is_some() {
        WorkspaceEdit::EditHuntsmanSettings {
            profile,
            device,
            changes: Vec::new(),
            continuous_rapid_trigger: None,
            snap_tap: None,
            game_mode: None,
            brightness,
            quick_effect,
        }
    } else {
        WorkspaceEdit::EditBlackWidowSettings {
            profile,
            device,
            expected: assignments.to_vec(),
            assignments: assignments.to_vec(),
            game_mode: None,
            brightness,
            quick_effect,
        }
    }
}

#[test]
fn basic_keyboard_effects_preserve_absent_values_until_explicit_save() {
    use razinux_core::workspace::{
        SavedEffectEdit, SavedEffectLimits, SavedLightingEffect as Effect,
        SavedLightingEffectKind as Kind, WorkspaceError,
    };
    let limits = SavedEffectLimits::BASIC_KEYBOARD;
    for product in [567, 591, 592, 593] {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let records: Vec<serde_json::Value> = serde_json::from_slice(
            &std::fs::read(directory.join(format!("keyboard-family-effects-{product}.json")))
                .unwrap(),
        )
        .unwrap();
        let expected = [Kind::Static, Kind::Breathing, Kind::Static];
        for (record, kind) in records.iter().zip(expected) {
            let file = Synapse4File::from_bytes(&serde_json::to_vec(record).unwrap()).unwrap();
            let imported = lighting_profile(&file, product);
            let effect = imported
                .profile
                .imported_keyboards
                .values()
                .next()
                .unwrap()
                .quick_effect();
            assert_eq!(effect, Some(limits.default_effect(kind)));
        }
        let stock = Synapse4File::from_bytes(
            &std::fs::read(directory.join(format!("keyboard-family-stock-{product}.synapse4")))
                .unwrap(),
        )
        .unwrap();
        let bundle = lighting_profile(&stock, product);
        let (&device, keyboard) = bundle.profile.imported_keyboards.first_key_value().unwrap();
        let initial = keyboard.quick_effect();
        assert_eq!(
            initial,
            (product == 592).then(|| limits.default_effect(Kind::Static))
        );
        let assignments = keyboard.assignments().to_vec();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle, ImportConflict::Reject)
            .unwrap();
        let breathing = limits.default_effect(Kind::Breathing);
        let edit = |expected, edited| {
            keyboard_lighting_edit(
                product,
                profile,
                device,
                &assignments,
                None,
                Some(SavedEffectEdit { expected, edited }),
            )
        };
        workspace.edit(edit(initial, breathing)).unwrap();
        let saved = workspace.clone();
        assert_eq!(
            saved.profiles[0].imported_keyboards[&device].quick_effect(),
            Some(breathing)
        );
        assert!(matches!(
            workspace.edit(edit(initial, breathing)),
            Err(WorkspaceError::Conflict)
        ));
        assert!(
            workspace
                .edit(edit(Some(breathing), Effect::Static { color: [255, 0, 0] }))
                .is_err()
        );
        assert!(
            workspace
                .edit(edit(Some(breathing), Effect::Spectrum))
                .is_err()
        );
        assert_eq!(workspace, saved);
        assert_eq!(
            decode_workspace(&encode_workspace(&saved).unwrap()).unwrap(),
            saved
        );
    }
}

#[test]
fn cynosa_lite_effects_admit_only_measured_choices_and_parameters() {
    use razinux_core::workspace::{
        SavedAudioGain, SavedEffectColor as Color, SavedEffectLimits,
        SavedLightingEffect as Effect, SavedLightingEffectKind as Kind,
        SavedTidalDirection as Tidal,
    };
    let limits = SavedEffectLimits::CYNOSA_LITE;
    let records: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/keyboard-family-effects-575.json")).unwrap();
    let first = Color::Rgb([0x24, 0x68, 0xac]);
    let second = Color::Rgb([0xac, 0x68, 0x24]);
    let breathe = |second, random| Effect::Breathing {
        first,
        second,
        random,
    };
    let tidal = |second, random, direction| Effect::Tidal {
        first,
        second,
        random,
        direction,
    };
    let mut expected = [
        Kind::Audio,
        Kind::Breathing,
        Kind::Spectrum,
        Kind::Static,
        Kind::Tidal,
    ]
    .map(|kind| limits.default_effect(kind))
    .to_vec();
    expected.extend([
        Effect::Static {
            color: [0x24, 0x68, 0xac],
        },
        breathe(Color::Blank, false),
        breathe(second, false),
        breathe(second, true),
        breathe(second, false),
        Effect::Audio {
            color: None,
            gain: SavedAudioGain::try_from(7).unwrap(),
        },
        tidal(Color::Rgb([0, 0, 255]), false, Tidal::Out),
        tidal(second, false, Tidal::Out),
        tidal(second, true, Tidal::Out),
        tidal(second, false, Tidal::Out),
        tidal(second, false, Tidal::In),
    ]);
    assert_eq!(records.len(), expected.len());
    for (record, effect) in records.iter().zip(expected) {
        let file = Synapse4File::from_bytes(&serde_json::to_vec(record).unwrap()).unwrap();
        let imported = lighting_profile(&file, 575);
        assert_eq!(
            imported
                .profile
                .imported_keyboards
                .values()
                .next()
                .unwrap()
                .quick_effect(),
            Some(effect)
        );
        assert!(limits.permits(effect));
    }
    assert!(!limits.permits(Effect::Fire));
    assert!(!limits.permits(Effect::Wave {
        direction: razinux_core::workspace::SavedWaveDirection::Left
    }));
}

#[test]
fn ornata_v3_x_effects_admit_four_measured_choices() {
    use razinux_core::workspace::{
        SavedAudioGain, SavedEffectColor as Color, SavedEffectLimits,
        SavedLightingEffect as Effect, SavedLightingEffectKind as Kind,
    };
    let limits = SavedEffectLimits::ORNATA_V3_X;
    let first = Color::Rgb([0x24, 0x68, 0xac]);
    let second = Color::Rgb([0xac, 0x68, 0x24]);
    let breathe = |second, random| Effect::Breathing {
        first,
        second,
        random,
    };
    let mut expected = [Kind::Audio, Kind::Breathing, Kind::Spectrum, Kind::Static]
        .map(|kind| limits.default_effect(kind))
        .to_vec();
    expected.extend([
        Effect::Static {
            color: [0x24, 0x68, 0xac],
        },
        breathe(Color::Blank, false),
        breathe(second, false),
        breathe(second, true),
        breathe(second, false),
        Effect::Audio {
            color: None,
            gain: SavedAudioGain::try_from(7).unwrap(),
        },
    ]);
    for product in [660, 674] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/keyboard-family-effects-{product}.json"
        ));
        let records: Vec<serde_json::Value> =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(records.len(), expected.len());
        for (record, &effect) in records.iter().zip(&expected) {
            let file = Synapse4File::from_bytes(&serde_json::to_vec(record).unwrap()).unwrap();
            let imported = lighting_profile(&file, product);
            assert_eq!(
                imported
                    .profile
                    .imported_keyboards
                    .values()
                    .next()
                    .unwrap()
                    .quick_effect(),
                Some(effect)
            );
            assert!(limits.permits(effect));
        }
    }
    assert!(!limits.permits(Effect::Fire));
    assert!(!limits.permits(Effect::Wave {
        direction: razinux_core::workspace::SavedWaveDirection::Left
    }));
}

#[test]
fn basic_lite_and_pro_type_effects_keep_the_measured_fixed_colours() {
    use razinux_core::workspace::{
        SavedEffectEdit, SavedEffectLimits, SavedLightingEffect as Effect,
        SavedLightingEffectKind as Kind,
    };
    for (product, limits) in [
        (565, SavedEffectLimits::BASIC_KEYBOARD),
        (585, SavedEffectLimits::BASIC_WHITE_KEYBOARD),
        (631, SavedEffectLimits::BASIC_WHITE_KEYBOARD),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/keyboard-family-effects-{product}.json"
        ));
        let records: Vec<serde_json::Value> =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let expected = [Kind::Static, Kind::Breathing, Kind::Static];
        for (row, kind) in records.iter().zip(expected) {
            let file = Synapse4File::from_bytes(&serde_json::to_vec(row).unwrap()).unwrap();
            let imported = lighting_profile(&file, product);
            let (&device, keyboard) = imported
                .profile
                .imported_keyboards
                .first_key_value()
                .unwrap();
            let effect = limits.default_effect(kind);
            assert_eq!(keyboard.quick_effect(), Some(effect));
            assert!(limits.permits(effect));
            let assignments = keyboard.assignments().to_vec();
            let mut workspace = Workspace::default();
            let profile = workspace
                .import_profile(imported, ImportConflict::Reject)
                .unwrap();
            let saved = workspace.clone();
            assert!(
                workspace
                    .edit(keyboard_lighting_edit(
                        product,
                        profile,
                        device,
                        &assignments,
                        None,
                        Some(SavedEffectEdit {
                            expected: Some(effect),
                            edited: Effect::Static { color: [255, 0, 0] }
                        })
                    ))
                    .is_err()
            );
            assert_eq!(workspace, saved);
        }
    }
}

#[test]
fn japanese_huntsman_mini_preserves_selected_layout_inputs() {
    let file = Synapse4File::from_bytes(include_bytes!("fixtures/keyboard-family-ja-617.synapse4"))
        .unwrap();
    let imported = file.draft_digital_keyboard_family_profile(0).unwrap();
    assert_eq!(imported.skipped_assignments, 0);
    let keyboard = imported
        .bundle
        .profile
        .imported_keyboards
        .values()
        .next()
        .unwrap();
    assert_eq!(
        keyboard.digital_family(),
        Some(DigitalKeyboardModel::HuntsmanMiniJapanese)
    );
    assert_eq!(keyboard.assignments().len(), 16);
    for (input, usage) in [
        ("KEY_TILDE", 53),
        ("KEY_OPEN_SQUARE_BRACKET", 47),
        ("KEY_CLOSE_SQUARE_BRACKET", 48),
        ("KEY_BACKSLASH", 49),
        ("KEY_APOSTROPHE", 52),
        ("KEY_YEN", 137),
        ("KEY_MUHENKAN", 139),
        ("KEY_HENKAN", 138),
        ("KEY_LEFT_CTRL", 224),
        ("KEY_RIGHT_CTRL", 228),
        ("KEY_RO", 135),
        ("KEY_KATAKANA_HIRAGANA", 136),
    ] {
        assert!(
            keyboard
                .assignments()
                .iter()
                .any(|row| row.input_id == input
                    && row.input_usage == usage
                    && row.action == SavedKeyboardAction::Disabled)
        );
    }
    let mut workspace = Workspace::default();
    workspace
        .import_profile(imported.bundle, ImportConflict::Reject)
        .unwrap();
    let stored = encode_workspace(&workspace).unwrap();
    assert_eq!(decode_workspace(&stored).unwrap(), workspace);
}

#[test]
fn joro_effects_match_the_three_measured_choices() {
    use razinux_core::workspace::{
        SavedEffectColor as Color, SavedEffectLimits, SavedLightingEffect as Effect,
        SavedLightingEffectKind as Kind,
    };
    let limits = SavedEffectLimits::JORO;
    let first = Color::Rgb([0x24, 0x68, 0xac]);
    let second = Color::Rgb([0xac, 0x68, 0x24]);
    let breathe = |second, random| Effect::Breathing {
        first,
        second,
        random,
    };
    let expected = [
        limits.default_effect(Kind::Breathing),
        Effect::Spectrum,
        limits.default_effect(Kind::Static),
        Effect::Static {
            color: [0x24, 0x68, 0xac],
        },
        breathe(Color::Blank, false),
        breathe(second, false),
        breathe(second, true),
        breathe(second, false),
    ];
    let records: Vec<serde_json::Value> =
        serde_json::from_slice(include_bytes!("fixtures/keyboard-family-effects-717.json"))
            .unwrap();
    assert_eq!(records.len(), expected.len());
    for (record, effect) in records.iter().zip(expected) {
        let file = Synapse4File::from_bytes(&serde_json::to_vec(record).unwrap()).unwrap();
        let imported = lighting_profile(&file, 717);
        assert_eq!(
            imported
                .profile
                .imported_keyboards
                .values()
                .next()
                .unwrap()
                .quick_effect(),
            Some(effect)
        );
        assert!(limits.permits(effect));
    }
    assert!(!limits.permits(Effect::Fire));
    assert!(!limits.permits(Effect::Wave {
        direction: razinux_core::workspace::SavedWaveDirection::Left
    }));
}

#[test]
fn cynosa_pro_keeps_both_effect_colours_across_measured_switches() {
    use Colour::{Blue, Cyan, Gradient, Green};
    use Mode::{Breathing, Static};
    use razinux_core::workspace::{
        SavedCynosaColour as Colour, SavedCynosaEffectMode as Mode, SavedEffectEdit,
        SavedEffectLimits, SavedLightingEffect as Effect,
    };
    let limits = SavedEffectLimits::CYNOSA_PRO;
    let expected = [
        (Static, Blue, Green),
        (Breathing, Blue, Green),
        (Breathing, Blue, Cyan),
        (Breathing, Blue, Gradient),
        (Static, Blue, Gradient),
        (Static, Green, Gradient),
        (Breathing, Green, Gradient),
        (Breathing, Green, Blue),
    ]
    .map(
        |(active, static_colour, breathing_colour)| Effect::CynosaPro {
            active,
            static_colour,
            breathing_colour,
        },
    );
    let records: Vec<serde_json::Value> =
        serde_json::from_slice(include_bytes!("fixtures/keyboard-family-effects-654.json"))
            .unwrap();
    assert_eq!(records.len(), expected.len());
    let stock = Synapse4File::from_bytes(include_bytes!(
        "fixtures/keyboard-family-brightness-654.synapse4"
    ))
    .unwrap();
    let initial = lighting_profile(&stock, 654);
    let (&device, keyboard) = initial
        .profile
        .imported_keyboards
        .first_key_value()
        .unwrap();
    let assignments = keyboard.assignments().to_vec();
    let mut before = keyboard.quick_effect();
    assert_eq!(
        before,
        Some(Effect::CynosaPro {
            active: Static,
            static_colour: Green,
            breathing_colour: Green
        })
    );
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(initial, ImportConflict::Reject)
        .unwrap();
    for (record, effect) in records.iter().zip(expected) {
        let file = Synapse4File::from_bytes(&serde_json::to_vec(record).unwrap()).unwrap();
        let measured = lighting_profile(&file, 654);
        assert_eq!(
            measured
                .profile
                .imported_keyboards
                .values()
                .next()
                .unwrap()
                .quick_effect(),
            Some(effect)
        );
        assert!(limits.permits(effect));
        assert!(!SavedEffectLimits::DIGITAL_KEYBOARD.permits(effect));
        workspace
            .edit(keyboard_lighting_edit(
                654,
                profile,
                device,
                &assignments,
                None,
                Some(SavedEffectEdit {
                    expected: before,
                    edited: effect,
                }),
            ))
            .unwrap();
        before = Some(effect);
    }
    let saved = workspace.clone();
    let invalid = Effect::CynosaPro {
        active: Static,
        static_colour: Gradient,
        breathing_colour: Green,
    };
    assert!(
        workspace
            .edit(keyboard_lighting_edit(
                654,
                profile,
                device,
                &assignments,
                None,
                Some(SavedEffectEdit {
                    expected: before,
                    edited: invalid
                })
            ))
            .is_err()
    );
    assert_eq!(workspace, saved);
    assert_eq!(
        decode_workspace(&encode_workspace(&saved).unwrap()).unwrap(),
        saved
    );
    let mut malformed = stock;
    let Record::Decoded { payload, .. } = &mut malformed.profiles[0] else {
        panic!("expected original decoded profile");
    };
    payload["inActiveQuickEffect"]["inActiveEffectId"] = 1.into();
    assert!(
        lighting_profile(&malformed, 654)
            .profile
            .imported_keyboards
            .values()
            .next()
            .unwrap()
            .quick_effect()
            .is_none()
    );
    assert!(!limits.permits(Effect::Static { color: [0, 255, 0] }));
}

#[test]
fn recovered_usb_keyboard_associations_cover_measured_stock_and_exclude_unknowns() {
    let identities = include_str!("../../../docs/research/usb-catalogue-identities.csv");
    let mut matched = std::collections::BTreeSet::new();
    let mut raw_count = 0;
    for row in identities.lines().skip(1) {
        let mut fields = row.split(',');
        let raw: u16 = fields.next().unwrap().parse().unwrap();
        let canonical: u32 = fields.next().unwrap().parse().unwrap();
        if let Some((product, name)) = ProfileBundle::keyboard_stock_for_usb(0x1532, raw) {
            assert_eq!(product, canonical);
            let stock =
                ProfileBundle::keyboard_default_profile("Expected".into(), product).unwrap();
            assert_eq!(
                stock
                    .profile
                    .imported_keyboards
                    .values()
                    .next()
                    .unwrap()
                    .name(),
                name
            );
            matched.insert(product);
            raw_count += 1;
        }
        assert!(ProfileBundle::keyboard_stock_for_usb(0x046d, raw).is_none());
    }
    assert_eq!(matched.len(), 67);
    assert_eq!(raw_count, 80);
    assert_eq!(
        ProfileBundle::keyboard_stock_for_usb(0x1532, 757),
        ProfileBundle::keyboard_stock_for_usb(0x1532, 756)
    );
    for raw in [0x008f, 0x0904, 0x0a21, 0xffff] {
        assert!(ProfileBundle::keyboard_stock_for_usb(0x1532, raw).is_none());
    }
}

#[test]
fn measured_analogue_defaults_match_original_stock_exports() {
    use razinux_core::workspace::AnalogKeyboardModel;
    for (product, bytes) in [
        (
            614,
            include_bytes!("fixtures/stock-analog-614.synapse4").as_slice(),
        ),
        (
            679,
            include_bytes!("fixtures/stock-analog-679.synapse4").as_slice(),
        ),
        (
            719,
            include_bytes!("fixtures/stock-analog-719.synapse4").as_slice(),
        ),
        (
            720,
            include_bytes!("fixtures/stock-analog-720.synapse4").as_slice(),
        ),
        (
            721,
            include_bytes!("fixtures/stock-analog-721.synapse4").as_slice(),
        ),
        (
            728,
            include_bytes!("fixtures/stock-analog-728.synapse4").as_slice(),
        ),
        (
            740,
            include_bytes!("fixtures/stock-analog-740.synapse4").as_slice(),
        ),
        (
            741,
            include_bytes!("fixtures/stock-analog-741.synapse4").as_slice(),
        ),
        (
            742,
            include_bytes!("fixtures/stock-analog-742.synapse4").as_slice(),
        ),
        (
            746,
            include_bytes!("fixtures/stock-analog-746.synapse4").as_slice(),
        ),
        (
            756,
            include_bytes!("fixtures/stock-analog-756.synapse4").as_slice(),
        ),
    ] {
        let source = Synapse4File::from_bytes(bytes).unwrap();
        let imported = source.draft_huntsman_actuation_profile(0).unwrap();
        let stock = ProfileBundle::keyboard_default_profile("Stock".into(), product).unwrap();
        let actual = stock.profile.imported_keyboards.values().next().unwrap();
        assert_eq!(
            actual.analog_family(),
            AnalogKeyboardModel::from_product(product)
        );
        assert_eq!(
            Some(actual),
            imported.profile.imported_keyboards.values().next()
        );
        assert!(stock.profile.devices.is_empty() && stock.macros.is_empty());
    }
}
