use razinux_protocol::mousemat25::{
    frame::FrameLayout,
    uniform::{BreathingColours, UniformEffect, UniformRenderer},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct CapturedEffect {
    product: u16,
    effect: u8,
    capture_sha256: String,
    frames: Vec<[u8; 3]>,
}

#[test]
fn recovered_uniform_sequences_match_all_seven_native_layouts() {
    let captured: Vec<CapturedEffect> =
        serde_json::from_str(include_str!("fixtures/mousemat-uniform-defaults.json")).unwrap();
    assert_eq!(captured.len(), 21);
    for row in captured {
        let layout = FrameLayout::for_catalogue_product(row.product).unwrap();
        assert_eq!(row.capture_sha256.len(), 64);
        let green = [0, 255, 0];
        let effect = match row.effect {
            1 => UniformEffect::Static(green),
            2 => UniformEffect::Breathing(BreathingColours::Single(green)),
            3 => UniformEffect::Spectrum,
            _ => panic!("Unexpected captured uniform effect"),
        };
        let expected_count = match row.effect {
            1 => 75,
            2 => 176,
            3 if matches!(row.product, 3072 | 3077) => 944,
            3 => 180,
            _ => unreachable!(),
        };
        assert_eq!(row.frames.len(), expected_count);
        let mut renderer = UniformRenderer::new(layout, effect);
        for (tick, expected) in row.frames.iter().enumerate() {
            assert_eq!(
                renderer.next_output(),
                vec![*expected; layout.output_columns()],
                "product {} effect {} tick {tick}",
                row.product,
                row.effect
            );
        }
        if row.effect == 1 {
            assert_eq!(renderer.next_output(), vec![green; layout.output_columns()]);
        }
    }
}

#[derive(Deserialize)]
struct CapturedCustomEffect {
    product: u16,
    effect: String,
    capture_sha256: String,
    unix_start: u64,
    frames: Vec<[u8; 3]>,
}

#[test]
fn custom_colours_and_two_random_cycles_match_the_native_renderer() {
    let captured: Vec<CapturedCustomEffect> =
        serde_json::from_str(include_str!("fixtures/mousemat-uniform-custom.json")).unwrap();
    assert_eq!(captured.len(), 16);
    for row in captured {
        let layout = FrameLayout::for_catalogue_product(row.product).unwrap();
        assert_eq!(row.capture_sha256.len(), 64);
        let first = [36, 104, 172];
        let second = [172, 104, 36];
        let (effect, count) = match row.effect.as_str() {
            "static" => (UniformEffect::Static(first), 75),
            "single" => (
                UniformEffect::Breathing(BreathingColours::Single(first)),
                176,
            ),
            "dual" => (
                UniformEffect::Breathing(BreathingColours::Dual(first, second)),
                351,
            ),
            "random" => (
                UniformEffect::Breathing(BreathingColours::random_at(row.unix_start)),
                351,
            ),
            _ => panic!("Unexpected captured custom effect"),
        };
        assert_eq!(row.frames.len(), count);
        let mut renderer = UniformRenderer::new(layout, effect);
        for (tick, expected) in row.frames.iter().enumerate() {
            assert_eq!(
                renderer.next_output(),
                vec![*expected; layout.output_columns()],
                "product {} effect {} tick {tick}",
                row.product,
                row.effect
            );
        }
    }
}
