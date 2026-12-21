use razinux_protocol::mousemat25::tidal::{TidalColours, TidalDirection, TidalRenderer};
use serde::Deserialize;

#[derive(Deserialize)]
struct CapturedTidal {
    product: u16,
    label: String,
    capture_sha256: String,
    frames: Vec<Vec<u8>>,
}

#[test]
fn native_tidal_sequences_match_each_multicolumn_layout_and_direction() {
    let captures: Vec<CapturedTidal> =
        serde_json::from_str(include_str!("fixtures/mousemat-native-tidal.json")).unwrap();
    assert_eq!(captures.len(), 16);
    for captured in captures {
        assert_eq!(captured.capture_sha256.len(), 64);
        assert_eq!(captured.frames.len(), 501);
        let direction = if captured.label.ends_with("inward") {
            TidalDirection::Inward
        } else {
            assert!(captured.label.ends_with("outward"));
            TidalDirection::Outward
        };
        let colours = if captured.label.contains("random") {
            TidalColours::Random
        } else {
            TidalColours::Fixed([[36, 104, 172], [172, 104, 36]])
        };
        let mut renderer =
            TidalRenderer::for_catalogue_product(captured.product, colours, direction).unwrap();
        assert_eq!(
            renderer.cycle_ticks(),
            if captured.product == 3077 { 124 } else { 125 }
        );
        for (tick, expected) in captured.frames.iter().enumerate() {
            let actual: Vec<u8> = renderer.next_output().into_iter().flatten().collect();
            assert_eq!(
                actual, *expected,
                "product {} {} tick {tick}",
                captured.product, captured.label
            );
        }
    }
}

#[test]
fn single_pixel_and_unmapped_models_have_no_reference_tidal_renderer() {
    for product in [3073, 3074, 3075, 3078, 3079] {
        assert!(
            TidalRenderer::for_catalogue_product(
                product,
                TidalColours::Random,
                TidalDirection::Inward
            )
            .is_none()
        );
    }
}
