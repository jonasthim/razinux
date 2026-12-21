use razinux_audio::{
    DialogEnhanceError, LEVIATHAN_STEREO_LATENCY_FRAMES, LeviathanStereoProcessor,
};
use sha2::{Digest, Sha256};

// Probe-generated interleaved stereo frames: impulses, centred and opposite-phase
// tones, a left-only stimulus, asymmetric tones and two trailing silent blocks.
const INPUT: &[u8] = include_bytes!("fixtures/leviathan-stereo-input-48000.f32le");
const EXPECTED: [(Option<u8>, &str); 4] = [
    (
        None,
        "c091cdc215311655bfe608a965a78770d10179552144c23b3595f7b9ceba08f7",
    ),
    (
        Some(0),
        "bbc4edb7e4fc37e1e0282f131b9ea3aaa506f91f6ad6f7b0a693755c1ccee555",
    ),
    (
        Some(50),
        "ffbbac25626dba50848e82f7c751421912f9eff6a77f9c8ac8184bc71ca6ef63",
    ),
    (
        Some(100),
        "cafb41826d39ebe9648ac7441095793ee6a2369788b691eb29316cb485e272ba",
    ),
];

#[test]
fn stereo_path_matches_both_native_drivers() {
    assert_eq!(INPUT.len(), 24_576);
    for (level, expected) in EXPECTED {
        let mut processor = LeviathanStereoProcessor::new(level).unwrap();
        let mut actual = Sha256::new();
        for (frame_number, bytes) in INPUT.as_chunks::<8>().0.iter().enumerate() {
            let [left, right] = bytes.as_chunks::<4>().0 else {
                unreachable!()
            };
            let input = [f32::from_le_bytes(*left), f32::from_le_bytes(*right)];
            let output = processor.frame(input);
            if frame_number < LEVIATHAN_STEREO_LATENCY_FRAMES {
                assert_eq!(output, [0.0; 2]);
            }
            for sample in output {
                actual.update(sample.to_le_bytes());
            }
        }
        assert_eq!(
            format!("{:x}", actual.finalize()),
            expected,
            "native level {level:?}"
        );
    }
}

#[test]
fn stereo_reset_restores_delay_and_filter_history() {
    let mut processor = LeviathanStereoProcessor::new(Some(100)).unwrap();
    let mut original = Vec::new();
    for i in 0..LEVIATHAN_STEREO_LATENCY_FRAMES + 16 {
        let input = if i == 0 { [0.125, -0.0625] } else { [0.0; 2] };
        original.push(processor.frame(input));
    }
    processor.reset();
    for (i, expected) in original.into_iter().enumerate() {
        let input = if i == 0 { [0.125, -0.0625] } else { [0.0; 2] };
        assert_eq!(processor.frame(input), expected);
    }
    assert!(matches!(
        LeviathanStereoProcessor::new(Some(101)),
        Err(DialogEnhanceError::InvalidLevel)
    ));
}

#[test]
#[ignore = "requires the locally generated, pinned Leviathan speaker configurations and native captures"]
fn nonflat_stereo_path_matches_both_native_drivers() {
    use razinux_audio::{EqError, GAINS, LeviathanEqConfig};
    use std::{fs, path::PathBuf};

    let root = PathBuf::from(std::env::var_os("RAZINUX_LEVIATHAN_REFERENCE_DIR").unwrap());
    let mut positive = [0.0; GAINS];
    positive[17] = 6.0;
    let mut negative = positive;
    negative[17] = -6.0;
    let mut mixed = [0.0; GAINS];
    for (band, gain) in [
        (2, -4.0),
        (6, 3.0),
        (10, -2.0),
        (14, 6.0),
        (17, -3.0),
        (21, 4.0),
        (25, -6.0),
        (29, 2.0),
    ] {
        mixed[band] = gain;
    }
    let cases = [
        (
            "single-plus",
            None,
            positive,
            "abdcacee95868042008918354efe76047322df09be14bef2bcaba8b26fd7af21",
        ),
        (
            "single-minus",
            None,
            negative,
            "210d3464c48354172c3a1f19c99ed7b71e5069ea1f480075dfc4d81955640abc",
        ),
        (
            "mixed",
            None,
            mixed,
            "f01a0ed8c96517a007ac380adcffdf7c796eea6cc65175df2da93d322ffa543f",
        ),
        (
            "mixed-dialogue-100",
            Some(100),
            mixed,
            "1a279ff47cc47d7fc98bd8338b72c7c44402c568023741ade9b0e3cf9635d2e9",
        ),
    ];
    for model in ["1330", "1443"] {
        let configuration = fs::read(
            root.join(model)
                .join("generated-product-config/thx_spatial.conf.json"),
        )
        .unwrap();
        let configuration = LeviathanEqConfig::from_reference_json(&configuration).unwrap();
        for (case, level, gains, expected_digest) in cases {
            let expected = fs::read(
                root.join("stereo-eq-captures")
                    .join(model)
                    .join(format!("{case}.f32le")),
            )
            .unwrap();
            assert_eq!(format!("{:x}", Sha256::digest(&expected)), expected_digest);
            assert_eq!(expected.len(), INPUT.len());
            let mut processor = LeviathanStereoProcessor::new(level)
                .unwrap()
                .with_equalizer(&configuration, gains)
                .unwrap();
            let mut max_error = 0.0_f32;
            let mut actual = Vec::new();
            for (input, captured) in INPUT
                .as_chunks::<8>()
                .0
                .iter()
                .zip(expected.as_chunks::<8>().0)
            {
                let [left, right] = input.as_chunks::<4>().0 else {
                    unreachable!()
                };
                let [expected_left, expected_right] = captured.as_chunks::<4>().0 else {
                    unreachable!()
                };
                let frame =
                    processor.frame([f32::from_le_bytes(*left), f32::from_le_bytes(*right)]);
                for (value, wanted) in frame.into_iter().zip([
                    f32::from_le_bytes(*expected_left),
                    f32::from_le_bytes(*expected_right),
                ]) {
                    assert!(value.is_finite());
                    max_error = max_error.max((value - wanted).abs());
                }
                actual.push(frame);
            }
            println!("{model} {case}: maximum absolute error {max_error:.12e}");
            assert!(max_error <= 1.0e-8);
            processor.reset();
            for (input, expected) in INPUT.as_chunks::<8>().0.iter().zip(actual) {
                let [left, right] = input.as_chunks::<4>().0 else {
                    unreachable!()
                };
                assert_eq!(
                    processor.frame([f32::from_le_bytes(*left), f32::from_le_bytes(*right)]),
                    expected
                );
            }
        }
        let mut flat = LeviathanStereoProcessor::new(Some(50))
            .unwrap()
            .with_equalizer(&configuration, [0.0; GAINS])
            .unwrap();
        let mut expected = LeviathanStereoProcessor::new(Some(50)).unwrap();
        for bytes in INPUT.as_chunks::<8>().0 {
            let [left, right] = bytes.as_chunks::<4>().0 else {
                unreachable!()
            };
            let input = [f32::from_le_bytes(*left), f32::from_le_bytes(*right)];
            assert_eq!(flat.frame(input), expected.frame(input));
        }
        let mut invalid = [0.0; GAINS];
        invalid[0] = f32::NAN;
        assert!(matches!(
            LeviathanStereoProcessor::new(None)
                .unwrap()
                .with_equalizer(&configuration, invalid),
            Err(EqError::InvalidGain { band: 0 })
        ));
    }
}
