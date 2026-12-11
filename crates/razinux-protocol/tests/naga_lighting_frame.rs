#![cfg(feature = "naga-lighting-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::wired_lighting_frame::{FrameError, encode_render_frame},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Capture {
    name: String,
    region: u8,
    columns: u8,
    pixels: Vec<[u8; 3]>,
    packets: Vec<String>,
}

#[test]
fn lighting_rows_match_complete_vendor_renderer_reports() {
    let captures: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/naga-wired-render-rows.json")).unwrap();
    assert_eq!(captures.len(), 3);
    for capture in captures {
        let packets = encode_render_frame(
            &mut Protocol25Encoder::default(),
            capture.region,
            capture.columns,
            &capture.pixels,
        )
        .unwrap();
        assert_eq!(packets.len(), capture.packets.len(), "{}", capture.name);
        for (packet, expected) in packets.iter().zip(capture.packets) {
            let expected: Vec<_> = (0..expected.len())
                .step_by(2)
                .map(|index| u8::from_str_radix(&expected[index..index + 2], 16).unwrap())
                .collect();
            assert_eq!(packet.as_slice(), expected, "{}", capture.name);
        }
    }
}

#[test]
fn malformed_frames_leave_the_transaction_counter_unchanged() {
    let mut encoder = Protocol25Encoder::default();
    for (columns, pixels, expected) in [
        (0, &[][..], FrameError::ColumnCount),
        (26, &[[0; 3]; 26][..], FrameError::ColumnCount),
        (2, &[[0; 3]; 3][..], FrameError::IncompleteRows),
        (1, &[][..], FrameError::RowCount),
        (1, &[[0; 3]; 257][..], FrameError::RowCount),
    ] {
        assert_eq!(
            encode_render_frame(&mut encoder, 0, columns, pixels),
            Err(expected)
        );
    }

    let upper_bound = encode_render_frame(&mut encoder, 0, 1, &[[1, 2, 3]; 256]).unwrap();
    assert_eq!(upper_bound.len(), 256);
    assert_eq!(upper_bound[0][1], 0);
    assert_eq!(upper_bound[30][1], 30);
    assert_eq!(upper_bound[31][1], 0);
    assert_eq!(&upper_bound[255][8..16], &[0, 0, 255, 0, 0, 1, 2, 3]);
}
