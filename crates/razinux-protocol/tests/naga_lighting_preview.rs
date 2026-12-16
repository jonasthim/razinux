#![cfg(feature = "naga-lighting-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::{
        wired_edit::ExchangeError,
        wired_lighting_preview::{
            BreathingColours, PreviewError, PreviewTransport, ReactiveDuration, TidalDirection,
            preview_breathing_cycle, preview_breathing_cycles, preview_random_tidal_cycles,
            preview_reactive_pulse, preview_spectrum_cycles, preview_static, preview_tidal_cycles,
        },
    },
};

#[derive(Default)]
struct PreviewFixture {
    mode: u8,
    writes: Vec<[u8; 90]>,
    colours: Vec<[u8; 3]>,
    spatial_rows: Option<Vec<[u8; 9]>>,
    holds: usize,
    reject_at: Option<usize>,
    cancel_after_holds: Option<usize>,
}

impl PreviewFixture {
    fn write_commands(&self) -> impl Iterator<Item = [u8; 3]> + '_ {
        self.writes
            .iter()
            .map(|report| [report[6], report[7], report[8]])
    }
}

impl PreviewTransport for PreviewFixture {
    type Error = &'static str;

    fn exchange(&mut self, request: &[u8; 90]) -> Result<Vec<u8>, Self::Error> {
        let payload: &[u8] = match (request[6], request[7]) {
            (0, 0x81) => &[2, 1],
            (0, 0x84) => &[self.mode, 0],
            (0, 0xb9) => &[4],
            (5, 0x84) => &[1],
            (15, 0x80) => &[1, 25, 3, 2, 2],
            (15, 0x84) => &[1, 1, 0],
            (15, 0x81) => &[1, 0, 1, 2, 3, 5, 8],
            (15, 0x82) => &[0, 1, 0, 0, 0, 0],
            (0, 0x04) => {
                self.writes.push(*request);
                self.mode = request[8];
                &[]
            }
            (15, 0x02) => {
                assert_eq!(self.mode, 3);
                self.writes.push(*request);
                &[]
            }
            _ => panic!("unexpected report"),
        };
        let mut reply = Protocol25Encoder::default()
            .encode([payload.len() as u8, request[6], request[7]], payload, None)
            .unwrap();
        reply[0] = 2;
        reply[1] = request[1];
        Ok(reply.to_vec())
    }

    fn send_frame(&mut self, request: &[u8; 90]) -> Result<(), Self::Error> {
        assert_eq!(self.mode, 3);
        self.writes.push(*request);
        if self.reject_at == Some(self.colours.len()) {
            return Err("short frame write");
        }
        assert_eq!(&request[5..13], &[14, 15, 3, 0, 0, 0, 0, 2]);
        let colour = request[13..16].try_into().unwrap();
        match &mut self.spatial_rows {
            Some(rows) => rows.push(request[13..22].try_into().unwrap()),
            None => assert_eq!(&request[13..22], [colour; 3].as_flattened()),
        }
        self.colours.push(colour);
        Ok(())
    }

    fn hold_frame(&mut self) {
        self.holds += 1;
    }

    fn cancelled(&self) -> bool {
        self.cancel_after_holds == Some(self.holds)
    }
}

#[test]
fn static_preview_matches_receiver_renderer_reports_at_the_protocol_boundary() {
    #[derive(serde::Deserialize)]
    struct ReceiverCapture {
        colour: [u8; 3],
        reports: Vec<Vec<u8>>,
    }

    let capture: ReceiverCapture =
        serde_json::from_str(include_str!("fixtures/naga-receiver-static-preview.json")).unwrap();
    let mut transport = PreviewFixture::default();
    let attempt = preview_static(
        &mut Protocol25Encoder::default(),
        &mut transport,
        capture.colour,
    )
    .unwrap();
    assert_eq!(attempt.stream, Ok(()));
    assert_eq!(attempt.reset, Ok(()));
    assert_eq!(attempt.restored, Ok(()));
    assert_eq!(transport.writes.len(), 4);
    assert_eq!(transport.writes.len(), capture.reports.len());
    for (mut actual, expected) in transport.writes.into_iter().zip(capture.reports) {
        // Razinux inserts independent reads between the reference writes.
        actual[1] = expected[1];
        assert_eq!(actual.as_slice(), expected);
    }
}

