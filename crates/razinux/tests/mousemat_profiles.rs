use razinux_core::{
    synapse4::Synapse4File,
    workspace::{
        ImportConflict, ImportedMatProfile, ProfileBundle, SavedAudioGain, SavedBrightness,
        SavedEffectColor, SavedLightingEffect as Effect, SavedLightingEffectKind as Kind,
        SavedMatEffect, SavedMatModel, SavedMatSwitchOff, SavedReactiveDuration,
        SavedTidalDirection, SavedWaveDirection, Workspace, WorkspaceEdit, WorkspaceError,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

// Original stock files and every edited export produced by the isolated reference replay.
type MatExports = (SavedMatModel, &'static [u8], &'static [&'static [u8]]);
const EXPORTS: &[MatExports] = &[
    (
        SavedMatModel::FireflyHardEdition,
        include_bytes!("fixtures/mousemat/stock-3072.synapse4"),
        &[
            include_bytes!("fixtures/mousemat/edited-3072-0.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-1.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-2.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-3.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-4.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-5.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-6.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-7.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-8.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-9.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-10.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-11.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-12.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3072-13.synapse4"),
        ],
    ),
    (
        SavedMatModel::GoliathusChroma,
        include_bytes!("fixtures/mousemat/stock-3073.synapse4"),
        &[
            include_bytes!("fixtures/mousemat/edited-3073-0.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-1.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-2.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-3.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-4.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-5.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-6.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-7.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-8.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-9.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-10.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3073-11.synapse4"),
        ],
    ),
    (
        SavedMatModel::GoliathusExtendedChroma,
        include_bytes!("fixtures/mousemat/stock-3074.synapse4"),
        &[
            include_bytes!("fixtures/mousemat/edited-3074-0.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-1.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-2.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-3.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-4.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-5.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-6.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-7.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-8.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-9.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-10.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3074-11.synapse4"),
        ],
    ),
    (
        SavedMatModel::FireflyV2,
        include_bytes!("fixtures/mousemat/stock-3076.synapse4"),
        &[
            include_bytes!("fixtures/mousemat/edited-3076-0.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-1.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-2.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-3.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-4.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-5.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-6.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-7.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-8.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-9.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-10.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-11.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-12.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3076-13.synapse4"),
        ],
    ),
    (
        SavedMatModel::StriderChroma,
        include_bytes!("fixtures/mousemat/stock-3077.synapse4"),
        &[
            include_bytes!("fixtures/mousemat/edited-3077-0.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-1.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-2.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-3.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-4.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-5.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-6.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-7.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-8.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-9.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-10.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-11.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-12.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3077-13.synapse4"),
        ],
    ),
    (
        SavedMatModel::GoliathusChroma3Xl,
        include_bytes!("fixtures/mousemat/stock-3078.synapse4"),
        &[
            include_bytes!("fixtures/mousemat/edited-3078-0.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-1.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-2.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-3.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-4.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-5.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-6.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-7.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-8.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-9.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-10.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3078-11.synapse4"),
        ],
    ),
    (
        SavedMatModel::FireflyV2Pro,
        include_bytes!("fixtures/mousemat/stock-3080.synapse4"),
        &[
            include_bytes!("fixtures/mousemat/edited-3080-0.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-1.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-2.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-3.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-4.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-5.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-6.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-7.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-8.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-9.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-10.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-11.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-12.synapse4"),
            include_bytes!("fixtures/mousemat/edited-3080-13.synapse4"),
        ],
    ),
];

fn import(bytes: &[u8]) -> ProfileBundle {
    Synapse4File::from_bytes(bytes)
        .unwrap()
        .draft_mat_profile(0)
        .unwrap()
}

fn mat(bundle: &ProfileBundle) -> &ImportedMatProfile {
    bundle.profile.imported_mats.values().next().unwrap()
}

#[test]
fn all_original_brightness_and_effect_exports_round_trip() {
    let mut total = 0;
    for &(model, stock, edited) in EXPORTS {
        let stock = import(stock);
        assert_eq!(mat(&stock).model, model);
        assert_eq!(
            mat(&stock),
            mat(&ProfileBundle::mat_default_profile("Factory".into(), model))
        );
        assert!(stock.profile.devices.is_empty() && stock.macros.is_empty());
        let initial_effect = mat(&stock).quick_effect;
        let green = [0, 255, 0];
        let brightness_edits = [
            (true, 25),
            (true, 0),
            (false, 0),
            (true, 0),
            (true, 100),
            (false, 100),
            (true, 100),
        ];
        let effects = [
            Effect::Audio {
                color: Some(green),
                gain: SavedAudioGain::try_from(4).unwrap(),
            },
            Effect::Breathing {
                first: SavedEffectColor::Rgb(green),
                second: SavedEffectColor::Blank,
                random: false,
            },
            Effect::Reactive {
                color: green,
                duration: SavedReactiveDuration::Medium,
            },
            Effect::Spectrum,
            Effect::Static { color: green },
            Effect::Tidal {
                first: SavedEffectColor::Rgb(green),
                second: SavedEffectColor::Rgb([0, 0, 255]),
                random: false,
                direction: SavedTidalDirection::Out,
            },
            Effect::Wave {
                direction: if model == SavedMatModel::FireflyV2Pro {
                    SavedWaveDirection::Right
                } else {
                    SavedWaveDirection::Anticlockwise
                },
            },
        ];
        let limits = model.effect_limits();
        assert_eq!(edited.len(), brightness_edits.len() + limits.kinds.len());
        let mut workspace = Workspace::default();
        let profile_id = workspace
            .import_profile(stock.clone(), ImportConflict::Reject)
            .unwrap();
        let (&device, before) = stock.profile.imported_mats.first_key_value().unwrap();
        let mut current = before.clone();
        for (index, bytes) in edited.iter().enumerate() {
            let imported = import(bytes);
            let observed = mat(&imported);
            assert_eq!(observed.model, model);
            if let Some(&(enabled, percent)) = brightness_edits.get(index) {
                assert_eq!(observed.brightness, SavedBrightness { enabled, percent });
                assert_eq!(observed.quick_effect, initial_effect);
            } else {
                let effect = effects[index - brightness_edits.len()];
                assert_eq!(
                    observed.brightness,
                    SavedBrightness {
                        enabled: true,
                        percent: 100
                    }
                );
                assert_eq!(observed.quick_effect, SavedMatEffect::Configured(effect));
                assert_eq!(limits.default_effect(effect.kind()), effect);
            }
            workspace
                .edit(WorkspaceEdit::EditSavedMatLighting {
                    profile: profile_id,
                    device,
                    expected: current.clone(),
                    edited: observed.clone(),
                })
                .unwrap();
            current = observed.clone();
            assert_eq!(
                mat(&workspace.export_profile(profile_id).unwrap()),
                &current
            );
            assert_eq!(
                decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap(),
                workspace
            );
            total += 1;
        }
        assert!(
            workspace.edit(WorkspaceEdit::EditSavedMatLighting {
                profile: profile_id,
                device,
                expected: before.clone(),
                edited: before.clone(),
            }) == Err(WorkspaceError::Conflict)
        );
    }
    assert_eq!(total, 92);
}

#[test]
fn invalid_mat_identity_brightness_and_effects_are_rejected() {
    let mut bundle =
        ProfileBundle::mat_default_profile("Mat".into(), SavedMatModel::GoliathusChroma);
    let (&device, initial) = bundle.profile.imported_mats.first_key_value().unwrap();
    let initial = initial.clone();
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle.clone(), ImportConflict::Reject)
        .unwrap();
    let mut invalid_settings = initial.clone();
    invalid_settings.brightness.percent = 101;
    assert!(matches!(
        workspace.edit(WorkspaceEdit::EditSavedMatLighting {
            profile,
            device,
            expected: initial.clone(),
            edited: invalid_settings
        }),
        Err(WorkspaceError::Invalid(_))
    ));
    let mut wrong_model = initial.clone();
    wrong_model.model = SavedMatModel::FireflyV2;
    assert!(matches!(
        workspace.edit(WorkspaceEdit::EditSavedMatLighting {
            profile,
            device,
            expected: initial.clone(),
            edited: wrong_model
        }),
        Err(WorkspaceError::Invalid(_))
    ));
    let unsupported = Effect::Wave {
        direction: SavedWaveDirection::Right,
    };
    assert!(!initial.model.effect_limits().kinds.contains(&Kind::Wave));
    bundle
        .profile
        .imported_mats
        .get_mut(&device)
        .unwrap()
        .quick_effect = SavedMatEffect::Configured(unsupported);
    assert!(bundle.validate().is_err());
    let mut file = Synapse4File::from_bytes(EXPORTS[0].1).unwrap();
    file.category = "MOUSE".into();
    assert!(file.draft_mat_profile(0).is_err());
    file.category = "MOUSEMAT".into();
    file.product_id = 3075;
    assert!(file.draft_mat_profile(0).is_err());
}

const CUSTOM: &[(SavedMatModel, &[&[u8]])] = &[
    (
        SavedMatModel::FireflyHardEdition,
        &[
            include_bytes!("fixtures/mousemat/custom-3072-0.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-1.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-2.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-3.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-4.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-5.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-6.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-7.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-8.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-9.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-10.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-11.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-12.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-13.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-14.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-15.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-16.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3072-17.synapse4"),
        ],
    ),
    (
        SavedMatModel::GoliathusChroma,
        &[
            include_bytes!("fixtures/mousemat/custom-3073-0.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3073-1.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3073-2.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3073-3.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3073-4.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3073-5.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3073-6.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3073-7.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3073-8.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3073-9.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3073-10.synapse4"),
        ],
    ),
    (
        SavedMatModel::GoliathusExtendedChroma,
        &[
            include_bytes!("fixtures/mousemat/custom-3074-0.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3074-1.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3074-2.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3074-3.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3074-4.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3074-5.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3074-6.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3074-7.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3074-8.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3074-9.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3074-10.synapse4"),
        ],
    ),
    (
        SavedMatModel::FireflyV2,
        &[
            include_bytes!("fixtures/mousemat/custom-3076-0.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-1.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-2.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-3.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-4.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-5.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-6.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-7.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-8.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-9.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-10.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-11.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-12.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-13.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-14.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-15.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-16.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3076-17.synapse4"),
        ],
    ),
    (
        SavedMatModel::StriderChroma,
        &[
            include_bytes!("fixtures/mousemat/custom-3077-0.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-1.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-2.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-3.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-4.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-5.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-6.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-7.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-8.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-9.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-10.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-11.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-12.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-13.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-14.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-15.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-16.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3077-17.synapse4"),
        ],
    ),
    (
        SavedMatModel::GoliathusChroma3Xl,
        &[
            include_bytes!("fixtures/mousemat/custom-3078-0.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3078-1.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3078-2.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3078-3.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3078-4.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3078-5.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3078-6.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3078-7.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3078-8.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3078-9.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3078-10.synapse4"),
        ],
    ),
    (
        SavedMatModel::FireflyV2Pro,
        &[
            include_bytes!("fixtures/mousemat/custom-3080-0.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-1.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-2.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-3.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-4.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-5.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-6.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-7.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-8.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-9.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-10.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-11.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-12.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-13.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-14.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-15.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-16.synapse4"),
            include_bytes!("fixtures/mousemat/custom-3080-17.synapse4"),
        ],
    ),
];

#[test]
fn all_original_custom_effect_exports_preserve_the_parameter_changes() {
    let mut total = 0;
    for &(model, exports) in CUSTOM {
        let first = SavedEffectColor::Rgb([0x24, 0x68, 0xac]);
        let second = SavedEffectColor::Rgb([0xac, 0x68, 0x24]);
        let rgb = [0x24, 0x68, 0xac];
        let wave = model.effect_limits().wave_directions;
        let mut expected = Vec::new();
        if let [first, second] = wave {
            expected.push(Effect::Wave { direction: *first });
            expected.push(Effect::Wave { direction: *second });
        }
        expected.push(Effect::Static { color: rgb });
        for (second, random) in [
            (SavedEffectColor::Blank, false),
            (second, false),
            (second, true),
            (second, false),
        ] {
            expected.push(Effect::Breathing {
                first,
                second,
                random,
            });
        }
        for duration in [
            SavedReactiveDuration::Medium,
            SavedReactiveDuration::Short,
            SavedReactiveDuration::Long,
        ] {
            expected.push(Effect::Reactive {
                color: rgb,
                duration,
            });
        }
        for gain in [7, 1, 16] {
            expected.push(Effect::Audio {
                color: None,
                gain: SavedAudioGain::try_from(gain).unwrap(),
            });
        }
        if model.effect_limits().kinds.contains(&Kind::Tidal) {
            for (second, random, direction) in [
                (
                    SavedEffectColor::Rgb([0, 0, 255]),
                    false,
                    SavedTidalDirection::Out,
                ),
                (second, false, SavedTidalDirection::Out),
                (second, true, SavedTidalDirection::Out),
                (second, false, SavedTidalDirection::Out),
                (second, false, SavedTidalDirection::In),
            ] {
                expected.push(Effect::Tidal {
                    first,
                    second,
                    random,
                    direction,
                });
            }
        }
        assert_eq!(expected.len(), exports.len());
        let stock = ProfileBundle::mat_default_profile("Stock".into(), model);
        let (&device, before) = stock.profile.imported_mats.first_key_value().unwrap();
        let mut current = before.clone();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock.clone(), ImportConflict::Reject)
            .unwrap();
        for (bytes, effect) in exports.iter().zip(expected) {
            let bundle = import(bytes);
            let observed = mat(&bundle);
            assert_eq!(observed.model, model);
            assert_eq!(observed.brightness, before.brightness);
            assert_eq!(observed.quick_effect, SavedMatEffect::Configured(effect));
            workspace
                .edit(WorkspaceEdit::EditSavedMatLighting {
                    profile,
                    device,
                    expected: current.clone(),
                    edited: observed.clone(),
                })
                .unwrap();
            current = observed.clone();
            assert_eq!(mat(&workspace.export_profile(profile).unwrap()), &current);
            total += 1;
        }
        assert_eq!(
            decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap(),
            workspace
        );
    }
    assert_eq!(total, 105);
}

#[test]
fn original_display_switch_exports_preserve_the_latent_idle_settings() {
    let exports = [
        (
            include_bytes!("fixtures/mousemat/display-3072-0.synapse4").as_slice(),
            include_bytes!("fixtures/mousemat/display-3072-1.synapse4").as_slice(),
        ),
        (
            include_bytes!("fixtures/mousemat/display-3073-0.synapse4").as_slice(),
            include_bytes!("fixtures/mousemat/display-3073-1.synapse4").as_slice(),
        ),
        (
            include_bytes!("fixtures/mousemat/display-3074-0.synapse4").as_slice(),
            include_bytes!("fixtures/mousemat/display-3074-1.synapse4").as_slice(),
        ),
        (
            include_bytes!("fixtures/mousemat/display-3076-0.synapse4").as_slice(),
            include_bytes!("fixtures/mousemat/display-3076-1.synapse4").as_slice(),
        ),
        (
            include_bytes!("fixtures/mousemat/display-3077-0.synapse4").as_slice(),
            include_bytes!("fixtures/mousemat/display-3077-1.synapse4").as_slice(),
        ),
        (
            include_bytes!("fixtures/mousemat/display-3078-0.synapse4").as_slice(),
            include_bytes!("fixtures/mousemat/display-3078-1.synapse4").as_slice(),
        ),
        (
            include_bytes!("fixtures/mousemat/display-3080-0.synapse4").as_slice(),
            include_bytes!("fixtures/mousemat/display-3080-1.synapse4").as_slice(),
        ),
    ];
    for (model, (display_on, latent_idle)) in SavedMatModel::ALL.into_iter().zip(exports) {
        let on = import(display_on);
        let idle = import(latent_idle);
        assert_eq!(mat(&on).model, model);
        assert_eq!(mat(&idle).model, model);
        assert_eq!(
            mat(&on).switch_off,
            SavedMatSwitchOff {
                display_off: true,
                idle_enabled: false,
                idle_minutes: 1,
            }
        );
        assert_eq!(
            mat(&idle).switch_off,
            SavedMatSwitchOff {
                display_off: false,
                idle_enabled: true,
                idle_minutes: 13,
            }
        );
        let (&device, before) = idle.profile.imported_mats.first_key_value().unwrap();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(idle.clone(), ImportConflict::Reject)
            .unwrap();
        let mut edited = before.clone();
        edited.switch_off.display_off = true;
        workspace
            .edit(WorkspaceEdit::EditSavedMatLighting {
                profile,
                device,
                expected: before.clone(),
                edited: edited.clone(),
            })
            .unwrap();
        assert_eq!(mat(&workspace.export_profile(profile).unwrap()), &edited);
        assert_eq!(
            decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap(),
            workspace
        );
        let mut invalid = edited.clone();
        invalid.switch_off.idle_minutes = 2;
        assert!(matches!(
            workspace.edit(WorkspaceEdit::EditSavedMatLighting {
                profile,
                device,
                expected: edited,
                edited: invalid,
            }),
            Err(WorkspaceError::Invalid(_))
        ));
    }
}
