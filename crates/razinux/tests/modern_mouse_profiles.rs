use razinux_core::{
    synapse4::{Record, Synapse4File},
    workspace::{SavedMouseGamePolling, SavedMouseRotation},
};
use razinux_service::workspace_repository::{decode_profile, encode_profile};

fn reference(kind: &str, product: u32) -> Synapse4File {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/modern-mouse-{kind}-{product}.synapse4"
    ));
    Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn original_mouse_profiles_keep_measured_performance_and_limits() {
    let standard = &[125, 500, 1000];
    let high = &[125, 500, 1000, 2000, 4000, 8000];
    for (product, model, min, max, step, wired, wireless, brightness) in [
        (
            145,
            "Razer Viper 8Khz",
            100,
            20_000,
            50,
            high.as_slice(),
            high.as_slice(),
            Some(70),
        ),
        (
            163,
            "Razer Cobra",
            200,
            8_500,
            100,
            standard.as_slice(),
            &[][..],
            Some(100),
        ),
        (
            178,
            "Razer DeathAdder V3",
            100,
            30_000,
            50,
            high.as_slice(),
            &[][..],
            None,
        ),
        (
            184,
            "Razer Viper V3 HyperSpeed",
            100,
            30_000,
            50,
            standard.as_slice(),
            high.as_slice(),
            None,
        ),
        (
            190,
            "Razer DeathAdder V4 Pro",
            100,
            45_000,
            1,
            high.as_slice(),
            high.as_slice(),
            None,
        ),
        (
            229,
            "Razer Viper V4 Pro",
            100,
            50_000,
            1,
            high.as_slice(),
            high.as_slice(),
            None,
        ),
    ] {
        for kind in ["stock", "changed", "high-rate"] {
            let file = reference(kind, product);
            assert_eq!(file.product_id, product);
            let bundle = file.draft_legacy_pro_mouse_profile(0).unwrap().bundle;
            let mouse = bundle.profile.imported_mice.values().next().unwrap();
            let (limits, settings) = mouse.editable_performance().unwrap();
            let bank = settings.dual_rate.as_ref().unwrap();
            let advanced = matches!(product, 190 | 229);
            assert_eq!(mouse.model, model);
            assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
            assert_eq!(
                (limits.dpi.min, limits.dpi.max, limits.dpi.step),
                (min, max, step)
            );
            assert_eq!(limits.polling_hz, wired);
            assert_eq!(limits.wireless_polling_hz, wireless);
            assert_eq!(limits.separate_xy, product != 163);
            assert_eq!(mouse.brightness.map(|value| value.percent), brightness);
            assert_eq!(limits.rotation, advanced);
            assert_eq!(limits.in_game_polling, advanced);
            assert!(!limits.dynamic_sensitivity);
            assert_eq!(
                bank.visible_dpi_stages,
                [true, kind == "stock", true, true, true]
            );
            assert_eq!(
                mouse.sensitivity.as_ref().unwrap().active,
                if kind == "stock" { 2 } else { 4 }
            );
            if kind != "stock" {
                let x = if advanced && kind == "high-rate" {
                    max - 1
                } else {
                    max
                };
                let y = if product == 163 {
                    x
                } else if advanced && kind == "high-rate" {
                    x - 1
                } else {
                    x - 50
                };
                assert_eq!(mouse.sensitivity.as_ref().unwrap().stages[4], [x, y]);
            }
            assert_eq!(
                mouse.polling_hz.unwrap(),
                match kind {
                    "stock" if product == 145 => 8000,
                    "changed" => 500,
                    "high-rate" if wired.contains(&8000) => 8000,
                    _ => 1000,
                }
            );
            assert_eq!(
                bank.wireless_polling_hz,
                if wireless.is_empty() {
                    None
                } else {
                    Some(match kind {
                        "stock" if product == 145 => 8000,
                        "changed" => 125,
                        "high-rate" if product == 184 => 4000,
                        "high-rate" => 8000,
                        _ => 1000,
                    })
                }
            );
            if advanced {
                assert_eq!(bank.rotation, Some(SavedMouseRotation::default()));
                assert_eq!(bank.in_game_polling, Some(SavedMouseGamePolling::STOCK));
            } else {
                assert!(bank.rotation.is_none() && bank.in_game_polling.is_none());
            }
            assert!(settings.valid_for(limits));
            assert_eq!(
                decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
                bundle
            );
        }
    }
}

