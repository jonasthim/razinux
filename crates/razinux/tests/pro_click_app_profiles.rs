use razinux_core::{
    synapse4::Synapse4File,
    workspace::{
        ImportConflict, MouseAiPromptKind, MouseBindingEdit,
        MouseBindingInput::*,
        MouseButtonAction as Action,
        MouseButtonLayer::{Base, Second},
        MouseKeyModifier, MouseMacroPlayback, PairedLayerHoldLayout, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

fn reference(kind: &str, product: u32) -> Synapse4File {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/pro-click-app-{kind}-{product}.synapse4"
    ));
    Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn application_profiles_preserve_buttons_without_inventing_device_settings() {
    for (product, slots, hold, rate) in [(199, 9, WheelClick, 500), (208, 11, SideFront, 1000)] {
        let import = reference("buttons", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        assert_eq!(
            (
                import.skipped_button_assignments,
                import.skipped_macro_assignments
            ),
            (0, 0),
            "{product}"
        );
        let bundle = import.bundle;
        let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
        assert_eq!(mouse.source_product_id, Some(product));
        assert!(mouse.sensitivity.is_none() && mouse.polling_hz.is_none());
        assert!(mouse.editable_performance().is_none());
        let (_, lighting) = mouse.editable_lighting().unwrap();
        assert_eq!(
            lighting.quick_effect,
            Some(razinux_core::workspace::SavedLightingEffect::Spectrum)
        );
        assert!(lighting.brightness.is_none() && mouse.quick_effect.is_none());
        let application = mouse.application_profile.as_ref().unwrap();
        assert_eq!(application.short_name, "Default");
        assert_eq!(application.wireless_polling_hz, None);
        let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
        assert_eq!(layout, PairedLayerHoldLayout::LegacyWired(product));
        assert!(layout.profile_navigation_choices(SecondaryClick).is_empty());
        assert!(layout.supports_key_assignment(AiPromptButton));
        assert!(!layout.supports(AiPromptButton));
        assert!(layout.supports_ai_prompt(AiPromptButton));
        assert!(!layout.supports_ai_prompt(WheelUp));
        assert_eq!(layout.supports(WheelClick), product == 199);
        assert_eq!(layout.supports_mouse_turbo(WheelClick), product == 199);
        assert_eq!(layout.fixed_wheel_mode(WheelModeToggle), product == 208);
        let macros = &bundle.profile.mouse_macros[&device];
        let keys = &bundle.profile.mouse_keys[&device];
        let buttons = &bundle.profile.mouse_buttons[&device];
        let holds = &bundle.profile.mouse_layer_triggers[&device];
        assert_eq!(holds, &[hold]);
        assert_eq!(
            buttons.len() + keys.len() + macros.len() + 2 * holds.len(),
            slots * 2
        );
        let button = |input, layer| {
            buttons
                .iter()
                .find(|row| row.input == input && row.layer == layer)
                .unwrap()
        };
        assert_eq!(
            button(AiPromptButton, Base).action,
            Action::AiPromptComposer {
                kind: MouseAiPromptKind::Image,
                use_voice_input: true
            }
        );
        assert_eq!(
            button(AiPromptButton, Second).action,
            Action::AiPromptComposer {
                kind: MouseAiPromptKind::Text,
                use_voice_input: false
            }
        );
        assert_eq!(button(PrimaryClick, Base).action, Action::LeftClick);
        assert!(keys.iter().any(|key| key.input == WheelUp
            && key.layer == Second
            && key.hid_usage == 6
            && key.modifiers == [MouseKeyModifier::LeftControl]));
        assert!(matches!(macros[0].playback, MouseMacroPlayback::Repeat(count) if count.get()==3));
        if product == 208 {
            assert_eq!(
                button(WheelModeToggle, Base).action,
                Action::ToggleWheelMode
            );
        }
        let chord = reference("chord", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        assert_eq!(
            (
                chord.skipped_button_assignments,
                chord.skipped_macro_assignments
            ),
            (0, 0)
        );
        assert!(
            chord
                .bundle
                .profile
                .mouse_keys
                .values()
                .flatten()
                .any(|key| key.input == PrimaryClick && key.layer == Second && key.hid_usage == 6)
        );
        let with_rates = reference("polling", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        let rate_mouse = with_rates
            .bundle
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap();
        assert_eq!(rate_mouse.polling_hz, Some(rate));
        assert_eq!(
            rate_mouse
                .application_profile
                .as_ref()
                .unwrap()
                .wireless_polling_hz,
            Some(125)
        );
        assert!(rate_mouse.sensitivity.is_none() && rate_mouse.editable_performance().is_none());
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle.clone(), ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditMouseBindings {
                profile,
                device,
                changes: vec![MouseBindingEdit::Button {
                    original: button(SecondaryClick, Second).clone(),
                    action: Action::Back,
                    turbo: None,
                }],
            })
            .unwrap();
        let saved = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(saved.profile.imported_mice, bundle.profile.imported_mice);
        assert_eq!(saved.profile.mouse_keys, bundle.profile.mouse_keys);
        assert_eq!(saved.profile.mouse_macros, bundle.profile.mouse_macros);
        assert_eq!(
            saved.profile.mouse_layer_triggers,
            bundle.profile.mouse_layer_triggers
        );
        assert!(
            saved.profile.mouse_buttons[&device]
                .iter()
                .any(|row| row.input == SecondaryClick
                    && row.layer == Second
                    && row.action == Action::Back)
        );
    }
}

#[test]
fn combined_keyboard_editors_export_standard_chords_on_dedicated_inputs() {
    for (product, bytes) in [
        (
            218,
            include_bytes!("fixtures/combined-keyboard-218.synapse4").as_slice(),
        ),
        (
            231,
            include_bytes!("fixtures/combined-keyboard-231.synapse4").as_slice(),
        ),
    ] {
        let import = Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        assert_eq!(
            (
                import.skipped_button_assignments,
                import.skipped_macro_assignments
            ),
            (0, 0),
            "{product}"
        );
        let keys = import.bundle.profile.mouse_keys.values().next().unwrap();
        let chord = keys
            .iter()
            .find(|row| row.input == AiPromptButton && row.layer == Base)
            .unwrap();
        assert_eq!(chord.hid_usage, 6);
        assert_eq!(chord.modifiers, [MouseKeyModifier::LeftControl]);
        if product == 218 {
            let sensitivity_chord = keys
                .iter()
                .find(|row| row.input == SensitivityCycle && row.layer == Second)
                .unwrap();
            assert_eq!(sensitivity_chord.hid_usage, 6);
            assert_eq!(sensitivity_chord.modifiers, [MouseKeyModifier::LeftControl]);
        }
    }
}

#[test]
fn application_profile_effects_are_independent_of_device_brightness() {
    use razinux_core::workspace::{
        SavedAudioGain, SavedEffectColor, SavedLightingEffect as Effect,
        SavedLightingEffectKind as Kind, SavedReactiveDuration, SavedTidalDirection,
        SavedWaveDirection,
    };
    let first = SavedEffectColor::Rgb([0x24, 0x68, 0xac]);
    let second = SavedEffectColor::Rgb([0xac, 0x68, 0x24]);
    for product in [199, 208] {
        let bundle = reference("buttons", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let (&device, original) = bundle.profile.imported_mice.first_key_value().unwrap();
        assert!(original.quick_effect.is_none());
        let (_, baseline) = original.editable_lighting().unwrap();
        assert_eq!(baseline.effect_choices(), Kind::COBRA_HYPERSPEED.as_slice());
        assert_eq!(baseline.quick_effect, Some(Effect::Spectrum));
        assert!(baseline.brightness.is_none() && baseline.smart_dimming.is_none());
        let mut expected = bundle.profile.clone();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle, ImportConflict::Reject)
            .unwrap();
        let other = workspace
            .edit(WorkspaceEdit::DuplicateProfile {
                id: profile,
                name: "Other application".into(),
            })
            .unwrap()
            .profile
            .unwrap();
        let (_, baseline) = workspace.editable_mouse_lighting(profile, device).unwrap();
        assert_eq!(
            baseline.brightness,
            Some(razinux_core::workspace::SavedBrightness {
                enabled: true,
                percent: 33
            })
        );
        let other_device = *workspace
            .export_profile(other)
            .unwrap()
            .profile
            .imported_mice
            .first_key_value()
            .unwrap()
            .0;
        assert_eq!(
            workspace
                .editable_mouse_lighting(other, other_device)
                .unwrap()
                .1
                .brightness,
            baseline.brightness
        );
        let mut edit = baseline;
        for (key, kind) in [
            ("1", Kind::Static),
            ("2", Kind::Breathing),
            ("3", Kind::Spectrum),
            ("5", Kind::Reactive),
            ("7", Kind::Starlight),
            ("12", Kind::Audio),
            ("19", Kind::Tidal),
            ("4-12", Kind::Wave),
            ("4-11", Kind::Wave),
        ] {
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
            assert_eq!(actual, Some(intended));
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
        for (key, intended) in [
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
            let actual = reference(&format!("custom-{key}"), product)
                .draft_legacy_pro_mouse_profile(0)
                .unwrap()
                .bundle
                .profile
                .imported_mice
                .values()
                .next()
                .unwrap()
                .quick_effect;
            assert_eq!(actual, Some(intended));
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
        let illegal = razinux_core::workspace::SavedMouseLighting {
            brightness: Some(razinux_core::workspace::SavedBrightness {
                enabled: true,
                percent: 101,
            }),
            ..edit
        };
        assert!(
            workspace
                .edit(WorkspaceEdit::EditSavedMouseLighting {
                    profile,
                    device,
                    expected: edit,
                    edited: illegal
                })
                .is_err()
        );
        assert!(workspace.mouse_device_defaults.is_empty());
        let before = edit;
        let new_brightness = razinux_core::workspace::SavedBrightness {
            enabled: true,
            percent: 25,
        };
        edit.brightness = Some(new_brightness);
        workspace
            .edit(WorkspaceEdit::EditSavedMouseLighting {
                profile,
                device,
                expected: before,
                edited: edit,
            })
            .unwrap();
        assert_eq!(
            workspace
                .editable_mouse_lighting(other, other_device)
                .unwrap()
                .1
                .brightness,
            Some(new_brightness)
        );
        assert!(
            workspace
                .export_profile(other)
                .unwrap()
                .profile
                .imported_mice[&other_device]
                .quick_effect
                .is_none()
        );
        let (_, before_other) = workspace
            .editable_mouse_lighting(other, other_device)
            .unwrap();
        let other_brightness = razinux_core::workspace::SavedBrightness {
            enabled: false,
            percent: 25,
        };
        let edited_other = razinux_core::workspace::SavedMouseLighting {
            brightness: Some(other_brightness),
            ..before_other
        };
        workspace
            .edit(WorkspaceEdit::EditSavedMouseLighting {
                profile: other,
                device: other_device,
                expected: before_other,
                edited: edited_other,
            })
            .unwrap();
        assert_eq!(
            workspace
                .editable_mouse_lighting(profile, device)
                .unwrap()
                .1
                .brightness,
            Some(other_brightness)
        );
        assert!(
            workspace
                .edit(WorkspaceEdit::EditSavedMouseLighting {
                    profile,
                    device,
                    expected: edit,
                    edited: before
                })
                .is_err()
        );
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(
            reopened.mouse_device_defaults[&product].brightness,
            other_brightness
        );
        assert_eq!(
            reopened
                .editable_mouse_lighting(other, other_device)
                .unwrap()
                .1
                .brightness,
            Some(other_brightness)
        );
        expected
            .imported_mice
            .get_mut(&device)
            .unwrap()
            .quick_effect = edit.quick_effect;
        let exported = reopened.export_profile(profile).unwrap();
        assert_eq!(exported.profile.imported_mice, expected.imported_mice);
        assert_eq!(exported.profile.mouse_keys, expected.mouse_keys);
        assert_eq!(exported.profile.mouse_buttons, expected.mouse_buttons);
        assert_eq!(exported.profile.mouse_macros, expected.mouse_macros);
        assert_eq!(
            exported.profile.mouse_layer_triggers,
            expected.mouse_layer_triggers
        );
        assert!(
            reopened
                .export_profile(other)
                .unwrap()
                .profile
                .imported_mice
                .values()
                .next()
                .unwrap()
                .quick_effect
                .is_none()
        );
    }
}

#[test]
fn device_performance_preserves_shared_stage_bank_and_selected_application_polling() {
    use razinux_core::workspace::SavedMousePerformanceSettings;
    for product in [199, 208] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/pro-click-device-performance-{product}.json"
        ));
        let evidence: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let initial = &evidence["initial"];
        let bundle = reference("buttons", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let (&device, original) = bundle.profile.imported_mice.first_key_value().unwrap();
        assert!(original.editable_performance().is_none());
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle, ImportConflict::Reject)
            .unwrap();
        let other = workspace
            .edit(WorkspaceEdit::DuplicateProfile {
                id: profile,
                name: "Other application".into(),
            })
            .unwrap()
            .profile
            .unwrap();
        let other_device = *workspace
            .export_profile(other)
            .unwrap()
            .profile
            .imported_mice
            .first_key_value()
            .unwrap()
            .0;
        let (limits, initial_settings) = workspace
            .editable_mouse_performance(profile, device)
            .unwrap();
        assert_eq!(limits.dpi.min, if product == 199 { 400 } else { 100 });
        assert_eq!(limits.dpi.max, 30000);
        assert_eq!(limits.single_dpi_range.unwrap().max, 6400);
        assert_eq!(limits.polling_hz, &[125, 250, 500, 1000]);
        assert_eq!(limits.wireless_polling_hz, limits.polling_hz);
        assert!(workspace.mouse_device_defaults.is_empty());
        let bank_values = |settings: &SavedMousePerformanceSettings, bank: &serde_json::Value| {
            let rows = bank["stages"].as_array().unwrap();
            assert_eq!(
                settings.sensitivity.stages,
                rows.iter()
                    .map(|row| [
                        row["x"].as_u64().unwrap() as u16,
                        row["y"].as_u64().unwrap() as u16
                    ])
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                settings.sensitivity.active,
                bank["active"].as_u64().unwrap() as usize - 1
            );
            let dual = settings.dual_rate.as_ref().unwrap();
            assert_eq!(dual.dpi_stages_enabled, bank["enable"].as_bool().unwrap());
            assert_eq!(
                dual.visible_dpi_stages,
                rows.iter()
                    .map(|row| row["visible"].as_bool().unwrap())
                    .collect::<Vec<_>>()
            );
            assert_eq!(dual.dpi, [1800, 1800]);
        };
        bank_values(&initial_settings, &initial["dpiStages"]);
        assert_eq!(
            initial_settings.polling_hz,
            initial["pollingRate"].as_u64().unwrap() as u16
        );
        let mut current = initial_settings.clone();
        let mut invalid = current.clone();
        invalid.sensitivity.stages[0] = [6500, 6500];
        assert!(!current.permits_edit(&invalid, limits));
        for index in [0, 1, 2, 4] {
            let bank = &evidence["states"][index];
            let mut edited = current.clone();
            let rows = bank["stages"].as_array().unwrap();
            edited.sensitivity.stages = rows
                .iter()
                .map(|row| {
                    [
                        row["x"].as_u64().unwrap() as u16,
                        row["y"].as_u64().unwrap() as u16,
                    ]
                })
                .collect();
            edited.sensitivity.active = bank["active"].as_u64().unwrap() as usize - 1;
            let dual = edited.dual_rate.as_mut().unwrap();
            dual.dpi_stages_enabled = bank["enable"].as_bool().unwrap();
            dual.visible_dpi_stages = rows
                .iter()
                .map(|row| row["visible"].as_bool().unwrap())
                .collect();
            workspace
                .edit(WorkspaceEdit::EditSavedMousePerformance {
                    profile,
                    device,
                    expected: current,
                    edited: edited.clone(),
                })
                .unwrap();
            bank_values(
                &workspace
                    .editable_mouse_performance(other, other_device)
                    .unwrap()
                    .1,
                bank,
            );
            current = edited;
        }
        let mut edited = current.clone();
        edited.polling_hz = 1000;
        edited.dual_rate.as_mut().unwrap().wireless_polling_hz = Some(125);
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected: current,
                edited: edited.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(
            reopened
                .editable_mouse_performance(other, other_device)
                .unwrap()
                .1,
            edited
        );
        let app = reopened.export_profile(profile).unwrap();
        let mouse = &app.profile.imported_mice[&device];
        assert_eq!(mouse.polling_hz, Some(1000));
        assert_eq!(
            mouse
                .application_profile
                .as_ref()
                .unwrap()
                .wireless_polling_hz,
            Some(125)
        );
        assert!(
            mouse.sensitivity.is_none()
                && mouse.performance.is_none()
                && mouse.brightness.is_none()
        );
        let other = reopened.export_profile(other).unwrap();
        let mouse = &other.profile.imported_mice[&other_device];
        assert!(
            mouse.polling_hz.is_none()
                && mouse
                    .application_profile
                    .as_ref()
                    .unwrap()
                    .wireless_polling_hz
                    .is_none()
        );
        let export250 = reference("polling-250", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let mouse250 = export250.profile.imported_mice.values().next().unwrap();
        assert_eq!(mouse250.polling_hz, Some(250));
        assert_eq!(
            mouse250
                .application_profile
                .as_ref()
                .unwrap()
                .wireless_polling_hz,
            Some(250)
        );
    }
}
