use razinux_core::{
    synapse4::{Record, Synapse4File},
    workspace::{
        HEADSET_EQ_FREQUENCIES_HZ, ImportConflict, SavedAudioLevel, SavedHeadsetEqMode,
        SavedHeadsetModel, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

const CHANGED: [i8; 10] = [3, -2, 1, -1, 0, 2, -3, 4, -4, 5];
const REFERENCE: [(SavedHeadsetModel, &[u8], &[u8]); 3] = [
    (
        SavedHeadsetModel::BlackSharkV2HyperSpeed,
        include_bytes!("fixtures/headset-stock-1390.synapse4"),
        include_bytes!("fixtures/headset-edited-1390.synapse4"),
    ),
    (
        SavedHeadsetModel::KrakenV4,
        include_bytes!("fixtures/headset-stock-1387.synapse4"),
        include_bytes!("fixtures/headset-edited-1387.synapse4"),
    ),
    (
        SavedHeadsetModel::KrakenV3Pro,
        include_bytes!("fixtures/headset-stock-1325.synapse4"),
        include_bytes!("fixtures/headset-edited-1325.synapse4"),
    ),
];

const BLACKSHARK_REFERENCE: [(SavedHeadsetModel, &[u8], &[u8]); 2] = [
    (
        SavedHeadsetModel::BlackSharkV2Pro2020,
        include_bytes!("fixtures/headset-stock-1320.synapse4"),
        include_bytes!("fixtures/headset-edited-1320.synapse4"),
    ),
    (
        SavedHeadsetModel::BlackSharkV2Pro2023,
        include_bytes!("fixtures/headset-stock-1365.synapse4"),
        include_bytes!("fixtures/headset-edited-1365.synapse4"),
    ),
];

const KRAKEN_REFERENCE: [(SavedHeadsetModel, &[u8], &[u8]); 3] = [
    (
        SavedHeadsetModel::KrakenV3HyperSense,
        include_bytes!("fixtures/headset-stock-1331.synapse4"),
        include_bytes!("fixtures/headset-editor-sequence-1331.synapse4"),
    ),
    (
        SavedHeadsetModel::KrakenV3,
        include_bytes!("fixtures/headset-stock-1353.synapse4"),
        include_bytes!("fixtures/headset-editor-sequence-1353.synapse4"),
    ),
    (
        SavedHeadsetModel::KrakenKittyV2Pro,
        include_bytes!("fixtures/headset-stock-1364.synapse4"),
        include_bytes!("fixtures/headset-editor-sequence-1364.synapse4"),
    ),
];

const BARRACUDA_REFERENCE: [(SavedHeadsetModel, &[u8], &[u8]); 4] = [
    (
        SavedHeadsetModel::BarracudaPro,
        include_bytes!("fixtures/headset-stock-1337.synapse4"),
        include_bytes!("fixtures/headset-editor-sequence-1337.synapse4"),
    ),
    (
        SavedHeadsetModel::Barracuda24,
        include_bytes!("fixtures/headset-stock-1339.synapse4"),
        include_bytes!("fixtures/headset-editor-sequence-1339.synapse4"),
    ),
    (
        SavedHeadsetModel::BarracudaPro1411,
        include_bytes!("fixtures/headset-stock-1411.synapse4"),
        include_bytes!("fixtures/headset-editor-sequence-1411.synapse4"),
    ),
    (
        SavedHeadsetModel::Barracuda24Variant1412,
        include_bytes!("fixtures/headset-stock-1412.synapse4"),
        include_bytes!("fixtures/headset-editor-sequence-1412.synapse4"),
    ),
];

#[test]
fn exact_headset_exports_preserve_all_saved_playback_banks() {
    assert_eq!(
        HEADSET_EQ_FREQUENCIES_HZ,
        [31, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
    );
    for (model, stock, edited) in REFERENCE.into_iter().chain(BLACKSHARK_REFERENCE) {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let edited = Synapse4File::from_bytes(edited)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (_, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let (&id, after) = edited.profile.imported_headsets.first_key_value().unwrap();
        assert_eq!(before.model, model);
        assert_eq!(after.model, model);
        assert_eq!(
            before.playback_equalizer.as_ref().unwrap().selected_mode,
            SavedHeadsetEqMode::Standard
        );
        assert_eq!(
            after.playback_equalizer.as_ref().unwrap().selected_mode,
            SavedHeadsetEqMode::Standard
        );
        assert_eq!(
            before
                .playback_equalizer
                .as_ref()
                .unwrap()
                .selected_preset()
                .unwrap()
                .name,
            if model == SavedHeadsetModel::KrakenV4 {
                "music"
            } else {
                "game"
            }
        );
        assert_eq!(
            before
                .playback_equalizer
                .as_ref()
                .unwrap()
                .current_frequency_data_db,
            None
        );
        assert_eq!(
            before
                .playback_equalizer
                .as_ref()
                .unwrap()
                .standard
                .presets
                .len(),
            4
        );
        assert_eq!(
            before
                .playback_equalizer
                .as_ref()
                .unwrap()
                .esports
                .as_ref()
                .map(|b| b.presets.len()),
            if model == SavedHeadsetModel::KrakenV4 {
                None
            } else {
                Some(5)
            }
        );
        let mut expected = before.clone();
        expected
            .playback_equalizer
            .as_mut()
            .unwrap()
            .standard
            .selected = "custom".into();
        expected
            .playback_equalizer
            .as_mut()
            .unwrap()
            .standard
            .presets
            .iter_mut()
            .find(|p| p.name == "custom")
            .unwrap()
            .current_db = CHANGED;
        expected
            .playback_equalizer
            .as_mut()
            .unwrap()
            .current_frequency_data_db = Some(CHANGED);
        assert_eq!(*after, expected);
        assert!(edited.profile.devices.is_empty() && edited.macros.is_empty());
        let mut workspace = Workspace::default();
        let profile_id = workspace
            .import_profile(edited, ImportConflict::Reject)
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened, workspace);
        let exported = reopened.export_profile(profile_id).unwrap();
        assert_eq!(exported.profile.imported_headsets[&id], expected);
        assert!(exported.profile.devices.is_empty());
        let mut copied_workspace = reopened;
        let copied = copied_workspace
            .edit(WorkspaceEdit::CreateProfile {
                name: format!("Copy of {}", exported.profile.name),
                description: exported.profile.description,
                devices: exported.profile.devices,
                device_names: exported.profile.device_names,
                imported_mice: exported.profile.imported_mice,
                imported_keyboards: exported.profile.imported_keyboards,
                imported_headsets: exported.profile.imported_headsets,
                imported_mats: exported.profile.imported_mats,
                mouse_macros: exported.profile.mouse_macros,
                mouse_keys: exported.profile.mouse_keys,
                mouse_buttons: exported.profile.mouse_buttons,
                mouse_layer_triggers: exported.profile.mouse_layer_triggers,
            })
            .unwrap()
            .profile
            .unwrap();
        assert_eq!(
            copied_workspace
                .export_profile(copied)
                .unwrap()
                .profile
                .imported_headsets[&id],
            expected
        );
    }
}

#[test]
fn malformed_or_unmapped_equaliser_data_is_refused() {
    let source = REFERENCE[1].2;
    let mutations: [fn(&mut serde_json::Value); 5] = [
        |payload: &mut serde_json::Value| {
            payload["audioEqualizer"]["presets"]["standard"][3]["current"][0] = 13.into()
        },
        |payload: &mut serde_json::Value| {
            payload["audioEqualizer"]["presets"]["standard"][3]["current"]
                .as_array_mut()
                .unwrap()
                .pop();
        },
        |payload: &mut serde_json::Value| {
            payload["audioEqualizer"]["presets"]["selectedPreset"]["standard"] = "missing".into()
        },
        |payload: &mut serde_json::Value| {
            payload["audioEqualizer"]["selectedMode"] = "esports".into()
        },
        |payload: &mut serde_json::Value| {
            payload["audioEqualizer"]["presets"]["standard"][1]["name"] = "game".into()
        },
    ];
    for mutate in mutations {
        let mut file = Synapse4File::from_bytes(source).unwrap();
        let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
            panic!("expected decoded reference")
        };
        mutate(payload);
        assert!(file.draft_headset_profile(0).is_err());
    }
    let mut file = Synapse4File::from_bytes(source).unwrap();
    file.category = "MOUSE".into();
    assert!(file.draft_headset_profile(0).is_err());
}

#[test]
fn saved_eq_edits_match_original_renderer_and_middleware_sequence() {
    for (model, stock, expected) in [
        (
            SavedHeadsetModel::BlackSharkV2HyperSpeed,
            REFERENCE[0].1,
            include_bytes!("fixtures/headset-editor-sequence-1390.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::KrakenV4,
            REFERENCE[1].1,
            include_bytes!("fixtures/headset-editor-sequence-1387.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::KrakenV3Pro,
            REFERENCE[2].1,
            include_bytes!("fixtures/headset-editor-sequence-1325.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV2Pro2020,
            BLACKSHARK_REFERENCE[0].1,
            include_bytes!("fixtures/headset-editor-sequence-1320.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV2Pro2023,
            BLACKSHARK_REFERENCE[1].1,
            include_bytes!("fixtures/headset-editor-sequence-1365.synapse4").as_slice(),
        ),
    ]
    .into_iter()
    .chain(KRAKEN_REFERENCE)
    .chain(BARRACUDA_REFERENCE)
    {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let expected = Synapse4File::from_bytes(expected)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, headset) = stock.profile.imported_headsets.first_key_value().unwrap();
        let (_, expected) = expected
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap();
        let base_headset = headset.clone();
        let base = headset.playback_equalizer.clone().unwrap();
        let mut edited = base.clone();
        assert!(edited.select_preset(model, "movie"));
        let original_movie = edited.selected_preset().unwrap().current_db;
        let mut gains = original_movie;
        let max = *model.playback_eq_gain_db().end();
        gains[0] = max;
        gains[9] = -max;
        assert!(edited.set_current_gains(model, gains));
        assert_eq!(edited.current_frequency_data_db, Some(gains));
        assert!(edited.restore_selected_defaults(model));
        assert_eq!(edited.selected_preset().unwrap().current_db, original_movie);
        assert!(edited.set_current_gains(model, [0; 10]));
        assert!(edited.select_preset(model, "custom"));
        assert!(edited.set_current_gains(model, CHANGED));
        if model == SavedHeadsetModel::KrakenV4 {
            let previous = edited.clone();
            assert!(!edited.select_mode(model, SavedHeadsetEqMode::Esports));
            assert_eq!(edited, previous);
        } else {
            assert!(edited.select_mode(model, SavedHeadsetEqMode::Esports));
            assert_eq!(edited.selected_preset().unwrap().name, "apexLegends");
            assert!(edited.select_preset(model, "csgo"));
            let mut gains = edited.selected_preset().unwrap().current_db;
            gains[5] = max;
            assert!(edited.set_current_gains(model, gains));
            assert!(edited.select_mode(model, SavedHeadsetEqMode::Standard));
        }
        assert_eq!(Some(edited.clone()), expected.playback_equalizer);
        let before_invalid = edited.clone();
        assert!(!edited.select_preset(model, "nonexistent"));
        assert!(!edited.set_current_gains(model, [max + 1; 10]));
        assert_eq!(edited, before_invalid);
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        let edit = |expected, edited| {
            let mut original = base_headset.clone();
            original.playback_equalizer = Some(expected);
            let mut changed = base_headset.clone();
            changed.playback_equalizer = Some(edited);
            WorkspaceEdit::EditSavedHeadsetAudio {
                profile,
                device,
                expected: original,
                edited: changed,
            }
        };
        let mut tampered = edited.clone();
        tampered.standard.presets[0].default_db[0] = 0;
        assert!(workspace.edit(edit(base.clone(), tampered)).is_err());
        let mut tampered = edited.clone();
        tampered.current_frequency_data_db = None;
        assert!(workspace.edit(edit(base.clone(), tampered)).is_err());
        workspace.edit(edit(base.clone(), edited.clone())).unwrap();
        assert!(workspace.edit(edit(base, edited.clone())).is_err());
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(
            reopened.profile.imported_headsets[&device].playback_equalizer,
            Some(edited)
        );
        assert!(reopened.profile.devices.is_empty());
    }
}

#[test]
fn saved_playback_enhancements_match_original_exports_and_preserve_eq() {
    use razinux_core::workspace::SavedPlaybackEnhancement::{
        BassBoost, SoundNormalisation, VoiceClarity,
    };
    let outputs = [
        include_bytes!("fixtures/headset-enhancement-1390.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1387.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1325.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1320.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1365.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1331.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1353.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1364.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1427.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1337.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1339.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1411.synapse4").as_slice(),
        include_bytes!("fixtures/headset-enhancement-1412.synapse4").as_slice(),
    ];
    for ((model, stock, _), output) in REFERENCE
        .into_iter()
        .chain(BLACKSHARK_REFERENCE)
        .chain(KRAKEN_REFERENCE)
        .chain([(
            SavedHeadsetModel::BarracudaV2Pro,
            include_bytes!("fixtures/headset-stock-1427.synapse4").as_slice(),
            include_bytes!("fixtures/headset-editor-sequence-1427.synapse4").as_slice(),
        )])
        .chain(BARRACUDA_REFERENCE)
        .zip(outputs)
    {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let imported = Synapse4File::from_bytes(output)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        let expected = imported
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap()
            .1;
        let mut edited = before.clone();
        let enhancements = edited.playback_enhancements.as_mut().unwrap();
        assert!(!enhancements.set_level(BassBoost, 10));
        if model.may_omit_saved_voice_clarity() {
            assert!(enhancements.voice_clarity.is_none());
            assert_eq!(enhancements.setting(VoiceClarity).level, 10);
            assert!(!enhancements.set_level(VoiceClarity, 10));
            assert!(enhancements.voice_clarity.is_none());
            let mut unrelated = enhancements.clone();
            unrelated.set_enabled(model, BassBoost, true);
            assert!(unrelated.set_level(BassBoost, 10));
            assert!(unrelated.voice_clarity.is_none());
        }
        let sequence = if model.enhancements_exclusive() {
            [
                (SoundNormalisation, 66),
                (BassBoost, 10),
                (VoiceClarity, 100),
            ]
        } else {
            [
                (BassBoost, 10),
                (SoundNormalisation, 66),
                (VoiceClarity, 100),
            ]
        };
        for (effect, value) in sequence {
            enhancements.set_enabled(model, effect, true);
            assert!(enhancements.set_level(effect, value));
            assert!(!enhancements.set_level(effect, 9));
            assert!(!enhancements.set_level(effect, 101));
            enhancements.set_enabled(model, effect, false);
            assert_eq!(enhancements.setting(effect).level, value);
            enhancements.set_enabled(model, effect, true);
        }
        assert_eq!(&edited, expected);
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        let edit = |updated| WorkspaceEdit::EditSavedHeadsetAudio {
            profile,
            device,
            expected: before.clone(),
            edited: updated,
        };
        let mut tampered = edited.clone();
        tampered
            .playback_enhancements
            .as_mut()
            .unwrap()
            .bass_boost
            .level = 101;
        assert!(workspace.edit(edit(tampered)).is_err());
        let mut tampered = edited.clone();
        tampered.playback_enhancements = None;
        assert!(workspace.edit(edit(tampered)).is_err());
        if model.enhancements_exclusive() {
            let mut tampered = edited.clone();
            tampered
                .playback_enhancements
                .as_mut()
                .unwrap()
                .bass_boost
                .enabled = true;
            assert!(workspace.edit(edit(tampered)).is_err());
        }
        workspace.edit(edit(edited.clone())).unwrap();
        assert!(workspace.edit(edit(edited.clone())).is_err());
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(reopened.profile.imported_headsets[&device], edited);
        assert!(reopened.profile.devices.is_empty());
    }
}

#[test]
fn saved_microphone_settings_match_original_writers_and_preserve_playback() {
    use razinux_core::workspace::SavedMicrophoneControl::{
        NoiseReduction, Sidetone, VoiceClarity, VolumeNormalisation,
    };
    let outputs = [
        include_bytes!("fixtures/headset-microphone-1390.synapse4").as_slice(),
        include_bytes!("fixtures/headset-microphone-1387.synapse4").as_slice(),
        include_bytes!("fixtures/headset-microphone-1325.synapse4").as_slice(),
        include_bytes!("fixtures/headset-microphone-1320.synapse4").as_slice(),
        include_bytes!("fixtures/headset-microphone-1365.synapse4").as_slice(),
        include_bytes!("fixtures/headset-microphone-1331.synapse4").as_slice(),
        include_bytes!("fixtures/headset-microphone-1353.synapse4").as_slice(),
        include_bytes!("fixtures/headset-microphone-1364.synapse4").as_slice(),
    ];
    for ((model, stock, _), output) in REFERENCE
        .into_iter()
        .chain(BLACKSHARK_REFERENCE)
        .chain(KRAKEN_REFERENCE)
        .zip(outputs)
    {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let measured = Synapse4File::from_bytes(output)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        let mut edited = before.clone();
        let settings = edited.microphone.as_mut().unwrap();
        assert!(!settings.setting(Sidetone).unwrap().enabled);
        assert_eq!(settings.setting(Sidetone).unwrap().level, 50);
        settings.set_enabled(model, Sidetone, true);
        assert!(settings.set_level(model, Sidetone, 25));
        assert!(settings.set_level(model, Sidetone, 0));
        assert!(!settings.setting(Sidetone).unwrap().enabled);
        assert!(!settings.set_level(model, Sidetone, 100));
        settings.set_enabled(model, Sidetone, true);
        assert!(settings.set_level(model, Sidetone, 100));
        settings.set_enabled(model, Sidetone, false);
        for (control, level) in [
            (VolumeNormalisation, 10),
            (VoiceClarity, 66),
            (NoiseReduction, 100),
        ] {
            settings.set_enabled(model, control, true);
            assert!(settings.set_level(model, control, level));
            assert!(!settings.set_level(model, control, 9));
            assert!(!settings.set_level(model, control, 101));
            settings.set_enabled(model, control, false);
            assert_eq!(settings.setting(control).unwrap().level, level);
            settings.set_enabled(model, control, true);
        }
        assert_eq!(
            &edited,
            measured
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        let edit = |updated| WorkspaceEdit::EditSavedHeadsetAudio {
            profile,
            device,
            expected: before.clone(),
            edited: updated,
        };
        let mut invalid = edited.clone();
        invalid
            .microphone
            .as_mut()
            .unwrap()
            .noise_reduction
            .as_mut()
            .unwrap()
            .level = 101;
        assert!(workspace.edit(edit(invalid)).is_err());
        let mut invalid = edited.clone();
        invalid.microphone = None;
        assert!(workspace.edit(edit(invalid)).is_err());
        workspace.edit(edit(edited.clone())).unwrap();
        assert!(workspace.edit(edit(edited.clone())).is_err());
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
        assert!(reopened.profiles[0].devices.is_empty());
    }
}

#[test]
fn saved_microphone_equalizer_matches_measured_presets_and_custom_edits() {
    use razinux_core::workspace::SavedMicrophoneEqMode::{self, *};
    for (model, product, stock) in [
        (REFERENCE[0].0, 1390, REFERENCE[0].1),
        (REFERENCE[1].0, 1387, REFERENCE[1].1),
        (REFERENCE[2].0, 1325, REFERENCE[2].1),
        (BLACKSHARK_REFERENCE[0].0, 1320, BLACKSHARK_REFERENCE[0].1),
        (BLACKSHARK_REFERENCE[1].0, 1365, BLACKSHARK_REFERENCE[1].1),
        (KRAKEN_REFERENCE[0].0, 1331, KRAKEN_REFERENCE[0].1),
        (KRAKEN_REFERENCE[1].0, 1353, KRAKEN_REFERENCE[1].1),
        (KRAKEN_REFERENCE[2].0, 1364, KRAKEN_REFERENCE[2].1),
        (BARRACUDA_REFERENCE[0].0, 1337, BARRACUDA_REFERENCE[0].1),
        (BARRACUDA_REFERENCE[1].0, 1339, BARRACUDA_REFERENCE[1].1),
        (BARRACUDA_REFERENCE[2].0, 1411, BARRACUDA_REFERENCE[2].1),
        (BARRACUDA_REFERENCE[3].0, 1412, BARRACUDA_REFERENCE[3].1),
    ] {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/headset-microphone-eq-{product}.json"
        ));
        let records: Vec<serde_json::Value> =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        let mut edited = before.clone();
        let equalizer = edited.microphone_equalizer.as_mut().unwrap();
        let mut expected = Vec::new();
        for &mode in SavedMicrophoneEqMode::choices(model) {
            assert!(equalizer.select_mode(model, mode));
            expected.push(equalizer.clone());
            let expected_gains = match (model, mode) {
                (SavedHeadsetModel::KrakenV3HyperSense | SavedHeadsetModel::KrakenV3, MicBoost) => {
                    Some([0, 2, 3, 4, 5, 5, 5, 4, 3, 1])
                }
                (
                    SavedHeadsetModel::KrakenV3HyperSense | SavedHeadsetModel::KrakenV3,
                    Broadcast,
                ) => Some([4, 4, 4, 3, -2, -7, -4, -2, -3, -5]),
                (
                    SavedHeadsetModel::KrakenV3HyperSense | SavedHeadsetModel::KrakenV3,
                    Conference,
                ) => Some([-8, -7, -5, -3, -1, 1, 3, 2, 1, 0]),
                (SavedHeadsetModel::KrakenKittyV2Pro, MicBoost) => {
                    Some([0, 3, 5, 5, 5, 5, 5, 5, 4, 3])
                }
                (SavedHeadsetModel::KrakenKittyV2Pro, Broadcast) => {
                    Some([4, 4, 4, 0, 0, 0, 0, 2, 2, 2])
                }
                (SavedHeadsetModel::KrakenKittyV2Pro, Conference) => {
                    Some([-5, -2, 2, 2, 2, 2, 2, -3, -5, -5])
                }
                (
                    SavedHeadsetModel::BarracudaPro
                    | SavedHeadsetModel::BarracudaPro1411
                    | SavedHeadsetModel::Barracuda24
                    | SavedHeadsetModel::Barracuda24Variant1412,
                    MicBoost,
                ) => Some([0, 2, 3, 4, 5, 5, 5, 4, 3, 1]),
                (
                    SavedHeadsetModel::BarracudaPro | SavedHeadsetModel::BarracudaPro1411,
                    Broadcast,
                ) => Some([4, 4, 4, 3, -2, -5, -4, -2, -3, -5]),
                (
                    SavedHeadsetModel::BarracudaPro | SavedHeadsetModel::BarracudaPro1411,
                    Conference,
                ) => Some([-5, -5, -5, -3, -1, 1, 3, 2, 1, 0]),
                (
                    SavedHeadsetModel::Barracuda24 | SavedHeadsetModel::Barracuda24Variant1412,
                    Broadcast,
                ) => Some([4, 4, 4, 3, -2, -7, -4, -2, -3, -5]),
                (
                    SavedHeadsetModel::Barracuda24 | SavedHeadsetModel::Barracuda24Variant1412,
                    Conference,
                ) => Some([-8, -7, -5, -3, -1, 1, 3, 2, 1, 0]),
                _ => None,
            };
            if let Some(gains) = expected_gains {
                assert_eq!(equalizer.gains(model), Some(gains));
            }
        }
        if model == SavedHeadsetModel::KrakenV4 {
            assert!(!equalizer.select_mode(model, Custom));
            assert!(!equalizer.set_gains(model, [3; 10]));
            assert!(!equalizer.reset(model));
        } else {
            assert!(equalizer.select_mode(model, Default));
            expected.push(equalizer.clone());
            let mut custom = equalizer.gains(model).unwrap();
            let first_edited_band = match model {
                SavedHeadsetModel::BlackSharkV2Pro2020
                | SavedHeadsetModel::BlackSharkV2Pro2023
                | SavedHeadsetModel::KrakenV3HyperSense
                | SavedHeadsetModel::KrakenV3
                | SavedHeadsetModel::KrakenKittyV2Pro
                | SavedHeadsetModel::BarracudaPro
                | SavedHeadsetModel::BarracudaPro1411
                | SavedHeadsetModel::Barracuda24
                | SavedHeadsetModel::Barracuda24Variant1412 => 0,
                _ => 2,
            };
            let max = *model.microphone_eq_gain_db().end();
            custom[first_edited_band] = -max;
            assert!(equalizer.set_gains(model, custom));
            expected.push(equalizer.clone());
            custom[9] = max;
            assert!(equalizer.set_gains(model, custom));
            expected.push(equalizer.clone());
            assert!(equalizer.select_mode(model, Broadcast));
            expected.push(equalizer.clone());
            assert!(equalizer.select_mode(model, Custom));
            assert_eq!(equalizer.gains(model), Some(custom));
            expected.push(equalizer.clone());
            assert!(equalizer.reset(model));
            expected.push(equalizer.clone());
            assert!(!equalizer.set_gains(model, [max + 1; 10]));
        }
        assert_eq!(records.len(), expected.len());
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        let mut current = before.clone();
        for (record, expected_eq) in records.iter().zip(expected) {
            let measured = Synapse4File::from_bytes(&serde_json::to_vec(record).unwrap())
                .unwrap()
                .draft_headset_profile(0)
                .unwrap();
            let result = measured
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1;
            let mut next = current.clone();
            next.microphone_equalizer = Some(expected_eq);
            assert_eq!(&next, result);
            workspace
                .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                    profile,
                    device,
                    expected: current,
                    edited: next.clone(),
                })
                .unwrap();
            current = next;
        }
        let mut tampered = current.clone();
        tampered.microphone_equalizer.as_mut().unwrap().current_db = Some([3; 10]);
        assert!(
            workspace
                .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                    profile,
                    device,
                    expected: current.clone(),
                    edited: tampered
                })
                .is_err()
        );
        if model == SavedHeadsetModel::KrakenV4 {
            let mut tampered = current.clone();
            tampered.microphone_equalizer.as_mut().unwrap().custom_db = Some([3; 10]);
            assert!(
                workspace
                    .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                        profile,
                        device,
                        expected: current.clone(),
                        edited: tampered
                    })
                    .is_err()
            );
        }
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], current);
    }
}