#[test]
fn original_receiver_8k_and_v4_advanced_settings_round_trip() {
    let receiver = reference("receiver-8k", 184);
    let bundle = receiver.draft_legacy_pro_mouse_profile(0).unwrap().bundle;
    let mouse = bundle.profile.imported_mice.values().next().unwrap();
    assert_eq!(
        mouse.performance.as_ref().unwrap().wireless_polling_hz,
        Some(8000)
    );
    for product in [190, 229] {
        let bundle = reference("advanced", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let mouse = bundle.profile.imported_mice.values().next().unwrap();
        let performance = mouse.performance.as_ref().unwrap();
        assert_eq!(
            performance.rotation,
            Some(SavedMouseRotation {
                enabled: true,
                angle_degrees: -17
            })
        );
        assert_eq!(
            performance.in_game_polling,
            Some(SavedMouseGamePolling {
                enabled: true,
                wired_hz: 4000,
                wireless_hz: 2000
            })
        );
        assert_eq!(
            decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
            bundle
        );
    }
}

#[test]
fn saved_profiles_reject_rates_and_axes_outside_the_measured_layout() {
    for (product, field, value) in [
        (145, "pollingRate", 5000),
        (163, "pollingRateWireless", 1000),
        (178, "pollingRateWireless", 8000),
        (184, "pollingRate", 8000),
    ] {
        let mut file = reference("stock", product);
        let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
            panic!("expected decoded profile")
        };
        payload[field] = value.into();
        assert!(file.draft_legacy_pro_mouse_profile(0).is_err());
    }
    let file = reference("stock", 163);
    let bundle = file.draft_legacy_pro_mouse_profile(0).unwrap().bundle;
    let (limits, mut settings) = bundle
        .profile
        .imported_mice
        .values()
        .next()
        .unwrap()
        .editable_performance()
        .unwrap();
    settings.sensitivity.separate_xy = true;
    settings.sensitivity.stages[0][1] = 500;
    assert!(!settings.valid_for(limits));
}

#[test]
fn saved_chroma_mouse_lighting_uses_measured_model_effects_and_brightness() {
    use razinux_core::workspace::{
        ImportConflict, SavedAudioGain, SavedBrightness, SavedBrightnessSlider, SavedEffectColor,
        SavedLightingEffect as Effect, SavedLightingEffectKind as Kind, SavedReactiveDuration,
        SavedTidalDirection, Workspace, WorkspaceEdit,
    };
    use razinux_service::workspace_repository::{decode_workspace, encode_workspace};
    let load = |name: &str, product| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/pro-mouse-{name}-{product}.synapse4"
        ));
        Synapse4File::from_bytes(&std::fs::read(path).unwrap())
            .unwrap()
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle
    };
    let first = SavedEffectColor::Rgb([0x24, 0x68, 0xac]);
    let second = SavedEffectColor::Rgb([0xac, 0x68, 0x24]);
    for product in [103, 122, 124, 145, 163, 185] {
        let initial = load("brightness", product);
        let (&device, original) = initial.profile.imported_mice.first_key_value().unwrap();
        let (slider, mut edited) = original.editable_lighting().unwrap();
        assert_eq!(slider, SavedBrightnessSlider::SetSwitchFromLevel);
        let choices = if product == 163 {
            &Kind::COBRA[..]
        } else {
            &Kind::NAGA_PRO[..]
        };
        assert_eq!(edited.effect_choices(), choices);
        assert_eq!(
            edited.brightness,
            Some(SavedBrightness {
                enabled: false,
                percent: 100
            })
        );
        let original_mouse = original.clone();
        let original_profile = initial.profile.clone();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(initial, ImportConflict::Reject)
            .unwrap();
        let expected = edited;
        slider.set_level(edited.brightness.as_mut().unwrap(), 25);
        workspace
            .edit(WorkspaceEdit::EditSavedMouseLighting {
                profile,
                device,
                expected,
                edited,
            })
            .unwrap();
        let effects = [
            (
                1,
                Kind::Static,
                Effect::Static {
                    color: [0x24, 0x68, 0xac],
                },
            ),
            (
                2,
                Kind::Breathing,
                Effect::Breathing {
                    first,
                    second,
                    random: false,
                },
            ),
            (
                5,
                Kind::Reactive,
                Effect::Reactive {
                    color: [0x24, 0x68, 0xac],
                    duration: SavedReactiveDuration::Long,
                },
            ),
            (
                12,
                Kind::Audio,
                Effect::Audio {
                    color: None,
                    gain: SavedAudioGain::try_from(7).unwrap(),
                },
            ),
            (
                19,
                Kind::Tidal,
                Effect::Tidal {
                    first,
                    second,
                    random: false,
                    direction: SavedTidalDirection::In,
                },
            ),
        ];
        for (id, kind, custom) in effects {
            let expected = edited;
            if !choices.contains(&kind) {
                let mut invalid = edited;
                invalid.quick_effect = Some(custom);
                assert!(
                    workspace
                        .edit(WorkspaceEdit::EditSavedMouseLighting {
                            profile,
                            device,
                            expected,
                            edited: invalid
                        })
                        .is_err()
                );
                continue;
            }
            for (name, value) in [
                (format!("effect-{id}"), kind.naga_default()),
                (format!("custom-{id}"), custom),
            ] {
                let measured = load(&name, product);
                assert_eq!(
                    measured
                        .profile
                        .imported_mice
                        .values()
                        .next()
                        .unwrap()
                        .quick_effect,
                    Some(value)
                );
                let expected = edited;
                edited.quick_effect = Some(value);
                workspace
                    .edit(WorkspaceEdit::EditSavedMouseLighting {
                        profile,
                        device,
                        expected,
                        edited,
                    })
                    .unwrap();
            }
        }
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        let mut wanted = original_mouse;
        wanted.brightness = edited.brightness;
        wanted.quick_effect = edited.quick_effect;
        assert_eq!(reopened.profile.imported_mice[&device], wanted);
        assert_eq!(
            reopened.profile.mouse_buttons,
            original_profile.mouse_buttons
        );
        assert_eq!(reopened.profile.mouse_keys, original_profile.mouse_keys);
        assert_eq!(reopened.profile.devices, original_profile.devices);
    }
}

