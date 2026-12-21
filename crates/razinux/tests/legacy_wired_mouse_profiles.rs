use razinux_core::{
    synapse4::{Record, Synapse4File},
    workspace::{ImportConflict, Workspace, WorkspaceEdit},
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

fn reference(kind: &str, product: u32) -> Synapse4File {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/legacy-wired-{kind}-{product}.synapse4"
    ));
    Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn saved_wired_mouse_variants_keep_measured_renderer_limits_and_profile_edits() {
    let standard = &[125, 500, 1000];
    let essential = &[500, 1000];
    for (product, model, min, max, step, separate_axes, rates) in [
        (
            70,
            "Razer Mamba Elite",
            100,
            16000,
            1,
            true,
            standard.as_slice(),
        ),
        (
            92,
            "Razer DeathAdder Elite",
            100,
            16000,
            50,
            true,
            standard.as_slice(),
        ),
        (
            108,
            "Razer Mamba Elite",
            100,
            16000,
            50,
            true,
            standard.as_slice(),
        ),
        (
            110,
            "Razer DeathAdder Essential",
            200,
            6400,
            100,
            false,
            essential.as_slice(),
        ),
        (
            113,
            "Razer DeathAdder Essential",
            200,
            6400,
            100,
            false,
            essential.as_slice(),
        ),
        (
            120,
            "Razer Viper",
            100,
            16000,
            50,
            true,
            standard.as_slice(),
        ),
        (
            132,
            "Razer DeathAdder V2",
            100,
            20000,
            50,
            true,
            standard.as_slice(),
        ),
        (
            133,
            "Razer Basilisk V2",
            100,
            20000,
            50,
            true,
            standard.as_slice(),
        ),
        (
            150,
            "Razer Naga X",
            100,
            18000,
            100,
            false,
            standard.as_slice(),
        ),
        (
            152,
            "Razer DeathAdder Essential",
            200,
            6400,
            100,
            false,
            standard.as_slice(),
        ),
        (
            80,
            "Razer Naga Hex V2",
            100,
            16000,
            1,
            true,
            standard.as_slice(),
        ),
        (
            83,
            "Razer Naga Chroma",
            100,
            16000,
            1,
            true,
            standard.as_slice(),
        ),
        (
            96,
            "Razer Lancehead TE",
            100,
            16000,
            50,
            true,
            standard.as_slice(),
        ),
        (
            99,
            "Razer Jugan",
            200,
            7200,
            100,
            false,
            standard.as_slice(),
        ),
        (
            100,
            "Razer Basilisk",
            100,
            16000,
            50,
            true,
            standard.as_slice(),
        ),
        (
            101,
            "Razer Basilisk Essential",
            200,
            6400,
            100,
            true,
            standard.as_slice(),
        ),
        (
            140,
            "Razer DeathAdder V2 Mini",
            200,
            8500,
            100,
            false,
            standard.as_slice(),
        ),
        (
            141,
            "Razer Naga Left-Handed Edition",
            100,
            20000,
            100,
            true,
            standard.as_slice(),
        ),
        (
            147,
            "Razer Naga Classic Edition",
            100,
            16000,
            50,
            true,
            standard.as_slice(),
        ),
    ] {
        let stock_file = reference("stock", product);
        let editor_file = reference("editor", product);
        let original = stock_file.draft_legacy_pro_mouse_profile(0).unwrap();
        let reference_edit = editor_file.draft_legacy_pro_mouse_profile(0).unwrap();
        let (&device, before) = original
            .bundle
            .profile
            .imported_mice
            .first_key_value()
            .unwrap();
        let after = reference_edit
            .bundle
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap();
        assert_eq!(before.model, model);
        assert_eq!(before.source_product_id, Some(product));
        assert_eq!(after.source_product_id, Some(product));
        assert!(before.target.is_none() && after.target.is_none());
        assert!(original.bundle.profile.devices.is_empty());
        assert!(before.editable_lighting().is_some());
        assert_eq!(original.skipped_button_assignments, 0);
        assert!(!original.bundle.profile.mouse_buttons.is_empty());
        let (limits, baseline) = before.editable_performance().unwrap();
        assert_eq!(
            (limits.dpi.min, limits.dpi.max, limits.dpi.step),
            (min, max, step)
        );
        assert_eq!(limits.separate_xy, separate_axes);
        assert_eq!(limits.polling_hz, rates);
        assert!(limits.wireless_polling_hz.is_empty());
        let (_, mut edited) = after.editable_performance().unwrap();
        let bank = edited.dual_rate.as_ref().unwrap();
        assert_eq!(bank.visible_dpi_stages, [true, false, true, true, true]);
        assert_eq!(edited.sensitivity.active, 4);
        assert_eq!(
            edited.sensitivity.stages[4],
            [max - step, if separate_axes { max } else { max - step }]
        );
        assert_eq!(edited.sensitivity.separate_xy, separate_axes);
        assert_eq!(bank.dpi, baseline.dual_rate.as_ref().unwrap().dpi);
        assert_eq!(before.brightness, after.brightness);
        let Record::Decoded { payload, .. } = &editor_file.profiles[0] else {
            panic!("decoded reference")
        };
        assert_eq!(
            u64::from(edited.polling_hz),
            payload["pollingRate"].as_u64().unwrap()
        );
        // A separate import preserves the full vendor-authored hidden-stage topology.
        let encoded =
            razinux_service::workspace_repository::encode_profile(&reference_edit.bundle).unwrap();
        let decoded = razinux_service::workspace_repository::decode_profile(&encoded).unwrap();
        assert_eq!(decoded, reference_edit.bundle);
        // The current editor preserves imported visibility while changing supported settings.
        edited.dual_rate.as_mut().unwrap().visible_dpi_stages = baseline
            .dual_rate
            .as_ref()
            .unwrap()
            .visible_dpi_stages
            .clone();
        let mut expected = after.clone();
        expected.performance = edited.dual_rate.clone();
        let mut workspace = Workspace::default();
        let id = workspace
            .import_profile(original.bundle, ImportConflict::Reject)
            .unwrap();
        let change = |expected, edited| WorkspaceEdit::EditSavedMousePerformance {
            profile: id,
            device,
            expected,
            edited,
        };
        workspace
            .edit(change(baseline.clone(), edited.clone()))
            .unwrap();
        assert!(workspace.edit(change(baseline, edited)).is_err());
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(
            reopened.export_profile(id).unwrap().profile.imported_mice[&device],
            expected
        );
    }
}

