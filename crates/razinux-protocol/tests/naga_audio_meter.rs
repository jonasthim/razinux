#![cfg(feature = "naga-lighting-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::{audio_meter::UniformAudioMeter, wired_lighting_frame::encode_render_frame},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Capture {
    name: String,
    colours: [[u8; 3]; 3],
    middle_percent: u8,
    gain_quarters: u8,
    decay_ms: u16,
    timeline: Vec<(usize, f32)>,
    frames: Vec<(usize, [u8; 3])>,
    transport_rows: Vec<(usize, String)>,
}

#[test]
fn meter_colours_and_wired_rows_match_the_reference_captures() {
    let captures: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/naga-audio-meter.json")).unwrap();
    assert_eq!(captures.len(), 2);

    let mut encoder = Protocol25Encoder::default();
    for capture in captures {
        let mut meter = UniformAudioMeter::new(
            capture.colours,
            capture.middle_percent,
            capture.gain_quarters,
            capture.decay_ms,
        )
        .unwrap();
        let mut levels = capture.timeline.into_iter().peekable();
        let mut peak = 0.0;
        let mut frames = capture.frames.iter().peekable();
        let mut transport = capture.transport_rows.iter().peekable();
        for index in 0..=capture.frames.last().unwrap().0 {
            if levels.peek().is_some_and(|(tick, _)| *tick == index) {
                peak = levels.next().unwrap().1;
            }
            let rgb = meter.tick(peak).unwrap();
            if frames.peek().is_some_and(|(tick, _)| *tick == index) {
                assert_eq!(
                    &rgb,
                    &frames.next().unwrap().1,
                    "{} tick {index}",
                    capture.name,
                );
            }
            if transport.peek().is_some_and(|(tick, _)| *tick == index) {
                let packets = encode_render_frame(&mut encoder, 0, 3, &[rgb; 3]).unwrap();
                assert_eq!(packets.len(), 1);
                let actual = packets[0]
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<Vec<_>>()
                    .concat();
                assert_eq!(
                    actual,
                    transport.next().unwrap().1,
                    "{} report at tick {index}",
                    capture.name,
                );
            }
        }
        assert!(levels.next().is_none());
        assert!(frames.next().is_none());
        assert!(transport.next().is_none());
    }
}

#[test]
fn invalid_peak_does_not_consume_a_decay_tick() {
    let colours = [[0, 255, 0], [255, 255, 0], [255, 0, 0]];
    let mut meter = UniformAudioMeter::new(colours, 50, 4, 1000).unwrap();
    assert_eq!(meter.tick(1.0), Some([255, 0, 0]));
    for peak in [f32::NAN, f32::NEG_INFINITY, -0.5, 1.5, f32::INFINITY] {
        assert_eq!(meter.tick(peak), None);
    }
    assert_eq!(meter.tick(0.0), Some([255, 20, 0]));
}
