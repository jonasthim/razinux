#![cfg(feature = "viper-button-research")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::AssignmentLayer,
    viper_buttons::{ReadError, SELECTORS, observe},
};
use std::convert::Infallible;

fn decode_hex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn replay(
    adjust: impl Fn(usize, &mut [u8]),
) -> Result<razinux_protocol::viper_buttons::Observation, ReadError<Infallible>> {
    let mut frames = include_str!("fixtures/viper-mini-assignment-read-replay.hex")
        .lines()
        .enumerate();
    observe(&mut Protocol25Encoder::default(), |frame| {
        let (index, line) = frames.next().expect("replay has one reply per request");
        let (sent, received) = line.split_once(' ').unwrap();
        let mut expected = decode_hex(sent);
        // The vendor starts with a different counter. Its byte is excluded from the checksum.
        expected[1] = frame[1];
        assert_eq!(frame.as_slice(), expected);
        let mut response = decode_hex(received);
        response[1] = frame[1];
        adjust(index, &mut response);
        response[88] = response[2..88].iter().fold(0, |sum, byte| sum ^ byte);
        let mut prefixed = [0; 91];
        prefixed[1..].copy_from_slice(&response);
        Ok(prefixed)
    })
}

#[test]
fn the_active_profile_and_both_layer_requests_match_the_reference() {
    let observation = replay(|_, _| {}).unwrap();
    assert_eq!(observation.active_profile.get(), 7);
    assert_eq!(observation.samples.len(), 3 * SELECTORS.len());
    for (sample, (layer, selector)) in observation.samples.iter().zip(
        AssignmentLayer::READBACK_ORDER
            .into_iter()
            .flat_map(|layer| SELECTORS.map(|selector| (layer, selector))),
    ) {
        assert_eq!((sample.requested_layer, sample.selector), (layer, selector));
        let expected_mode = if selector.is_multiple_of(2) {
            0
        } else {
            layer.selector()
        };
        assert_eq!(sample.report.reported_mode, expected_mode);
    }
}

#[test]
fn changed_profile_and_unstable_normal_bookends_are_rejected() {
    let changed_profile = replay(|index, reply| {
        if index == 28 {
            reply[8] = 4
        }
    });
    assert!(matches!(changed_profile, Err(ReadError::ContextChanged)));

    let changed_bookend = replay(|index, reply| {
        if index == 19 {
            reply[13] = 6
        }
    });
    assert!(matches!(changed_bookend, Err(ReadError::BaseLayerChanged)));
}

#[test]
fn response_identity_and_lengths_are_checked_independently_of_the_layer() {
    for (offset, value) in [(8, 2), (9, 6), (12, 6), (5, 9)] {
        let result = replay(|index, reply| {
            if index == 3 {
                reply[offset] = value
            }
        });
        assert!(matches!(result, Err(ReadError::UnexpectedAssignmentReply)));
    }
}