#[test]
fn basilisk_pro_saved_lighting_keeps_nine_effects_and_rotational_wave() {
    use razinux_core::workspace::{
        ImportConflict, SavedBrightnessSlider, SavedEffectColor, SavedLightingEffect as Effect,
        SavedLightingEffectKind as Kind, SavedReactiveDuration, SavedWaveDirection, Workspace,
        WorkspaceEdit,
    };
    use razinux_service::workspace_repository::{decode_workspace, encode_workspace};
    let load = |name: &str| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("tests/fixtures/pro-mouse-{name}-170.synapse4"));
        Synapse4File::from_bytes(&std::fs::read(path).unwrap())
            .unwrap()
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle
    };
    let initial = load("brightness");
    let (&device, original) = initial.profile.imported_mice.first_key_value().unwrap();
    let (slider, mut edited) = original.editable_lighting().unwrap();
    assert_eq!(slider, SavedBrightnessSlider::SetSwitchFromLevel);
    assert_eq!(edited.effect_choices(), &Kind::BASILISK_V3_PRO);
    assert_eq!(
        edited.effect_limits.wave_directions,
        &SavedWaveDirection::ROTATIONAL
    );
    let original_mouse = original.clone();
    let original_profile = initial.profile.clone();
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(initial, ImportConflict::Reject)
        .unwrap();
    let expected = edited;
    slider.set_level(edited.brightness.as_mut().unwrap(), 25);
    workspace
        .edit(WorkspaceEdit::EditSavedMouseLighting {
            profile,
            device,
            expected,
            edited,
        })
        .unwrap();
    for (id, kind) in [
        (1, Kind::Static),
        (2, Kind::Breathing),
        (3, Kind::Spectrum),
        (4, Kind::Wave),
        (5, Kind::Reactive),
        (7, Kind::Starlight),
        (8, Kind::Fire),
        (12, Kind::Audio),
        (19, Kind::Tidal),
    ] {
        let measured = load(&format!("effect-{id}"));
        let selection = edited.effect_limits.default_effect(kind);
        assert_eq!(
            measured
                .profile
                .imported_mice
                .values()
                .next()
                .unwrap()
                .quick_effect,
            Some(selection)
        );
        let expected = edited;
        edited.quick_effect = Some(selection);
        workspace
            .edit(WorkspaceEdit::EditSavedMouseLighting {
                profile,
                device,
                expected,
                edited,
            })
            .unwrap();
    }
    let starlight = Effect::Starlight {
        first: SavedEffectColor::Rgb([0x24, 0x68, 0xac]),
        second: SavedEffectColor::Rgb([0xac, 0x68, 0x24]),
        random: false,
        duration: SavedReactiveDuration::Long,
    };
    let wave = Effect::Wave {
        direction: SavedWaveDirection::Clockwise,
    };
    for (name, selection) in [("custom-7", starlight), ("wave-cw", wave)] {
        assert_eq!(
            load(name)
                .profile
                .imported_mice
                .values()
                .next()
                .unwrap()
                .quick_effect,
            Some(selection)
        );
        let expected = edited;
        edited.quick_effect = Some(selection);
        workspace
            .edit(WorkspaceEdit::EditSavedMouseLighting {
                profile,
                device,
                expected,
                edited,
            })
            .unwrap();
    }
    let mut invalid = edited;
    invalid.quick_effect = Some(Effect::Wave {
        direction: SavedWaveDirection::Up,
    });
    assert!(
        workspace
            .edit(WorkspaceEdit::EditSavedMouseLighting {
                profile,
                device,
                expected: edited,
                edited: invalid
            })
            .is_err()
    );
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    let mut wanted = original_mouse;
    wanted.brightness = edited.brightness;
    wanted.quick_effect = edited.quick_effect;
    assert_eq!(reopened.profile.imported_mice[&device], wanted);
    assert_eq!(
        reopened.profile.mouse_buttons,
        original_profile.mouse_buttons
    );
    assert_eq!(reopened.profile.mouse_keys, original_profile.mouse_keys);
    assert_eq!(reopened.profile.devices, original_profile.devices);
}