#[test]
fn blackshark_v2_pro_2023_rejects_gains_above_the_measured_five_db_limit() {
    let mut file = Synapse4File::from_bytes(BLACKSHARK_REFERENCE[1].2).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected original exported profile")
    };
    payload["audioEqualizer"]["presets"]["standard"][3]["current"][0] = 6.into();
    assert!(file.draft_headset_profile(0).is_err());
}

#[test]
fn modern_blackshark_enhancements_match_original_exports_without_saved_eq() {
    use razinux_core::workspace::SavedPlaybackEnhancement::{
        BassBoost, SoundNormalisation, VoiceClarity,
    };
    for (model, stock, expected) in [
        (
            SavedHeadsetModel::BlackSharkV3Pro,
            include_bytes!("fixtures/headset-v3-stock-1398.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-playback-1398.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3,
            include_bytes!("fixtures/headset-v3-stock-1401.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-playback-1401.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3ProXbox,
            include_bytes!("fixtures/headset-v3-stock-2638.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-playback-2638.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3Xbox,
            include_bytes!("fixtures/headset-v3-stock-2641.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-playback-2641.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3ProPlayStation,
            include_bytes!("fixtures/headset-v3-stock-4124.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-playback-4124.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3PlayStation,
            include_bytes!("fixtures/headset-v3-stock-4126.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-playback-4126.synapse4").as_slice(),
        ),
    ] {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let expected = Synapse4File::from_bytes(expected)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        assert_eq!(before.model, model);
        assert!(before.playback_equalizer.is_none() && before.microphone_equalizer.is_none());
        let mut edited = before.clone();
        let settings = edited.playback_enhancements.as_mut().unwrap();
        for (effect, value) in [
            (SoundNormalisation, 66),
            (BassBoost, 10),
            (VoiceClarity, 100),
        ] {
            settings.set_enabled(model, effect, true);
            assert!(settings.set_level(effect, value));
            assert!(!settings.set_level(effect, 9));
            assert!(!settings.set_level(effect, 101));
        }
        settings.set_enabled(model, VoiceClarity, false);
        settings.set_enabled(model, VoiceClarity, true);
        assert_eq!(
            &edited,
            expected
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        let edit = |updated| WorkspaceEdit::EditSavedHeadsetAudio {
            profile,
            device,
            expected: before.clone(),
            edited: updated,
        };
        let mut invalid = edited.clone();
        invalid
            .playback_enhancements
            .as_mut()
            .unwrap()
            .bass_boost
            .enabled = true;
        assert!(workspace.edit(edit(invalid)).is_err());
        let mut invalid = edited.clone();
        invalid.playback_enhancements = None;
        assert!(workspace.edit(edit(invalid)).is_err());
        workspace.edit(edit(edited.clone())).unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
        assert!(reopened.profiles[0].devices.is_empty());
    }
}

#[test]
fn modern_blackshark_microphone_enhancements_match_original_exports() {
    use razinux_core::workspace::SavedMicrophoneControl::{
        NoiseReduction, Sensitivity, Sidetone, VoiceClarity, VolumeNormalisation,
    };
    for (model, stock, expected) in [
        (
            SavedHeadsetModel::BlackSharkV3Pro,
            include_bytes!("fixtures/headset-v3-stock-1398.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-mic-1398.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3,
            include_bytes!("fixtures/headset-v3-stock-1401.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-mic-1401.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3ProXbox,
            include_bytes!("fixtures/headset-v3-stock-2638.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-mic-2638.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3Xbox,
            include_bytes!("fixtures/headset-v3-stock-2641.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-mic-2641.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3ProPlayStation,
            include_bytes!("fixtures/headset-v3-stock-4124.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-mic-4124.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3PlayStation,
            include_bytes!("fixtures/headset-v3-stock-4126.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-mic-4126.synapse4").as_slice(),
        ),
    ] {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let expected = Synapse4File::from_bytes(expected)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        assert_eq!(before.model, model);
        let mut edited = before.clone();
        let settings = edited.microphone.as_mut().unwrap();
        assert!(settings.setting(Sidetone).is_none());
        assert_eq!(settings.setting(Sensitivity).unwrap().level, 2);
        assert!(!settings.set_level(model, Sidetone, 50));
        settings.set_enabled(model, Sidetone, true);
        assert!(settings.setting(Sidetone).is_none());
        for (control, level) in [
            (VolumeNormalisation, 10),
            (VoiceClarity, 66),
            (NoiseReduction, 100),
            (Sensitivity, 5),
        ] {
            settings.set_enabled(model, control, true);
            assert!(settings.set_level(model, control, level));
            assert!(!settings.set_level(model, control, control.range(model).min - 1));
            assert!(!settings.set_level(model, control, control.range(model).max + 1));
        }
        settings.set_enabled(model, Sensitivity, false);
        settings.set_enabled(model, Sensitivity, true);
        assert_eq!(
            &edited,
            expected
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        let edit = |updated| WorkspaceEdit::EditSavedHeadsetAudio {
            profile,
            device,
            expected: before.clone(),
            edited: updated,
        };
        let mut invalid = edited.clone();
        invalid
            .microphone
            .as_mut()
            .unwrap()
            .volume_normalisation
            .as_mut()
            .unwrap()
            .enabled = true;
        assert!(workspace.edit(edit(invalid)).is_err());
        let mut invalid = edited.clone();
        invalid.microphone.as_mut().unwrap().sensitivity = None;
        assert!(workspace.edit(edit(invalid)).is_err());
        workspace.edit(edit(edited.clone())).unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
        assert!(reopened.profiles[0].devices.is_empty());
    }
}

#[test]
fn modern_blackshark_game_chat_balance_matches_original_saved_exports() {
    for (model, stock, expected) in [
        (
            SavedHeadsetModel::BlackSharkV3Pro,
            include_bytes!("fixtures/headset-v3-stock-1398.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-game-chat-1398.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3,
            include_bytes!("fixtures/headset-v3-stock-1401.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-game-chat-1401.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3ProXbox,
            include_bytes!("fixtures/headset-v3-stock-2638.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-game-chat-2638.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3Xbox,
            include_bytes!("fixtures/headset-v3-stock-2641.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-game-chat-2641.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3ProPlayStation,
            include_bytes!("fixtures/headset-v3-stock-4124.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-game-chat-4124.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BlackSharkV3PlayStation,
            include_bytes!("fixtures/headset-v3-stock-4126.synapse4").as_slice(),
            include_bytes!("fixtures/headset-v3-game-chat-4126.synapse4").as_slice(),
        ),
    ] {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let expected = Synapse4File::from_bytes(expected)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        assert_eq!(before.model, model);
        assert_eq!(before.game_chat_balance, Some(10));
        let mut edited = before.clone();
        edited.game_chat_balance = Some(7);
        assert_eq!(
            &edited,
            expected
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        let edit = |updated| WorkspaceEdit::EditSavedHeadsetAudio {
            profile,
            device,
            expected: before.clone(),
            edited: updated,
        };
        let mut invalid = edited.clone();
        invalid.game_chat_balance = Some(21);
        assert!(workspace.edit(edit(invalid)).is_err());
        let mut invalid = edited.clone();
        invalid.game_chat_balance = None;
        assert!(workspace.edit(edit(invalid)).is_err());
        workspace.edit(edit(edited.clone())).unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
        assert!(reopened.profiles[0].devices.is_empty());
    }
}

#[test]
fn newly_mapped_kraken_profiles_admit_the_measured_playback_and_microphone_controls() {
    for (model, stock, _) in KRAKEN_REFERENCE {
        let bundle = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let profile = bundle.profile.imported_headsets.values().next().unwrap();
        assert_eq!(profile.model, model);
        assert!(profile.playback_equalizer.is_some());
        assert!(profile.playback_enhancements.is_some());
        assert!(profile.microphone.is_some());
        assert!(profile.microphone_equalizer.is_some());
        assert!(profile.game_chat_balance.is_none());
    }
}

#[test]
fn barracuda_profiles_admit_measured_saved_playback_and_microphone_eq() {
    for (model, stock, _) in BARRACUDA_REFERENCE {
        let bundle = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let profile = bundle.profile.imported_headsets.values().next().unwrap();
        assert_eq!(profile.model, model);
        assert!(profile.playback_equalizer.is_some());
        assert!(profile.playback_enhancements.is_some());
        assert!(profile.microphone.is_some());
        assert!(profile.microphone_equalizer.is_some());
        assert!(profile.game_chat_balance.is_none());
    }
}

#[test]
fn barracuda_v2_models_match_original_default_banks_and_six_db_ranges() {
    for (model, stock, measured) in [
        (
            SavedHeadsetModel::BarracudaV2X,
            include_bytes!("fixtures/headset-stock-1459.synapse4").as_slice(),
            include_bytes!("fixtures/headset-editor-sequence-1459.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::BarracudaV2Pro,
            include_bytes!("fixtures/headset-stock-1427.synapse4").as_slice(),
            include_bytes!("fixtures/headset-editor-sequence-1427.synapse4").as_slice(),
        ),
    ] {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let measured = Synapse4File::from_bytes(measured)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        let mut edited = before.clone();
        assert_eq!(edited.model, model);
        assert_eq!(
            edited.playback_enhancements.is_some(),
            model == SavedHeadsetModel::BarracudaV2Pro
        );
        assert_eq!(
            edited.microphone.is_some(),
            model == SavedHeadsetModel::BarracudaV2Pro
        );
        assert!(edited.microphone_equalizer.is_none());
        let eq = edited.playback_equalizer.as_mut().unwrap();
        assert_eq!(eq.selected_preset().unwrap().label(), "Default");
        if model == SavedHeadsetModel::BarracudaV2Pro {
            assert_eq!(
                eq.standard
                    .presets
                    .iter()
                    .find(|preset| preset.name == "game")
                    .unwrap()
                    .default_db,
                [-3, -2, 1, 1, 1, 2, 2, 3, 3, 3]
            );
        }
        assert!(eq.esports.is_none());
        assert!(!eq.select_preset(model, "custom"));
        assert!(!eq.select_mode(model, SavedHeadsetEqMode::Esports));
        assert!(eq.select_preset(model, "movie"));
        let movie = eq.selected_preset().unwrap().default_db;
        let mut gains = movie;
        gains[0] = 6;
        gains[9] = -6;
        assert!(eq.set_current_gains(model, gains));
        assert!(!eq.set_current_gains(model, [7; 10]));
        assert!(eq.restore_selected_defaults(model));
        assert_eq!(eq.selected_preset().unwrap().current_db, movie);
        assert!(eq.set_current_gains(model, [0; 10]));
        assert!(eq.select_preset(model, "default"));
        assert!(eq.set_current_gains(model, CHANGED));
        assert_eq!(
            &edited,
            measured
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                profile,
                device,
                expected: before,
                edited: edited.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
    }
}

#[test]
fn barracuda_v2_pro_microphone_controls_match_its_visible_reference_options() {
    use razinux_core::workspace::SavedMicrophoneControl::{
        NoiseReduction, Sensitivity, Sidetone, VoiceClarity, VolumeNormalisation,
    };
    let model = SavedHeadsetModel::BarracudaV2Pro;
    let stock = Synapse4File::from_bytes(include_bytes!("fixtures/headset-stock-1427.synapse4"))
        .unwrap()
        .draft_headset_profile(0)
        .unwrap();
    let measured =
        Synapse4File::from_bytes(include_bytes!("fixtures/headset-microphone-1427.synapse4"))
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
    let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
    let before = before.clone();
    let mut edited = before.clone();
    let settings = edited.microphone.as_mut().unwrap();
    assert_eq!(
        razinux_core::workspace::SavedMicrophoneControl::choices(model),
        &[Sidetone, VolumeNormalisation, VoiceClarity, Sensitivity]
    );
    for (control, level) in [
        (VolumeNormalisation, 66),
        (VoiceClarity, 100),
        (Sensitivity, 5),
    ] {
        settings.set_enabled(model, control, true);
        assert!(settings.set_level(model, control, level));
        assert!(!settings.set_level(model, control, control.range(model).max + 1));
    }
    settings.set_enabled(model, Sidetone, true);
    assert!(settings.set_level(model, Sidetone, 15));
    assert!(!settings.set_level(model, Sidetone, 16));
    assert!(settings.set_level(model, Sidetone, 0));
    settings.set_enabled(model, Sidetone, true);
    assert!(settings.set_level(model, Sidetone, 9));
    assert!(settings.setting(Sensitivity).unwrap().enabled);
    settings.set_enabled(model, NoiseReduction, true);
    assert!(!settings.set_level(model, NoiseReduction, 80));
    assert_eq!(
        &edited,
        measured
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap()
            .1
    );
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(stock, ImportConflict::Reject)
        .unwrap();
    let edit = |updated| WorkspaceEdit::EditSavedHeadsetAudio {
        profile,
        device,
        expected: before.clone(),
        edited: updated,
    };
    let mut invalid = edited.clone();
    invalid
        .microphone
        .as_mut()
        .unwrap()
        .noise_reduction
        .as_mut()
        .unwrap()
        .level = 80;
    assert!(workspace.edit(edit(invalid)).is_err());
    workspace.edit(edit(edited.clone())).unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
}

#[test]
fn barracuda_legacy_saved_microphone_volume_and_sidetone_match_original_storage() {
    use razinux_core::workspace::SavedMicrophoneControl::{self, NoiseReduction, Sidetone, Volume};
    let outputs = [
        include_bytes!("fixtures/headset-microphone-1337.synapse4").as_slice(),
        include_bytes!("fixtures/headset-microphone-1339.synapse4").as_slice(),
        include_bytes!("fixtures/headset-microphone-1411.synapse4").as_slice(),
        include_bytes!("fixtures/headset-microphone-1412.synapse4").as_slice(),
    ];
    for ((model, stock, _), output) in BARRACUDA_REFERENCE.into_iter().zip(outputs) {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let measured = Synapse4File::from_bytes(output)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        let mut edited = before.clone();
        let settings = edited.microphone.as_mut().unwrap();
        assert_eq!(
            SavedMicrophoneControl::choices(model),
            &[Volume, Sidetone, NoiseReduction]
        );
        assert!(settings.setting(Volume).unwrap().enabled);
        settings.set_enabled(model, Volume, false);
        assert!(!settings.control_editable(Sidetone));
        settings.set_enabled(model, Sidetone, true);
        assert!(!settings.setting(Sidetone).unwrap().enabled);
        assert!(!settings.set_level(model, Sidetone, 25));
        settings.set_enabled(model, Volume, true);
        assert!(settings.set_level(model, Volume, 75));
        assert!(!settings.set_level(model, Volume, 101));
        assert!(settings.control_editable(Sidetone));
        settings.set_enabled(model, Sidetone, true);
        assert!(settings.set_level(model, Sidetone, 100));
        assert!(settings.set_level(model, Sidetone, 0));
        settings.set_enabled(model, Sidetone, true);
        assert!(settings.set_level(model, Sidetone, 25));
        assert_eq!(
            settings.setting(NoiseReduction),
            before.microphone.as_ref().unwrap().setting(NoiseReduction)
        );
        assert_eq!(
            &edited,
            measured
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                profile,
                device,
                expected: before,
                edited: edited.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
    }
}

#[test]
fn barracuda_saved_ambient_noise_reduction_keeps_both_reference_aliases() {
    use razinux_core::workspace::SavedMicrophoneControl::NoiseReduction;
    let outputs = [
        include_bytes!("fixtures/headset-ambient-1337.synapse4").as_slice(),
        include_bytes!("fixtures/headset-ambient-1339.synapse4").as_slice(),
        include_bytes!("fixtures/headset-ambient-1411.synapse4").as_slice(),
        include_bytes!("fixtures/headset-ambient-1412.synapse4").as_slice(),
    ];
    for ((model, stock, _), output) in BARRACUDA_REFERENCE.into_iter().zip(outputs) {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let measured = Synapse4File::from_bytes(output)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        let mut edited = before.clone();
        let settings = edited.microphone.as_mut().unwrap();
        let fallback = settings.legacy_noise_reduction;
        assert!(fallback.is_some());
        if model.microphone_noise_reduction_has_discrete_levels() {
            assert_eq!(NoiseReduction.range(model).step, 50);
        }
        assert!(!settings.setting(NoiseReduction).unwrap().enabled);
        assert!(!settings.set_level(model, NoiseReduction, 50));
        assert_eq!(
            settings.noise_reduction,
            before.microphone.as_ref().unwrap().noise_reduction
        );
        settings.set_enabled(model, NoiseReduction, true);
        let level = if model.microphone_noise_reduction_has_discrete_levels() {
            100
        } else {
            66
        };
        assert!(settings.set_level(model, NoiseReduction, level));
        if model.microphone_noise_reduction_has_discrete_levels() {
            assert!(!settings.set_level(model, NoiseReduction, 66));
        }
        settings.set_enabled(model, NoiseReduction, false);
        settings.set_enabled(model, NoiseReduction, true);
        assert_eq!(settings.legacy_noise_reduction, fallback);
        assert_eq!(
            &edited,
            measured
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        let mut invalid = edited.clone();
        invalid.microphone.as_mut().unwrap().legacy_noise_reduction = None;
        assert!(
            workspace
                .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                    profile,
                    device,
                    expected: before.clone(),
                    edited: invalid
                })
                .is_err()
        );
        workspace
            .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                profile,
                device,
                expected: before,
                edited: edited.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
    }
}

#[test]
fn barracuda_v2_pro_saved_spatial_audio_matches_original_writer() {
    let stock = Synapse4File::from_bytes(include_bytes!("fixtures/headset-stock-1427.synapse4"))
        .unwrap()
        .draft_headset_profile(0)
        .unwrap();
    let measured =
        Synapse4File::from_bytes(include_bytes!("fixtures/headset-spatial-1427.synapse4"))
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
    let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
    let before = before.clone();
    assert_eq!(before.spatial_audio, Some(false));
    assert!(before.game_chat_balance.is_none());
    let mut edited = before.clone();
    edited.spatial_audio = Some(true);
    assert_eq!(
        &edited,
        measured
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap()
            .1
    );
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(stock, ImportConflict::Reject)
        .unwrap();
    let edit = |updated| WorkspaceEdit::EditSavedHeadsetAudio {
        profile,
        device,
        expected: before.clone(),
        edited: updated,
    };
    let mut invalid = edited.clone();
    invalid.spatial_audio = None;
    assert!(workspace.edit(edit(invalid)).is_err());
    workspace.edit(edit(edited.clone())).unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
}

#[test]
fn barracuda_pro_saved_spatial_audio_matches_legacy_storage() {
    for (stock, measured, initial) in [
        (
            include_bytes!("fixtures/headset-stock-1337.synapse4").as_slice(),
            include_bytes!("fixtures/headset-spatial-1337.synapse4").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/headset-stock-1411.synapse4").as_slice(),
            include_bytes!("fixtures/headset-spatial-1411.synapse4").as_slice(),
            true,
        ),
    ] {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let measured = Synapse4File::from_bytes(measured)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        assert_eq!(before.spatial_audio, Some(initial));
        let mut edited = before.clone();
        edited.spatial_audio = Some(!initial);
        assert_eq!(
            &edited,
            measured
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                profile,
                device,
                expected: before.clone(),
                edited: edited.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
    }
}

#[test]
fn barracuda24_saved_spatial_audio_retains_imported_mode() {
    use razinux_core::workspace::SavedSpatialAudioMode;
    for (stock, automatic, manual) in [
        (
            include_bytes!("fixtures/headset-stock-1339.synapse4").as_slice(),
            include_bytes!("fixtures/headset-spatial-1339.synapse4").as_slice(),
            include_bytes!("fixtures/headset-spatial-manual-1339.synapse4").as_slice(),
        ),
        (
            include_bytes!("fixtures/headset-stock-1412.synapse4").as_slice(),
            include_bytes!("fixtures/headset-spatial-1412.synapse4").as_slice(),
            include_bytes!("fixtures/headset-spatial-manual-1412.synapse4").as_slice(),
        ),
    ] {
        let decode = |bytes| {
            Synapse4File::from_bytes(bytes)
                .unwrap()
                .draft_headset_profile(0)
                .unwrap()
        };
        let stock = decode(stock);
        let automatic = decode(automatic);
        let manual = decode(manual);
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let before = before.clone();
        assert_eq!(before.spatial_audio, Some(true));
        assert_eq!(before.spatial_audio_mode, Some(SavedSpatialAudioMode::Auto));
        let mut edited = before.clone();
        edited.spatial_audio = Some(false);
        assert_eq!(
            &edited,
            automatic
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1
        );
        let mut expected_manual = edited.clone();
        expected_manual.spatial_audio_mode = Some(SavedSpatialAudioMode::Manual);
        assert_eq!(
            &expected_manual,
            manual
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap()
                .1
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        let edit = |updated| WorkspaceEdit::EditSavedHeadsetAudio {
            profile,
            device,
            expected: before.clone(),
            edited: updated,
        };
        assert!(workspace.edit(edit(expected_manual.clone())).is_err());
        workspace.edit(edit(edited.clone())).unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
        let (&device, _) = manual.profile.imported_headsets.first_key_value().unwrap();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(manual, ImportConflict::Reject)
            .unwrap();
        let mut enabled = expected_manual.clone();
        enabled.spatial_audio = Some(true);
        workspace
            .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                profile,
                device,
                expected: expected_manual,
                edited: enabled.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], enabled);
    }
}

#[test]
fn barracuda_x_chroma_saved_microphone_matches_original_profile_writer() {
    use razinux_core::workspace::SavedMicrophoneControl::{self, NoiseReduction, Sidetone, Volume};
    let stock = Synapse4File::from_bytes(include_bytes!("fixtures/headset-stock-1396.synapse4"))
        .unwrap()
        .draft_headset_profile(0)
        .unwrap();
    let measured =
        Synapse4File::from_bytes(include_bytes!("fixtures/headset-microphone-1396.synapse4"))
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
    let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
    let before = before.clone();
    let model = SavedHeadsetModel::BarracudaXChroma;
    assert_eq!(before.model, model);
    assert!(before.playback_equalizer.is_none());
    assert!(before.playback_enhancements.is_none());
    assert!(before.microphone_equalizer.is_none());
    assert_eq!(SavedMicrophoneControl::choices(model), &[Volume, Sidetone]);
    let mut edited = before.clone();
    let settings = edited.microphone.as_mut().unwrap();
    settings.set_enabled(model, Volume, false);
    assert!(!settings.control_editable(Sidetone));
    settings.set_enabled(model, Sidetone, true);
    assert!(!settings.setting(Sidetone).unwrap().enabled);
    settings.set_enabled(model, Volume, true);
    assert!(settings.set_level(model, Volume, 0));
    assert!(settings.set_level(model, Volume, 75));
    settings.set_enabled(model, Sidetone, true);
    assert!(settings.set_level(model, Sidetone, 100));
    assert!(settings.set_level(model, Sidetone, 0));
    settings.set_enabled(model, Sidetone, true);
    assert!(settings.set_level(model, Sidetone, 25));
    assert!(!settings.set_level(model, Sidetone, 101));
    assert!(!settings.set_level(model, NoiseReduction, 50));
    assert_eq!(
        &edited,
        measured
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap()
            .1
    );
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(stock, ImportConflict::Reject)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditSavedHeadsetAudio {
            profile,
            device,
            expected: before,
            edited: edited.clone(),
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
}

#[test]
fn nommo_saved_equalizer_edits_switch_to_custom_and_preserve_hidden_banks() {
    for (model, stock, expected) in [
        (
            SavedHeadsetModel::NommoV2Pro,
            include_bytes!("fixtures/headset-stock-1370.synapse4").as_slice(),
            include_bytes!("fixtures/headset-editor-sequence-1370.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::NommoV2,
            include_bytes!("fixtures/headset-stock-1372.synapse4").as_slice(),
            include_bytes!("fixtures/headset-editor-sequence-1372.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::NommoV2X,
            include_bytes!("fixtures/headset-stock-1374.synapse4").as_slice(),
            include_bytes!("fixtures/headset-editor-sequence-1374.synapse4").as_slice(),
        ),
    ] {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let expected = Synapse4File::from_bytes(expected)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, headset) = stock.profile.imported_headsets.first_key_value().unwrap();
        let (_, expected) = expected
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap();
        assert_eq!(headset.model, model);
        assert!(headset.microphone.is_none());
        assert!(headset.microphone_equalizer.is_none());
        assert!(headset.playback_enhancements.is_none());
        assert_eq!(headset.spatial_audio, Some(false));
        let original = headset.clone();
        let base = headset.playback_equalizer.as_ref().unwrap();
        let mut edited = base.clone();
        assert_eq!(edited.standard.presets.len(), 5);
        assert!(!edited.select_mode(model, SavedHeadsetEqMode::Esports));
        assert!(edited.select_preset(model, "movie"));
        let movie = edited.selected_preset().unwrap().current_db;
        let mut changes = movie;
        changes[0] = 12;
        changes[9] = -12;
        assert!(edited.set_current_gains(model, changes));
        assert_eq!(edited.standard.selected, "custom");
        assert_eq!(edited.selected_preset().unwrap().current_db, changes);
        assert!(edited.select_preset(model, "movie"));
        assert_eq!(edited.selected_preset().unwrap().current_db, movie);
        assert!(edited.set_current_gains(model, [0; 10]));
        assert_eq!(edited.standard.selected, "custom");
        assert!(edited.select_preset(model, "game"));
        let mut game = edited.selected_preset().unwrap().current_db;
        game[4] = 12;
        assert!(edited.set_current_gains(model, game));
        assert_eq!(Some(edited.clone()), expected.playback_equalizer);
        assert_eq!(edited.esports, base.esports);
        assert!(!edited.set_current_gains(model, [13; 10]));
        assert_eq!(
            edited.can_restore_selected_defaults(model),
            model == SavedHeadsetModel::NommoV2
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        let edit = |change| {
            let mut changed = original.clone();
            changed.playback_equalizer = Some(change);
            WorkspaceEdit::EditSavedHeadsetAudio {
                profile,
                device,
                expected: original.clone(),
                edited: changed,
            }
        };
        let mut tampered = edited.clone();
        tampered.standard.presets[0].current_db[0] = 12;
        assert!(workspace.edit(edit(tampered)).is_err());
        let mut tampered = edited.clone();
        if let Some(esports) = &mut tampered.esports {
            esports.presets[0].current_db[0] = 12;
            assert!(workspace.edit(edit(tampered)).is_err());
        }
        workspace.edit(edit(edited.clone())).unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(
            reopened.profile.imported_headsets[&device].playback_equalizer,
            Some(edited)
        );
        assert!(reopened.profile.devices.is_empty());
    }
}

#[test]
fn nommo_spatial_audio_matches_original_writer_and_preserves_saved_equalizer() {
    for (model, original, changed) in [
        (
            SavedHeadsetModel::NommoV2Pro,
            include_bytes!("fixtures/headset-editor-sequence-1370.synapse4").as_slice(),
            include_bytes!("fixtures/headset-spatial-1370.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::NommoV2,
            include_bytes!("fixtures/headset-editor-sequence-1372.synapse4").as_slice(),
            include_bytes!("fixtures/headset-spatial-1372.synapse4").as_slice(),
        ),
    ] {
        let original = Synapse4File::from_bytes(original)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let expected = Synapse4File::from_bytes(changed)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = original
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap();
        let (_, expected) = expected
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap();
        assert_eq!(before.model, model);
        assert_eq!(before.spatial_audio, Some(false));
        let old = before.clone();
        let mut edited = old.clone();
        edited.spatial_audio = Some(true);
        assert_eq!(&edited, expected);
        assert_eq!(edited.playback_equalizer, old.playback_equalizer);
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(original, ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                profile,
                device,
                expected: old,
                edited: edited.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(reopened.profile.imported_headsets[&device], edited);
        assert!(reopened.profile.devices.is_empty());
    }
}

#[test]
fn nommo_v2_x_spatial_enable_reapplies_the_standard_equalizer() {
    for (before_file, after_file) in [
        (
            include_bytes!("fixtures/headset-spatial-standard-before-1374.synapse4").as_slice(),
            include_bytes!("fixtures/headset-spatial-standard-after-1374.synapse4").as_slice(),
        ),
        (
            include_bytes!("fixtures/headset-spatial-esports-before-1374.synapse4").as_slice(),
            include_bytes!("fixtures/headset-spatial-esports-after-1374.synapse4").as_slice(),
        ),
    ] {
        let before = Synapse4File::from_bytes(before_file)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let after = Synapse4File::from_bytes(after_file)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, original) = before.profile.imported_headsets.first_key_value().unwrap();
        let (_, expected) = after.profile.imported_headsets.first_key_value().unwrap();
        let original = original.clone();
        let mut edited = original.clone();
        assert_eq!(original.spatial_audio, Some(false));
        assert!(edited.set_spatial_audio(true));
        assert_eq!(&edited, expected);
        assert!(edited.set_spatial_audio(false));
        assert_eq!(edited.playback_equalizer, expected.playback_equalizer);
        let cycled = edited.clone();
        assert!(edited.set_spatial_audio(true));
        assert_eq!(&edited, expected);
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(before, ImportConflict::Reject)
            .unwrap();
        let apply = |expected, edited| WorkspaceEdit::EditSavedHeadsetAudio {
            profile,
            device,
            expected,
            edited,
        };
        let mut invalid = original.clone();
        invalid.spatial_audio = Some(true);
        assert!(workspace.edit(apply(original.clone(), invalid)).is_err());
        let mut invalid = edited.clone();
        invalid
            .playback_equalizer
            .as_mut()
            .unwrap()
            .esports
            .as_mut()
            .unwrap()
            .presets[0]
            .current_db[0] = 12;
        assert!(workspace.edit(apply(original.clone(), invalid)).is_err());
        workspace.edit(apply(original, cycled.clone())).unwrap();
        workspace.edit(apply(cycled, edited.clone())).unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(reopened.profile.imported_headsets[&device], edited);
    }
}

#[test]
fn nommo_saved_subwoofer_levels_match_reference_exports_and_validate_edits() {
    for (model, original, changed) in [
        (
            SavedHeadsetModel::NommoV2Pro,
            include_bytes!("fixtures/headset-spatial-1370.synapse4").as_slice(),
            include_bytes!("fixtures/headset-subwoofer-1370.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::NommoV2,
            include_bytes!("fixtures/headset-spatial-1372.synapse4").as_slice(),
            include_bytes!("fixtures/headset-subwoofer-1372.synapse4").as_slice(),
        ),
    ] {
        let original = Synapse4File::from_bytes(original)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let expected = Synapse4File::from_bytes(changed)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = original
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap();
        let (_, expected) = expected
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap();
        assert_eq!(before.model, model);
        assert_eq!(before.subwoofer.unwrap().level, 4);
        let before = before.clone();
        let mut edited = before.clone();
        for level in [1, 7, 2, 6, 3, 5, 4, 7] {
            assert!(edited.set_subwoofer_level(level));
            assert_eq!(edited.subwoofer.unwrap().level, level);
        }
        assert!(!edited.set_subwoofer_level(0));
        assert!(!edited.set_subwoofer_level(8));
        assert_eq!(&edited, expected);
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(original, ImportConflict::Reject)
            .unwrap();
        let edit = |change| WorkspaceEdit::EditSavedHeadsetAudio {
            profile,
            device,
            expected: before.clone(),
            edited: change,
        };
        let mut invalid = edited.clone();
        invalid.subwoofer.as_mut().unwrap().enabled = false;
        assert!(workspace.edit(edit(invalid)).is_err());
        let mut invalid = edited.clone();
        invalid.subwoofer.as_mut().unwrap().level = 8;
        assert!(workspace.edit(edit(invalid)).is_err());
        workspace.edit(edit(edited.clone())).unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(reopened.profile.imported_headsets[&device], edited);
    }
}

#[test]
fn leviathan_saved_equalizer_matches_speaker_renderer_and_export() {
    for (model, stock, expected) in [
        (
            SavedHeadsetModel::LeviathanV2,
            include_bytes!("fixtures/headset-stock-1330.synapse4").as_slice(),
            include_bytes!("fixtures/headset-editor-sequence-1330.synapse4").as_slice(),
        ),
        (
            SavedHeadsetModel::LeviathanV2Variant1443,
            include_bytes!("fixtures/headset-stock-1443.synapse4").as_slice(),
            include_bytes!("fixtures/headset-editor-sequence-1443.synapse4").as_slice(),
        ),
    ] {
        let stock = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let expected = Synapse4File::from_bytes(expected)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let (&device, before) = stock.profile.imported_headsets.first_key_value().unwrap();
        let (_, expected) = expected
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap();
        assert_eq!(before.model, model);
        assert!(model.is_speaker());
        assert!(before.microphone.is_none());
        assert!(before.playback_enhancements.is_none());
        let before = before.clone();
        let mut edited = before.clone();
        let equalizer = edited.playback_equalizer.as_mut().unwrap();
        assert_eq!(equalizer.standard.presets.len(), 5);
        assert!(equalizer.esports.is_none());
        assert!(!equalizer.select_mode(model, SavedHeadsetEqMode::Esports));
        assert!(equalizer.select_preset(model, "movie"));
        let mut movie = equalizer.selected_preset().unwrap().current_db;
        movie[0] = 12;
        movie[9] = -12;
        assert!(equalizer.set_current_gains(model, movie));
        assert!(equalizer.select_preset(model, "movie"));
        assert!(equalizer.set_current_gains(model, [0; 10]));
        assert!(equalizer.select_preset(model, "game"));
        let mut game = equalizer.selected_preset().unwrap().current_db;
        game[4] = 12;
        assert!(equalizer.set_current_gains(model, game));
        assert_eq!(edited, *expected);
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                profile,
                device,
                expected: before.clone(),
                edited: edited.clone(),
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
        let mut seeded = before.playback_equalizer.unwrap();
        let movie = seeded
            .standard
            .presets
            .iter_mut()
            .find(|preset| preset.name == "movie")
            .unwrap();
        movie.current_db[0] = 9;
        assert!(seeded.select_preset(model, "movie"));
        assert_eq!(seeded.selected_preset().unwrap().current_db[0], 3);
    }
}

#[test]
fn leviathan_spatial_enable_reapplies_the_reference_standard_preset() {
    for (stock, custom, named, stock_after, custom_after, named_after) in [
        (
            include_bytes!("fixtures/headset-stock-1330.synapse4").as_slice(),
            include_bytes!("fixtures/headset-editor-sequence-1330.synapse4").as_slice(),
            include_bytes!("fixtures/headset-coupled-named-before-1330.synapse4").as_slice(),
            include_bytes!("fixtures/headset-coupled-stock-after-1330.synapse4").as_slice(),
            include_bytes!("fixtures/headset-coupled-custom-after-1330.synapse4").as_slice(),
            include_bytes!("fixtures/headset-coupled-named-after-1330.synapse4").as_slice(),
        ),
        (
            include_bytes!("fixtures/headset-stock-1443.synapse4").as_slice(),
            include_bytes!("fixtures/headset-editor-sequence-1443.synapse4").as_slice(),
            include_bytes!("fixtures/headset-coupled-named-before-1443.synapse4").as_slice(),
            include_bytes!("fixtures/headset-coupled-stock-after-1443.synapse4").as_slice(),
            include_bytes!("fixtures/headset-coupled-custom-after-1443.synapse4").as_slice(),
            include_bytes!("fixtures/headset-coupled-named-after-1443.synapse4").as_slice(),
        ),
    ] {
        for (original, changed) in [
            (stock, stock_after),
            (custom, custom_after),
            (named, named_after),
        ] {
            let original = Synapse4File::from_bytes(original)
                .unwrap()
                .draft_headset_profile(0)
                .unwrap();
            let changed = Synapse4File::from_bytes(changed)
                .unwrap()
                .draft_headset_profile(0)
                .unwrap();
            let (&device, before) = original
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap();
            let (_, after) = changed.profile.imported_headsets.first_key_value().unwrap();
            let before = before.clone();
            let mut edited = before.clone();
            assert_eq!(edited.spatial_audio, Some(false));
            assert!(edited.set_spatial_audio(true));
            assert_eq!(edited, *after);
            let mut workspace = Workspace::default();
            let profile = workspace
                .import_profile(original, ImportConflict::Reject)
                .unwrap();
            let mut incomplete = before.clone();
            incomplete.spatial_audio = Some(true);
            if incomplete != edited {
                assert!(
                    workspace
                        .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                            profile,
                            device,
                            expected: before.clone(),
                            edited: incomplete
                        })
                        .is_err()
                );
            }
            workspace
                .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                    profile,
                    device,
                    expected: before,
                    edited: edited.clone(),
                })
                .unwrap();
            let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
            assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
            let equalizer = edited.playback_equalizer.clone();
            assert!(edited.set_spatial_audio(false));
            assert_eq!(edited.playback_equalizer, equalizer);
            assert!(edited.set_spatial_audio(true));
            assert_eq!(edited, *after);
        }
    }
}

#[test]
fn leviathan_center_focus_preserves_imported_level_until_toggled() {
    for (absent, enabled, disabled, seeded) in [
        (
            include_bytes!("fixtures/headset-coupled-custom-after-1330.synapse4").as_slice(),
            include_bytes!("fixtures/headset-center-focus-absent-0-1330.synapse4").as_slice(),
            include_bytes!("fixtures/headset-center-focus-absent-1-1330.synapse4").as_slice(),
            include_bytes!("fixtures/headset-center-focus-enabled-before-1330.synapse4").as_slice(),
        ),
        (
            include_bytes!("fixtures/headset-coupled-custom-after-1443.synapse4").as_slice(),
            include_bytes!("fixtures/headset-center-focus-absent-0-1443.synapse4").as_slice(),
            include_bytes!("fixtures/headset-center-focus-absent-1-1443.synapse4").as_slice(),
            include_bytes!("fixtures/headset-center-focus-enabled-before-1443.synapse4").as_slice(),
        ),
    ] {
        let parse = |bytes: &[u8]| {
            Synapse4File::from_bytes(bytes)
                .unwrap()
                .draft_headset_profile(0)
                .unwrap()
        };
        let enabled = parse(enabled);
        let disabled = parse(disabled);
        let (_, expected_enabled) = enabled.profile.imported_headsets.first_key_value().unwrap();
        let (_, expected_disabled) = disabled
            .profile
            .imported_headsets
            .first_key_value()
            .unwrap();
        for (original, initial) in [
            (absent, None),
            (
                seeded,
                Some(SavedAudioLevel {
                    enabled: true,
                    level: 30,
                }),
            ),
        ] {
            let original = parse(original);
            let (&device, before) = original
                .profile
                .imported_headsets
                .first_key_value()
                .unwrap();
            assert_eq!(before.center_focus, initial);
            assert_eq!(before.center_focus_enabled(), initial.is_some());
            let before = before.clone();
            let mut edited = before.clone();
            assert!(edited.set_center_focus(!before.center_focus_enabled()));
            assert_eq!(
                &edited,
                if initial.is_none() {
                    expected_enabled
                } else {
                    expected_disabled
                }
            );
            let mut workspace = Workspace::default();
            let profile = workspace
                .import_profile(original, ImportConflict::Reject)
                .unwrap();
            let mut invalid = edited.clone();
            invalid.center_focus.as_mut().unwrap().level = 70;
            assert!(
                workspace
                    .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                        profile,
                        device,
                        expected: before.clone(),
                        edited: invalid
                    })
                    .is_err()
            );
            workspace
                .edit(WorkspaceEdit::EditSavedHeadsetAudio {
                    profile,
                    device,
                    expected: before,
                    edited: edited.clone(),
                })
                .unwrap();
            let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
            assert_eq!(reopened.profiles[0].imported_headsets[&device], edited);
            assert!(edited.set_center_focus(!edited.center_focus_enabled()));
            assert_eq!(
                &edited,
                if initial.is_none() {
                    expected_disabled
                } else {
                    expected_enabled
                }
            );
        }
    }
}

#[test]
fn leviathan_saved_stereo_intent_matches_native_ten_band_and_focus_mapping() {
    use razinux_core::ipc::EQUALIZER_BANDS;
    for (stock, product) in [
        (
            include_bytes!("fixtures/headset-stock-1330.synapse4").as_slice(),
            0x0532,
        ),
        (
            include_bytes!("fixtures/headset-stock-1443.synapse4").as_slice(),
            0x05a3,
        ),
    ] {
        let imported = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let mut profile = imported
            .profile
            .imported_headsets
            .into_values()
            .next()
            .unwrap();
        let intent = profile.leviathan_stereo_intent().unwrap();
        assert_eq!(intent.product_id, product);
        assert_eq!(intent.dialogue_level, None);
        assert_eq!(
            <[f32; EQUALIZER_BANDS]>::from(intent.gains),
            [0.0; EQUALIZER_BANDS]
        );
        assert!(
            profile
                .playback_equalizer
                .as_mut()
                .unwrap()
                .select_preset(profile.model, "movie")
        );
        let intent = profile.leviathan_stereo_intent().unwrap();
        assert_eq!(
            <[f32; EQUALIZER_BANDS]>::from(intent.gains),
            [
                0., 3., 3., 3., 4., 4., 4., 3., 3., 3., -2., -2., -2., -3., -3., -3., -2., -2.,
                -2., -3., -3., -3., 2., 2., 2., 3., 3., 3., 1., 1., 1.
            ]
        );
        assert!(
            profile
                .playback_equalizer
                .as_mut()
                .unwrap()
                .select_preset(profile.model, "game")
        );
        let intent = profile.leviathan_stereo_intent().unwrap();
        assert_eq!(
            <[f32; EQUALIZER_BANDS]>::from(intent.gains),
            [
                0., -4., -4., -4., -4., -4., -4., -3., -3., -3., -2., -2., -2., 0., 0., 0., 1., 1.,
                1., 1., 1., 1., 0., 0., 0., 1., 1., 1., -3., -3., -3.
            ]
        );
        assert!(
            profile
                .playback_equalizer
                .as_mut()
                .unwrap()
                .set_current_gains(profile.model, [-12, -9, -6, -3, 0, 2, 4, 6, 9, 12])
        );
        profile.center_focus = Some(SavedAudioLevel {
            enabled: true,
            level: 25,
        });
        let intent = profile.leviathan_stereo_intent().unwrap();
        assert_eq!(
            <[f32; EQUALIZER_BANDS]>::from(intent.gains),
            [
                0., -12., -12., -12., -9., -9., -9., -6., -6., -6., -3., -3., -3., 0., 0., 0., 2.,
                2., 2., 4., 4., 4., 6., 6., 6., 9., 9., 9., 12., 12., 12.
            ]
        );
        assert_eq!(intent.dialogue_level, Some(25));
        assert!(profile.set_center_focus(true));
        assert_eq!(
            profile.leviathan_stereo_intent().unwrap().dialogue_level,
            Some(100)
        );
        assert!(profile.set_center_focus(false));
        assert_eq!(
            profile.leviathan_stereo_intent().unwrap().dialogue_level,
            None
        );
        assert!(profile.set_spatial_audio(true));
        assert!(profile.leviathan_stereo_intent().is_err());
        profile.spatial_audio = None;
        assert!(profile.leviathan_stereo_intent().is_err());
        profile.spatial_audio = Some(false);
        profile.center_focus = Some(SavedAudioLevel {
            enabled: true,
            level: 101,
        });
        assert!(profile.leviathan_stereo_intent().is_err());
    }
    let non_leviathan =
        Synapse4File::from_bytes(include_bytes!("fixtures/headset-stock-1370.synapse4"))
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
    assert!(
        non_leviathan
            .profile
            .imported_headsets
            .values()
            .next()
            .unwrap()
            .leviathan_stereo_intent()
            .is_err()
    );
}

#[test]
fn blackshark_saved_curves_match_the_measured_thx_v3_mapping() {
    use razinux_core::ipc::EQUALIZER_BANDS;
    for (stock, product, gains) in [
        (
            include_bytes!("fixtures/headset-stock-1320.synapse4").as_slice(),
            0x0528,
            [-12, -5, -3, 0, 2, 4, 7, 9, 10, 12],
        ),
        (
            include_bytes!("fixtures/headset-stock-1365.synapse4").as_slice(),
            0x0555,
            [-5, -4, -3, 0, 1, 2, 3, 4, 5, 0],
        ),
    ] {
        let bundle = Synapse4File::from_bytes(stock)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let mut profile = bundle
            .profile
            .imported_headsets
            .into_values()
            .next()
            .unwrap();
        assert_eq!(
            profile.blackshark_equalizer_intent().unwrap().product_id,
            product
        );
        assert!(
            profile
                .playback_equalizer
                .as_mut()
                .unwrap()
                .set_current_gains(profile.model, gains)
        );
        let native =
            <[f32; EQUALIZER_BANDS]>::from(profile.blackshark_equalizer_intent().unwrap().gains);
        assert_eq!(native[0], 0.0);
        for (bands, gain) in native[1..].chunks_exact(3).zip(gains) {
            assert_eq!(bands, [f32::from(gain); 3]);
        }
        assert!(profile.leviathan_stereo_intent().is_err());
    }
}

#[test]
fn measured_audio_defaults_match_every_original_stock_export() {
    use razinux_core::workspace::ProfileBundle;
    let fixtures: &[(u32, &[u8])] = &[
        (1320, include_bytes!("fixtures/headset-stock-1320.synapse4")),
        (1325, include_bytes!("fixtures/headset-stock-1325.synapse4")),
        (1330, include_bytes!("fixtures/headset-stock-1330.synapse4")),
        (1331, include_bytes!("fixtures/headset-stock-1331.synapse4")),
        (1337, include_bytes!("fixtures/headset-stock-1337.synapse4")),
        (1339, include_bytes!("fixtures/headset-stock-1339.synapse4")),
        (1353, include_bytes!("fixtures/headset-stock-1353.synapse4")),
        (1364, include_bytes!("fixtures/headset-stock-1364.synapse4")),
        (1365, include_bytes!("fixtures/headset-stock-1365.synapse4")),
        (1370, include_bytes!("fixtures/headset-stock-1370.synapse4")),
        (1372, include_bytes!("fixtures/headset-stock-1372.synapse4")),
        (1374, include_bytes!("fixtures/headset-stock-1374.synapse4")),
        (1387, include_bytes!("fixtures/headset-stock-1387.synapse4")),
        (1390, include_bytes!("fixtures/headset-stock-1390.synapse4")),
        (1396, include_bytes!("fixtures/headset-stock-1396.synapse4")),
        (1411, include_bytes!("fixtures/headset-stock-1411.synapse4")),
        (1412, include_bytes!("fixtures/headset-stock-1412.synapse4")),
        (1427, include_bytes!("fixtures/headset-stock-1427.synapse4")),
        (1443, include_bytes!("fixtures/headset-stock-1443.synapse4")),
        (1459, include_bytes!("fixtures/headset-stock-1459.synapse4")),
    ];
    let models: Vec<_> = SavedHeadsetModel::measured_stock_models().collect();
    assert_eq!(models.len(), fixtures.len());
    let mut workspace = Workspace::default();
    for (product, bytes) in fixtures {
        let model = SavedHeadsetModel::from_product(*product).unwrap();
        assert_eq!(
            models
                .iter()
                .filter(|candidate| **candidate == model)
                .count(),
            1
        );
        let original = Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_headset_profile(0)
            .unwrap();
        let created =
            ProfileBundle::headset_default_profile(format!("Preset {product}"), model).unwrap();
        created.validate().unwrap();
        assert!(created.profile.devices.is_empty());
        let expected = original.profile.imported_headsets.values().next().unwrap();
        let (&entry, actual) = created.profile.imported_headsets.first_key_value().unwrap();
        assert_eq!(actual, expected, "product {product}");
        assert_eq!(created.profile.imported_headsets.len(), 1);
        if model.leviathan_usb_product_id().is_some() {
            assert!(actual.leviathan_stereo_intent().is_ok());
        }
        let id = workspace
            .import_profile(created, ImportConflict::Reject)
            .unwrap();
        let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(
            restored
                .export_profile(id)
                .unwrap()
                .profile
                .imported_headsets[&entry],
            *expected
        );
    }
    assert!(
        ProfileBundle::headset_default_profile(
            "Unmeasured".into(),
            SavedHeadsetModel::BlackSharkV3
        )
        .is_none()
    );
}
