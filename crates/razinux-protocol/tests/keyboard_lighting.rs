use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply, decode_reply},
    lighting25::{BrightnessReadError, MatrixRow, MatrixRowError, StoredBrightness},
    naga_pro::{Command, Query, Response, lighting::brightness_percent},
    protocol25::CommandStatus,
};
use serde::Deserialize;
use std::num::NonZeroU8;

#[derive(Deserialize)]
struct Capture {
    product_id: u16,
    profiles: u8,
    samples: Vec<Exchange>,
}

#[derive(Deserialize)]
struct Exchange {
    request: String,
    reply: String,
}

fn frame(hex: &str) -> [u8; 90] {
    assert_eq!(hex.len(), 180);
    std::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
}

fn selector(profile: u8, region: u8) -> StoredBrightness {
    StoredBrightness {
        profile_id: NonZeroU8::new(profile).unwrap(),
        region_id: NonZeroU8::new(region).unwrap(),
    }
}

#[test]
fn shared_codec_matches_loaded_keyboard_middleware_across_profiles_and_regions() {
    // The pinned middleware generated the requests in an offline browser.
    // The USB fixture supplied the replies. This test never opens a device.
    let captures: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/keyboard-lighting-middleware.json")).unwrap();
    assert_eq!(
        captures
            .iter()
            .map(|capture| capture.product_id)
            .collect::<Vec<_>>(),
        [0x0287, 0x02a6]
    );
    for capture in captures {
        let last = capture.profiles;
        let requests = [
            None,
            Some(selector(1, 7)),
            None,
            Some(selector(last, 7)),
            Some(selector(last, 3)),
        ];
        assert_eq!(capture.samples.len(), requests.len());
        let mut encoder = Protocol25Encoder::default();
        for (sample, request) in capture.samples.iter().zip(requests) {
            let encoded = match request {
                Some(brightness) => brightness.encode(&mut encoder),
                None => Ok(Command::LightingRegions.encode(&mut encoder).unwrap()),
            }
            .unwrap();
            assert_eq!(encoded, frame(&sample.request));

            let response = frame(&sample.reply);
            let reply = decode_reply(&response, &encoded).unwrap();
            if let Some(brightness) = request {
                assert_eq!(brightness_percent(brightness.decode(reply).unwrap()), 51);
            } else {
                let report = Command::LightingRegions.decode(reply).unwrap();
                let Response::LightingRegions { regions } = report else {
                    panic!("Expected lighting regions");
                };
                assert_eq!(
                    regions
                        .iter()
                        .map(|region| region.id.get())
                        .collect::<Vec<_>>(),
                    [7, 3]
                );
            }
        }
        // The shared codec is available independently of native HID admission.
        assert!(!Query::LightingRegions {}.supports_usb_product(capture.product_id));
    }
}

#[test]
fn returns_no_brightness_for_a_different_profile_region_or_failed_reply() {
    let request = selector(4, 3);
    for payload in [&[1, 3, 128][..], &[4, 7, 128][..]] {
        assert_eq!(
            request.decode(Reply {
                status: CommandStatus::Success,
                payload
            }),
            Err(BrightnessReadError::SelectorMismatch)
        );
    }
    assert_eq!(
        request.decode(Reply {
            status: CommandStatus::Success,
            payload: &[4, 3]
        }),
        Err(BrightnessReadError::PayloadLength(2))
    );
    assert_eq!(
        request.decode(Reply {
            status: CommandStatus::Failed,
            payload: &[4, 3, 128]
        }),
        Err(BrightnessReadError::DeviceStatus(CommandStatus::Failed))
    );
}

