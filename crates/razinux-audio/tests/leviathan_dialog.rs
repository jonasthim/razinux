use razinux_audio::{DialogEnhanceError, LeviathanDialogEnhance};
use sha2::{Digest, Sha256};

// The two native driver versions produced identical output samples. The input
// arrays contain two channels over two successive 1024-frame blocks, with an
// impulse followed by a multitone stimulus. Only the stimulus is embedded.
const CAPTURES: [(u32, &[u8], [&str; 6]); 2] = [
    (
        44_100,
        include_bytes!("fixtures/leviathan-dialog-input-44100.f32le"),
        [
            "f6ec393a2248b15880242deb375060cc37fe2c7382d0dece4eff30cb6b7a900c",
            "fe26daa1750370e0a9523dbe253acd8eb28904640c76b536527660d0d34652e0",
            "e2894d12ccd314225f7196536258b37f174547bf6abdaddface5b2f624bf150e",
            "52cab3c422d80139aa085384bbd3979ce05e6a7fac2ff045f0a50ab803a8aa49",
            "0dad02615135436822d0ca37ad025575fa96842fce63c3e06f8afa1c68b7d0c8",
            "908e845aca3d9b8e3885bf596965692c588129eeb5ba3866b4989f008d530e6f",
        ],
    ),
    (
        48_000,
        include_bytes!("fixtures/leviathan-dialog-input-48000.f32le"),
        [
            "a71b5002851680a2022b9d947f34dd9c605c9f98ba9e667b5242c5308b6cf204",
            "9d9491924a500b3ef18dcd510fe3f350ee4fc34d61c953f19b3f301a97710592",
            "d36abfe80ff97b3bbd119d074751079b7f84b4e60e9750c5d58e551bb2c7dee3",
            "b9d92fb8a018263f5d10879eed368174216a6b1fff31a1df8bddd93fc2590e78",
            "e58c8869e8d1b027276a84b621360ce31650c2c3155bd9d2000f17786e4724f1",
            "80d1f1f6aaf9019ea6c09c851bc898a4bf80c149699d3525d25fb69aa22f361d",
        ],
    ),
];

#[test]
fn native_dialogue_component_matches_all_captures() {
    for (sample_rate, input, hashes) in CAPTURES {
        assert_eq!(input.len(), 16_384);
        for (level, expected) in [0, 50, 80, 81, 90, 100].into_iter().zip(hashes) {
            let mut channels = [
                LeviathanDialogEnhance::new(sample_rate, level).unwrap(),
                LeviathanDialogEnhance::new(sample_rate, level).unwrap(),
            ];
            let mut actual = Sha256::new();
            for (index, bytes) in input.as_chunks::<4096>().0.iter().enumerate() {
                for sample in bytes.as_chunks::<4>().0 {
                    let input = f32::from_le_bytes(*sample);
                    let output = channels[index % 2].sample(input);
                    actual.update(output.to_le_bytes());
                }
            }
            assert_eq!(
                format!("{:x}", actual.finalize()),
                expected,
                "{sample_rate} Hz level {level}"
            );
        }
    }
}

#[test]
fn rejects_unmeasured_formats_and_resets_history() {
    assert!(matches!(
        LeviathanDialogEnhance::new(96_000, 100),
        Err(DialogEnhanceError::UnsupportedSampleRate)
    ));
    assert!(matches!(
        LeviathanDialogEnhance::new(48_000, 101),
        Err(DialogEnhanceError::InvalidLevel)
    ));
    let mut processor = LeviathanDialogEnhance::new(48_000, 100).unwrap();
    let first = processor.sample(0.125);
    processor.sample(0.0);
    processor.reset();
    assert_eq!(processor.sample(f32::NAN), 0.0);
    assert_eq!(processor.sample(0.125), first);
}