#[test]
fn cancelling_before_or_during_a_preview_preserves_the_original_device_state() {
    let mut transport = PreviewFixture {
        cancel_after_holds: Some(0),
        ..Default::default()
    };
    let cycles = std::num::NonZeroU8::MIN;
    assert_eq!(
        preview_spectrum_cycles(&mut Protocol25Encoder::default(), &mut transport, cycles),
        Err(PreviewError::Cancelled)
    );
    assert!(transport.writes.is_empty());

    transport.cancel_after_holds = Some(2);
    let attempt =
        preview_spectrum_cycles(&mut Protocol25Encoder::default(), &mut transport, cycles).unwrap();
    assert_eq!(attempt.stream, Err(PreviewError::Cancelled));
    assert_eq!(attempt.reset, Ok(()));
    assert_eq!(attempt.restored, Ok(()));
    assert_eq!(transport.holds, 2);
    assert_eq!(transport.mode, 0);
    assert_eq!(
        transport.write_commands().collect::<Vec<_>>(),
        [[0, 4, 3], [15, 2, 0], [15, 3, 0], [15, 3, 0], [0, 4, 0]]
    );
}

#[test]
fn tidal_cycles_match_native_spatial_frames_for_both_directions_and_restore() {
    #[derive(serde::Deserialize)]
    struct Capture {
        name: String,
        direction: String,
        colours: Option<[[u8; 3]; 2]>,
        frames: Vec<[u8; 9]>,
    }

    let captures: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/naga-wired-tidal.json")).unwrap();
    assert_eq!(captures.len(), 5);
    for capture in captures {
        let direction = match capture.direction.as_str() {
            "inward" => TidalDirection::Inward,
            "outward" => TidalDirection::Outward,
            _ => panic!("unexpected fixture direction"),
        };
        let mut transport = PreviewFixture {
            spatial_rows: Some(Vec::new()),
            ..Default::default()
        };
        let mut encoder = Protocol25Encoder::default();
        let cycles = std::num::NonZeroU8::new(4).unwrap();
        let attempt = match capture.colours {
            Some([first, second]) => preview_tidal_cycles(
                &mut encoder,
                &mut transport,
                first,
                second,
                direction,
                cycles,
            ),
            None => preview_random_tidal_cycles(&mut encoder, &mut transport, direction, cycles),
        }
        .unwrap();
        let rows = transport.spatial_rows.unwrap();
        assert_eq!(rows.len(), 501, "{}", capture.name);
        assert_eq!(capture.frames.len(), rows.len(), "{}", capture.name);
        for (frame, (actual, expected)) in rows.iter().zip(&capture.frames).enumerate() {
            assert_eq!(actual, expected, "{} frame {frame}", capture.name);
        }
        assert_eq!(transport.holds, rows.len(), "{}", capture.name);
        assert_eq!(attempt.stream, Ok(()));
        assert_eq!(attempt.reset, Ok(()));
        assert_eq!(attempt.restored, Ok(()));
    }
}

#[test]
fn rejected_frame_cleans_up_while_the_same_connection_remains_available() {
    let mut transport = PreviewFixture {
        reject_at: Some(0),
        ..Default::default()
    };
    let attempt = preview_static(
        &mut Protocol25Encoder::default(),
        &mut transport,
        [0x24, 0x68, 0xac],
    )
    .unwrap();

    assert_eq!(
        attempt.stream,
        Err(PreviewError::Exchange(ExchangeError::Transport(
            "short frame write"
        )))
    );
    assert_eq!(attempt.reset, Ok(()));
    assert_eq!(attempt.restored, Ok(()));
    assert_eq!(transport.holds, 0);
    assert_eq!(
        transport.write_commands().collect::<Vec<_>>(),
        [[0, 4, 3], [15, 2, 0], [15, 3, 0], [0, 4, 0]]
    );
}

#[test]
fn reactive_pulse_matches_native_fades_and_restores_the_original_mode() {
    #[derive(serde::Deserialize)]
    struct Capture {
        name: String,
        duration: String,
        colour: [u8; 3],
        frames: Vec<[u8; 3]>,
    }

    let captures: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/naga-wired-reactive-pulses.json")).unwrap();
    assert_eq!(captures.len(), 6);
    for capture in captures {
        let duration = match capture.duration.as_str() {
            "short" => ReactiveDuration::Short,
            "medium" => ReactiveDuration::Medium,
            "long" => ReactiveDuration::Long,
            _ => panic!("unexpected fixture duration"),
        };
        let mut transport = PreviewFixture::default();
        let attempt = preview_reactive_pulse(
            &mut Protocol25Encoder::default(),
            &mut transport,
            capture.colour,
            duration,
        )
        .unwrap();
        assert_eq!(transport.colours, capture.frames, "{}", capture.name);
        assert_eq!(transport.holds, transport.colours.len(), "{}", capture.name);
        assert_eq!(transport.mode, 0, "{}", capture.name);
        assert_eq!(attempt.stream, Ok(()));
        assert_eq!(attempt.reset, Ok(()));
        assert_eq!(attempt.restored, Ok(()));
    }
}