#[test]
fn shared_matrix_encoder_matches_both_keyboard_middleware_captures() {
    #[derive(Deserialize)]
    struct MatrixCapture {
        product_id: u16,
        samples: Vec<Exchange>,
    }

    let captures: Vec<MatrixCapture> =
        serde_json::from_str(include_str!("fixtures/keyboard-chroma-matrix.json")).unwrap();
    assert_eq!(
        captures
            .iter()
            .map(|capture| capture.product_id)
            .collect::<Vec<_>>(),
        [647, 678]
    );
    let full_row: [[u8; 3]; 25] = std::array::from_fn(|i| {
        let first = (i * 3) as u8;
        [first, first + 1, first + 2]
    });
    for capture in captures {
        let mut encoder = Protocol25Encoder::default();
        let rows = [
            MatrixRow {
                profile: 0,
                region: 2,
                row: 1,
                first_column: 4,
                colours: &[[1, 2, 3], [200, 210, 220]],
            },
            MatrixRow {
                profile: 0,
                region: 2,
                row: 2,
                first_column: 0,
                colours: &full_row,
            },
        ];
        assert_eq!(capture.samples.len(), rows.len());
        for (row, sample) in rows.into_iter().zip(capture.samples) {
            let encoded = row.encode(&mut encoder).unwrap();
            assert_eq!(encoded, frame(&sample.request));
            let response = frame(&sample.reply);
            assert_eq!(
                decode_reply(&response, &encoded).unwrap(),
                Reply {
                    status: CommandStatus::Success,
                    payload: &[],
                }
            );
        }
    }
}

#[test]
fn shared_matrix_encoder_matches_native_keyboard_static_frames() {
    #[derive(Deserialize)]
    struct StaticFrame {
        product: u16,
        edition: u8,
        layout: u8,
        rows: u8,
        columns: u8,
        static_rgb: [u8; 3],
        lit_pixels: Vec<usize>,
        packets: Vec<String>,
    }

    // The pinned Lighting Engine translated each captured native event into
    // full-width reports. The lit positions come from the selected manifest.
    let captures: Vec<StaticFrame> =
        serde_json::from_str(include_str!("fixtures/keyboard-chroma-native-rows.json")).unwrap();
    assert_eq!(
        captures
            .iter()
            .map(|case| (
                case.product,
                case.edition,
                case.layout,
                case.rows,
                case.columns
            ))
            .collect::<Vec<_>>(),
        [
            (647, 0, 1, 8, 24),
            (647, 0, 3, 8, 24),
            (678, 0, 1, 6, 22),
            (678, 0, 3, 6, 22),
        ]
    );
    for capture in captures {
        let columns = usize::from(capture.columns);
        let mut pixels = vec![[0; 3]; usize::from(capture.rows) * columns];
        for index in capture.lit_pixels {
            pixels[index] = capture.static_rgb;
        }
        assert_eq!(capture.packets.len(), usize::from(capture.rows));
        let mut encoder = Protocol25Encoder::default();
        for (row, (colours, packet)) in pixels
            .chunks_exact(columns)
            .zip(capture.packets)
            .enumerate()
        {
            let encoded = MatrixRow {
                profile: 0,
                region: 0,
                row: row.try_into().unwrap(),
                first_column: 0,
                colours,
            }
            .encode(&mut encoder)
            .unwrap();
            assert_eq!(
                encoded,
                frame(&packet),
                "product {}, edition {}, layout {}, row {row}",
                capture.product,
                capture.edition,
                capture.layout
            );
        }
    }
}

#[test]
fn invalid_matrix_rows_do_not_advance_the_transaction() {
    let row = MatrixRow {
        profile: 0,
        region: 2,
        row: 1,
        first_column: u8::MAX,
        colours: &[[1, 2, 3]],
    };
    let mut encoder = Protocol25Encoder::default();
    for colours in [&[][..], &[[0; 3]; 26]] {
        assert_eq!(
            MatrixRow { colours, ..row }.encode(&mut encoder),
            Err(MatrixRowError::ColumnCount)
        );
    }
    assert_eq!(
        MatrixRow {
            colours: &[[1, 2, 3]; 2],
            ..row
        }
        .encode(&mut encoder),
        Err(MatrixRowError::ColumnRange)
    );
    let encoded = row.encode(&mut encoder).unwrap();
    assert_eq!(encoded[1], 0);
    assert_eq!(
        &encoded[5..16],
        &[8, 0x0f, 0x03, 0, 2, 1, 255, 255, 1, 2, 3]
    );
}