#[test]
fn saved_variant_metadata_cannot_silently_change_the_measured_limits() {
    for (original, conflicting) in [(70, 108), (152, 110)] {
        let mut bundle = reference("editor", original)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let mouse = bundle.profile.imported_mice.values_mut().next().unwrap();
        mouse.source_product_id = Some(conflicting);
        assert!(bundle.validate().is_err());
    }
    let mut bundle = reference("stock", 120)
        .draft_legacy_pro_mouse_profile(0)
        .unwrap()
        .bundle;
    bundle
        .profile
        .imported_mice
        .values_mut()
        .next()
        .unwrap()
        .source_product_id = Some(70);
    assert!(bundle.validate().is_err());
}

#[test]
fn measured_stage_visibility_keeps_values_and_wraps_active_selection() {
    for product in [
        70, 80, 83, 92, 96, 99, 100, 101, 108, 110, 113, 120, 132, 133, 140, 141, 147, 150, 152,
    ] {
        let stock = reference("stock", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        let original = stock.bundle.profile.imported_mice.values().next().unwrap();
        let (limits, baseline) = original.editable_performance().unwrap();
        assert_eq!(limits.minimum_visible_stages, Some(2));
        let mut edited = baseline.clone();
        edited.sensitivity.active = 4;
        let stages = edited.sensitivity.stages.clone();
        for (index, visible, applied, active) in [
            (4, false, true, 0),
            (0, false, true, 1),
            (2, false, true, 1),
            (1, false, false, 1),
            (3, false, false, 1),
            (4, true, true, 1),
            (0, true, true, 1),
        ] {
            assert_eq!(edited.set_stage_visibility(limits, index, visible), applied);
            assert_eq!(edited.sensitivity.active, active);
            assert_eq!(edited.sensitivity.stages, stages);
            assert!(baseline.permits_edit(&edited, limits));
        }
        assert!(!edited.set_stage_visibility(limits, 5, true));
        assert!(!edited.set_stage_visibility(limits, 0, true));
        let expected = reference("stage-visibility", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        let expected_mouse = expected
            .bundle
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap();
        assert_eq!(edited, expected_mouse.editable_performance().unwrap().1);
        let device = *stock.bundle.profile.imported_mice.keys().next().unwrap();
        let mut workspace = Workspace::default();
        let id = workspace
            .import_profile(stock.bundle, ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile: id,
                device,
                expected: baseline,
                edited: edited.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(
            reopened.export_profile(id).unwrap().profile.imported_mice[&device]
                .editable_performance()
                .unwrap()
                .1,
            edited
        );
    }
}

#[test]
fn saved_brightness_uses_the_measured_switch_and_slider_behaviour() {
    use razinux_core::workspace::{SavedBrightness, SavedBrightnessSlider};
    for product in [
        70, 80, 83, 89, 92, 96, 99, 100, 101, 106, 107, 108, 110, 112, 113, 115, 116, 117, 120,
        132, 133, 134, 140, 141, 147, 150, 152, 161, 203, 204, 211, 214, 218, 226, 231, 235, 2594,
        45066,
    ] {
        let reference = reference("brightness", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        let (&device, original) = reference
            .bundle
            .profile
            .imported_mice
            .first_key_value()
            .unwrap();
        let (slider, baseline) = original.editable_lighting().unwrap();
        assert_eq!(slider, SavedBrightnessSlider::SetSwitchFromLevel);
        assert_eq!(
            baseline.brightness,
            Some(SavedBrightness {
                enabled: false,
                percent: 100
            })
        );
        assert_eq!(
            baseline.quick_effect,
            if matches!(product, 110 | 113 | 152) {
                None
            } else if product == 45066 {
                Some(razinux_core::workspace::SavedLightingEffect::Static {
                    color: [163, 224, 31],
                })
            } else {
                Some(razinux_core::workspace::SavedLightingEffect::Spectrum)
            }
        );
        let mut edited = baseline;
        let brightness = edited.brightness.as_mut().unwrap();
        slider.set_level(brightness, 25);
        assert_eq!(
            *brightness,
            SavedBrightness {
                enabled: true,
                percent: 25
            }
        );
        slider.set_level(brightness, 0);
        assert_eq!(
            *brightness,
            SavedBrightness {
                enabled: false,
                percent: 0
            }
        );
        slider.set_level(brightness, 100);
        assert_eq!(
            *brightness,
            SavedBrightness {
                enabled: true,
                percent: 100
            }
        );
        brightness.enabled = false;
        assert_eq!(edited, baseline);
        slider.set_level(edited.brightness.as_mut().unwrap(), 25);
        let original_mouse = original.clone();
        let original_profile = reference.bundle.profile.clone();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(reference.bundle, ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditSavedMouseLighting {
                profile,
                device,
                expected: baseline,
                edited,
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        let mut expected_mouse = original_mouse;
        expected_mouse.brightness = edited.brightness;
        assert_eq!(reopened.profile.imported_mice[&device], expected_mouse);
        assert_eq!(
            reopened.profile.mouse_buttons,
            original_profile.mouse_buttons
        );
        assert_eq!(reopened.profile.mouse_keys, original_profile.mouse_keys);
        assert_eq!(reopened.profile.devices, original_profile.devices);
    }
}

#[test]
fn saved_effects_use_the_measured_model_choices_and_persist_independently() {
    use SavedLightingEffectKind as Kind;
    use razinux_core::workspace::{
        SavedLightingEffect, SavedLightingEffectKind, SavedWaveDirection,
    };
    for product in [
        70, 80, 83, 89, 92, 96, 99, 100, 101, 106, 107, 108, 112, 115, 116, 117, 120, 132, 133,
        134, 140, 141, 147, 150, 161, 2594,
    ] {
        let with_wave = matches!(product, 70 | 89 | 96 | 108 | 112 | 134);
        let choices = if with_wave {
            &Kind::LEGACY_WIRED_WAVE[..]
        } else {
            &Kind::NAGA_PRO[..]
        };
        let reference = reference("effect-3", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        let (&device, original) = reference
            .bundle
            .profile
            .imported_mice
            .first_key_value()
            .unwrap();
        let (_, baseline) = original.editable_lighting().unwrap();
        assert_eq!(baseline.effect_choices(), choices);
        assert_eq!(baseline.quick_effect, Some(SavedLightingEffect::Spectrum));
        let original_mouse = original.clone();
        let original_profile = reference.bundle.profile.clone();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(reference.bundle, ImportConflict::Reject)
            .unwrap();
        let mut edited = baseline;
        for (key, kind) in [
            ("1", Kind::Static),
            ("2", Kind::Breathing),
            ("3", Kind::Spectrum),
            ("5", Kind::Reactive),
            ("12", Kind::Audio),
            ("19", Kind::Tidal),
        ] {
            let imported = self::reference(&format!("effect-{key}"), product)
                .draft_legacy_pro_mouse_profile(0)
                .unwrap();
            let actual = imported
                .bundle
                .profile
                .imported_mice
                .values()
                .next()
                .unwrap()
                .quick_effect;
            assert_eq!(actual, Some(kind.naga_default()));
            let expected = edited;
            edited.quick_effect = actual;
            workspace
                .edit(WorkspaceEdit::EditSavedMouseLighting {
                    profile,
                    device,
                    expected,
                    edited,
                })
                .unwrap();
        }
        for (key, direction) in [
            ("3", SavedWaveDirection::Up),
            ("4", SavedWaveDirection::Down),
        ] {
            let wave = SavedLightingEffect::Wave { direction };
            let expected = edited;
            let trial = razinux_core::workspace::SavedMouseLighting {
                quick_effect: Some(wave),
                ..edited
            };
            if with_wave {
                let imported = self::reference(&format!("effect-4-{key}"), product)
                    .draft_legacy_pro_mouse_profile(0)
                    .unwrap();
                assert_eq!(
                    imported
                        .bundle
                        .profile
                        .imported_mice
                        .values()
                        .next()
                        .unwrap()
                        .quick_effect,
                    Some(wave)
                );
                workspace
                    .edit(WorkspaceEdit::EditSavedMouseLighting {
                        profile,
                        device,
                        expected,
                        edited: trial,
                    })
                    .unwrap();
                edited = trial;
            } else {
                assert!(
                    workspace
                        .edit(WorkspaceEdit::EditSavedMouseLighting {
                            profile,
                            device,
                            expected,
                            edited: trial
                        })
                        .is_err()
                );
            }
        }
        let rotational = razinux_core::workspace::SavedMouseLighting {
            quick_effect: Some(SavedLightingEffect::Wave {
                direction: SavedWaveDirection::Clockwise,
            }),
            ..edited
        };
        assert!(
            workspace
                .edit(WorkspaceEdit::EditSavedMouseLighting {
                    profile,
                    device,
                    expected: edited,
                    edited: rotational
                })
                .is_err()
        );
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        let mut expected_mouse = original_mouse;
        expected_mouse.quick_effect = edited.quick_effect;
        assert_eq!(reopened.profile.imported_mice[&device], expected_mouse);
        assert_eq!(
            reopened.profile.mouse_buttons,
            original_profile.mouse_buttons
        );
        assert_eq!(reopened.profile.mouse_keys, original_profile.mouse_keys);
        assert_eq!(reopened.profile.devices, original_profile.devices);
    }
}

#[test]
fn saved_custom_effect_parameters_match_the_original_storage_writer() {
    use razinux_core::workspace::{
        SavedAudioGain, SavedEffectColor, SavedLightingEffect as Effect, SavedReactiveDuration,
        SavedTidalDirection,
    };
    let first = SavedEffectColor::Rgb([0x24, 0x68, 0xac]);
    let second = SavedEffectColor::Rgb([0xac, 0x68, 0x24]);
    for product in [
        70, 80, 83, 89, 92, 96, 99, 100, 101, 106, 107, 108, 112, 115, 116, 117, 120, 132, 133,
        134, 140, 141, 147, 150, 161, 2594,
    ] {
        let effects = [
            (
                1,
                Effect::Static {
                    color: [0x24, 0x68, 0xac],
                },
            ),
            (
                2,
                Effect::Breathing {
                    first,
                    second,
                    random: false,
                },
            ),
            (
                5,
                Effect::Reactive {
                    color: [0x24, 0x68, 0xac],
                    duration: SavedReactiveDuration::Long,
                },
            ),
            (
                12,
                Effect::Audio {
                    color: None,
                    gain: SavedAudioGain::try_from(7).unwrap(),
                },
            ),
            (
                19,
                Effect::Tidal {
                    first,
                    second,
                    random: false,
                    direction: SavedTidalDirection::In,
                },
            ),
        ];
        let initial = reference("effect-3", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        let (&device, original) = initial
            .bundle
            .profile
            .imported_mice
            .first_key_value()
            .unwrap();
        let (_, mut edited) = original.editable_lighting().unwrap();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(initial.bundle, ImportConflict::Reject)
            .unwrap();
        for (id, effect) in effects {
            let measured = reference(&format!("custom-{id}"), product)
                .draft_legacy_pro_mouse_profile(0)
                .unwrap();
            assert_eq!(
                measured
                    .bundle
                    .profile
                    .imported_mice
                    .values()
                    .next()
                    .unwrap()
                    .quick_effect,
                Some(effect)
            );
            let expected = edited;
            edited.quick_effect = Some(effect);
            workspace
                .edit(WorkspaceEdit::EditSavedMouseLighting {
                    profile,
                    device,
                    expected,
                    edited,
                })
                .unwrap();
        }
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(
            reopened.profile.imported_mice[&device].quick_effect,
            edited.quick_effect
        );
    }
}

#[test]
fn modern_mouse_lighting_preserves_measured_effects_and_other_profile_fields() {
    use razinux_core::workspace::{
        SavedAudioGain, SavedEffectColor, SavedLightingEffect as Effect,
        SavedLightingEffectKind as Kind, SavedReactiveDuration, SavedTidalDirection,
        SavedWaveDirection,
    };
    let first = SavedEffectColor::Rgb([0x24, 0x68, 0xac]);
    let second = SavedEffectColor::Rgb([0xac, 0x68, 0x24]);
    for product in [203, 204, 211, 214, 218, 221, 226, 231, 235, 45066] {
        let choices = match product {
            211 | 231 => Kind::COBRA.as_slice(),
            218 => Kind::COBRA_HYPERSPEED.as_slice(),
            221 | 226 => Kind::BASILISK_V4_PRO.as_slice(),
            235 => Kind::BASILISK_V4_HYPERSPEED.as_slice(),
            _ => Kind::BASILISK_V3_PRO.as_slice(),
        };
        let source = reference(
            if product == 221 {
                "effect-3"
            } else {
                "brightness"
            },
            product,
        )
        .draft_legacy_pro_mouse_profile(0)
        .unwrap()
        .bundle;
        let (&device, original) = source.profile.imported_mice.first_key_value().unwrap();
        let (_, baseline) = original.editable_lighting().unwrap();
        assert_eq!(baseline.effect_choices(), choices, "product {product}");
        assert_eq!(baseline.brightness.is_none(), product == 221);
        let mut expected = source.profile.clone();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(source, ImportConflict::Reject)
            .unwrap();
        let mut edit = baseline;
        for (key, kind) in [
            ("1", Kind::Static),
            ("2", Kind::Breathing),
            ("3", Kind::Spectrum),
            ("5", Kind::Reactive),
            ("7", Kind::Starlight),
            ("8", Kind::Fire),
            ("12", Kind::Audio),
            ("19", Kind::Tidal),
            ("4-12", Kind::Wave),
            ("4-11", Kind::Wave),
        ] {
            if !choices.contains(&kind) {
                continue;
            }
            let actual = reference(&format!("effect-{key}"), product)
                .draft_legacy_pro_mouse_profile(0)
                .unwrap()
                .bundle
                .profile
                .imported_mice
                .values()
                .next()
                .unwrap()
                .quick_effect;
            let intended = match key {
                "4-12" => Effect::Wave {
                    direction: SavedWaveDirection::Anticlockwise,
                },
                "4-11" => Effect::Wave {
                    direction: SavedWaveDirection::Clockwise,
                },
                _ => kind.naga_default(),
            };
            assert_eq!(actual, Some(intended), "product {product}, selection {key}");
            let before = edit;
            edit.quick_effect = actual;
            workspace
                .edit(WorkspaceEdit::EditSavedMouseLighting {
                    profile,
                    device,
                    expected: before,
                    edited: edit,
                })
                .unwrap();
        }
        for (id, effect) in [
            (
                1,
                Effect::Static {
                    color: [0x24, 0x68, 0xac],
                },
            ),
            (
                2,
                Effect::Breathing {
                    first,
                    second,
                    random: false,
                },
            ),
            (
                5,
                Effect::Reactive {
                    color: [0x24, 0x68, 0xac],
                    duration: SavedReactiveDuration::Long,
                },
            ),
            (
                7,
                Effect::Starlight {
                    first,
                    second,
                    random: false,
                    duration: SavedReactiveDuration::Long,
                },
            ),
            (
                12,
                Effect::Audio {
                    color: None,
                    gain: SavedAudioGain::try_from(7).unwrap(),
                },
            ),
            (
                19,
                Effect::Tidal {
                    first,
                    second,
                    random: false,
                    direction: SavedTidalDirection::In,
                },
            ),
        ] {
            if !choices.contains(&effect.kind()) {
                continue;
            }
            let actual = reference(&format!("custom-{id}"), product)
                .draft_legacy_pro_mouse_profile(0)
                .unwrap()
                .bundle
                .profile
                .imported_mice
                .values()
                .next()
                .unwrap()
                .quick_effect;
            assert_eq!(actual, Some(effect), "product {product}, custom {id}");
            let before = edit;
            edit.quick_effect = actual;
            workspace
                .edit(WorkspaceEdit::EditSavedMouseLighting {
                    profile,
                    device,
                    expected: before,
                    edited: edit,
                })
                .unwrap();
        }
        for prohibited in [
            Effect::Wave {
                direction: SavedWaveDirection::Up,
            },
            Effect::Ambient {
                screen: razinux_core::workspace::SavedAmbientScreen::Full,
            },
        ] {
            let trial = razinux_core::workspace::SavedMouseLighting {
                quick_effect: Some(prohibited),
                ..edit
            };
            assert!(
                workspace
                    .edit(WorkspaceEdit::EditSavedMouseLighting {
                        profile,
                        device,
                        expected: edit,
                        edited: trial
                    })
                    .is_err()
            );
        }
        expected
            .imported_mice
            .get_mut(&device)
            .unwrap()
            .quick_effect = edit.quick_effect;
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(reopened.profile.imported_mice, expected.imported_mice);
        assert_eq!(reopened.profile.mouse_buttons, expected.mouse_buttons);
        assert_eq!(reopened.profile.mouse_keys, expected.mouse_keys);
        assert_eq!(reopened.profile.devices, expected.devices);
    }
}