#[test]
fn partial_reactive_pulse_stops_streaming_and_restores_the_baseline() {
    let mut transport = PreviewFixture {
        reject_at: Some(5),
        ..Default::default()
    };
    let attempt = preview_reactive_pulse(
        &mut Protocol25Encoder::default(),
        &mut transport,
        [0x24, 0x68, 0xac],
        ReactiveDuration::Long,
    )
    .unwrap();
    assert_eq!(transport.holds, 5);
    assert_eq!(transport.write_commands().last(), Some([0, 4, 0]));
    assert_eq!(
        attempt.stream,
        Err(PreviewError::Exchange(ExchangeError::Transport(
            "short frame write"
        )))
    );
    assert_eq!(attempt.reset, Ok(()));
    assert_eq!(attempt.restored, Ok(()));
}

#[test]
fn breathing_cycles_match_native_colours_and_restore_the_original_mode() {
    #[derive(serde::Deserialize)]
    struct Capture {
        name: String,
        colours: Vec<[u8; 3]>,
        startup: Vec<[u8; 3]>,
        frames: Vec<[u8; 3]>,
    }

    let captures: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/naga-wired-breathing-cycles.json")).unwrap();
    assert_eq!(captures.len(), 2);

    for capture in captures {
        let (colours, frame_count) = match capture.colours.as_slice() {
            [first] => (BreathingColours::Single(*first), 175),
            [first, second] => (BreathingColours::Dual(*first, *second), 350),
            _ => panic!("expected one or two fixture colours"),
        };
        let mut transport = PreviewFixture::default();
        let attempt =
            preview_breathing_cycle(&mut Protocol25Encoder::default(), &mut transport, colours)
                .unwrap();
        assert_eq!(capture.startup.len(), 75);
        assert_eq!(capture.frames.len(), frame_count);
        assert_eq!(
            &transport.colours[..capture.startup.len()],
            &capture.startup,
            "{} startup",
            capture.name,
        );
        assert_eq!(
            &transport.colours[capture.startup.len()..],
            &capture.frames[capture.startup.len() - 1..],
            "{} steady playback",
            capture.name,
        );
        assert_eq!(transport.holds, frame_count + 1, "{}", capture.name);
        assert_eq!(transport.mode, 0, "{}", capture.name);
        assert_eq!(attempt.stream, Ok(()));
        assert_eq!(attempt.reset, Ok(()));
        assert_eq!(attempt.restored, Ok(()));
    }
}

#[test]
fn random_breathing_keeps_its_colour_sequence_through_one_preview() {
    #[derive(serde::Deserialize)]
    struct Capture {
        unix_seconds: u64,
        colours: Vec<[u8; 3]>,
        frames: Vec<[u8; 3]>,
    }

    let capture: Capture =
        serde_json::from_str(include_str!("fixtures/naga-wired-random-breathing.json")).unwrap();
    let mut transport = PreviewFixture::default();
    let cycles = u8::try_from(capture.colours.len()).unwrap();
    let count = std::num::NonZeroU8::new(cycles).unwrap();
    let attempt = preview_breathing_cycles(
        &mut Protocol25Encoder::default(),
        &mut transport,
        BreathingColours::random_at(capture.unix_seconds),
        count,
    )
    .unwrap();

    assert_eq!(transport.colours, capture.frames);
    let peaks = (0..usize::from(cycles))
        .map(|cycle| transport.colours[1 + 175 * cycle + 90])
        .collect::<Vec<_>>();
    assert_eq!(peaks, capture.colours);
    assert_eq!(transport.holds, 701);
    assert_eq!(transport.mode, 0);
    assert_eq!(attempt.stream, Ok(()));
    assert_eq!(attempt.reset, Ok(()));
    assert_eq!(attempt.restored, Ok(()));
    assert_eq!(
        transport
            .write_commands()
            .filter(|row| row[..2] == [0, 4])
            .count(),
        2,
    );
}

#[test]
fn spectrum_matches_native_startup_cycle_wrap_and_restores_mode() {
    #[derive(serde::Deserialize)]
    struct Capture {
        cycle_frames: usize,
        frames: Vec<[u8; 3]>,
    }
    let reference: Capture =
        serde_json::from_str(include_str!("fixtures/naga-wired-spectrum.json")).unwrap();
    let mut transport = PreviewFixture::default();
    let attempt = preview_spectrum_cycles(
        &mut Protocol25Encoder::default(),
        &mut transport,
        std::num::NonZeroU8::new(2).unwrap(),
    )
    .unwrap();
    assert_eq!(attempt.stream, Ok(()));
    assert_eq!(attempt.reset, Ok(()));
    assert_eq!(attempt.restored, Ok(()));
    assert_eq!(transport.holds, 1 + 2 * reference.cycle_frames);
    assert_eq!(
        transport.colours[..reference.frames.len()],
        reference.frames
    );
    assert_eq!(
        transport.colours[75..=reference.cycle_frames],
        transport.colours[reference.cycle_frames + 75..]
    );
    assert_eq!(transport.mode, 0);
}
