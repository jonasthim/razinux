use razinux_protocol::{
    frame25::Protocol25Encoder,
    mousemat25::frame::{FrameError, FrameLayout},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Product {
    product: u16,
    logical_dimensions: [u8; 2],
    output_to_logical: Vec<[u8; 2]>,
    device_pixels: Vec<[u8; 3]>,
    direct_packets: Vec<Vec<u8>>,
    batch_available_packets: Vec<Vec<u8>>,
    repeated_packets: Vec<Vec<u8>>,
}

fn reference() -> Vec<Product> {
    serde_json::from_str(include_str!("fixtures/mousemat-native-frames.json")).unwrap()
}

fn assert_reports(actual: &[[u8; 90]], expected: &[Vec<u8>]) {
    assert_eq!(actual.len(), expected.len());
    for (actual, expected) in actual.iter().zip(expected) {
        assert_eq!(actual.as_slice(), expected);
    }
}

#[test]
fn original_device_manifest_layouts_and_frame_reports_match() {
    let rows = reference();
    assert_eq!(
        rows.iter().map(|row| row.product).collect::<Vec<_>>(),
        [3072, 3073, 3074, 3076, 3077, 3078, 3080]
    );
    for row in rows {
        let layout = FrameLayout::for_catalogue_product(row.product).unwrap();
        assert_eq!(
            layout.logical_dimensions(),
            (row.logical_dimensions[0], row.logical_dimensions[1])
        );
        assert_eq!(layout.output_to_logical(), row.output_to_logical);
        assert_eq!(layout.output_columns(), row.device_pixels.len());
        let packets = layout
            .encode_output(&row.device_pixels, &mut Protocol25Encoder::default())
            .unwrap();
        assert_reports(&packets, &row.direct_packets);
        assert_reports(&packets, &row.batch_available_packets);
        let mut encoder = Protocol25Encoder::default();
        let repeated: Vec<_> = (0..33)
            .flat_map(|_| {
                layout
                    .encode_output(&row.device_pixels, &mut encoder)
                    .unwrap()
            })
            .collect();
        assert_reports(&repeated, &row.repeated_packets);
        if row.product == 3072 {
            assert_eq!(packets.len(), 2);
            assert_eq!(packets[1][5..10], [2, 3, 0x0a, 5, 0]);
        } else {
            assert_eq!(packets.len(), 1);
            assert_eq!(packets[0][6..8], [0x0f, 3]);
        }
    }
}

#[test]
fn frame_size_validation_keeps_the_transaction_counter_and_output_shape() {
    assert!(FrameLayout::for_catalogue_product(3075).is_none());
    for row in reference() {
        let layout = FrameLayout::for_catalogue_product(row.product).unwrap();
        let expected = layout.output_columns();
        let mut encoder = Protocol25Encoder::default();
        for actual in [0, expected - 1, expected + 1] {
            assert_eq!(
                layout.encode_output(&vec![[0, 0, 0]; actual], &mut encoder),
                Err(FrameError::PixelCount { expected, actual })
            );
        }
        let frames = layout
            .encode_output(&row.device_pixels, &mut encoder)
            .unwrap();
        assert_reports(&frames, &row.direct_packets);
    }
}

#[derive(Deserialize)]
struct RenderSample {
    effect: u8,
    index: usize,
    capture_sha256: String,
    device_pixels: Vec<[u8; 3]>,
}

#[derive(Deserialize)]
struct RenderedProduct {
    product: u16,
    samples: Vec<RenderSample>,
    packets: Vec<Vec<u8>>,
}

#[test]
fn native_renderer_frames_match_original_report_dispatch() {
    let rows: Vec<RenderedProduct> = serde_json::from_str(include_str!(
        "fixtures/mousemat-native-rendered-frames.json"
    ))
    .unwrap();
    assert_eq!(rows.len(), 7);
    for row in rows {
        let layout = FrameLayout::for_catalogue_product(row.product).unwrap();
        let mut encoder = Protocol25Encoder::default();
        let mut reports = Vec::new();
        let expected_effects: &[u8] = if layout.output_columns() == 1 {
            &[1, 2, 3, 5]
        } else {
            &[1, 2, 3, 4, 5, 19]
        };
        let mut effects = Vec::new();
        for samples in row.samples.chunks_exact(3) {
            effects.push(samples[0].effect);
            assert_eq!(samples[0].index, 0);
            assert!(samples[0].index < samples[1].index);
            assert!(samples[1].index < samples[2].index);
            assert_eq!(samples[0].capture_sha256.len(), 64);
            for sample in samples {
                assert_eq!(sample.effect, samples[0].effect);
                assert_eq!(sample.capture_sha256, samples[0].capture_sha256);
                reports.extend(
                    layout
                        .encode_output(&sample.device_pixels, &mut encoder)
                        .unwrap(),
                );
            }
        }
        effects.sort_unstable();
        assert_eq!(effects, expected_effects);
        assert_eq!(row.samples.len(), expected_effects.len() * 3);
        assert_reports(&reports, &row.packets);
    }
}
