#![cfg(feature = "huntsman-actuation-lab")]

use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply, ReplyError, decode_reply},
    keyboard25::huntsman_actuation::{Read, Readback, RequestError, ResponseError, Setting},
    protocol25::CommandStatus,
};
use std::num::NonZeroU8;

fn reference_frames() -> [[u8; 90]; 4] {
    let text = include_str!("fixtures/huntsman-analog-read-replay.hex");
    text.lines()
        .map(|line| {
            assert_eq!(line.len(), 180);
            std::array::from_fn(|index| {
                u8::from_str_radix(&line[index * 2..index * 2 + 2], 16).unwrap()
            })
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

#[test]
fn maximum_batches_match_the_pinned_replay_and_decode_every_threshold() {
    let [
        actuation_request,
        actuation_response,
        rapid_request,
        rapid_response,
    ] = reference_frames();
    let slot = NonZeroU8::new(2).unwrap();
    let actuation_selectors: Vec<_> = (1..=15).collect();
    let rapid_selectors: Vec<_> = (1..=13).collect();
    let actuation = Read::new(Setting::Actuation, slot, &actuation_selectors).unwrap();
    let rapid = Read::new(Setting::RapidTrigger, slot, &rapid_selectors).unwrap();
    let mut encoder = Protocol25Encoder::default();
    for _ in 0..actuation_request[1] {
        encoder.encode([0; 3], &[], None).unwrap();
    }
    assert_eq!(actuation.encode(&mut encoder).unwrap(), actuation_request);
    assert_eq!(rapid.encode(&mut encoder).unwrap(), rapid_request);

    let reply = decode_reply(&actuation_response, &actuation_request).unwrap();
    let Readback::Actuation(rows) = actuation.decode(reply).unwrap() else {
        panic!("expected actuation rows");
    };
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(row.selector, actuation_selectors[index]);
        assert_eq!(row.release, 0x0600 + index as u16);
        assert_eq!(row.actuation, 0x0c00 + index as u16);
    }
    assert_eq!(rows.len(), 15);

    let reply = decode_reply(&rapid_response, &rapid_request).unwrap();
    let Readback::RapidTrigger(rows) = rapid.decode(reply).unwrap() else {
        panic!("expected Rapid Trigger rows");
    };
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(row.selector, rapid_selectors[index]);
        assert_eq!(row.enabled, (index % 2) as u8);
        assert_eq!(row.up_sensitivity, 0x1300 + index as u16);
        assert_eq!(row.down_sensitivity, 0x1900 + index as u16);
    }
    assert_eq!(rows.len(), 13);
}

#[test]
fn read_refuses_empty_oversized_and_duplicate_selectors() {
    let slot = NonZeroU8::MIN;
    for setting in [Setting::Actuation, Setting::RapidTrigger] {
        let limit = setting.batch_limit();
        let keys: Vec<_> = (0..=limit as u8).collect();
        assert_eq!(
            Read::new(setting, slot, &[]),
            Err(RequestError::BatchSize {
                requested: 0,
                limit
            })
        );
        assert_eq!(
            Read::new(setting, slot, &keys),
            Err(RequestError::BatchSize {
                requested: limit + 1,
                limit
            })
        );
        assert_eq!(
            Read::new(setting, slot, &[2, 1, 2]),
            Err(RequestError::DuplicateSelector(2))
        );
    }
}

#[test]
fn read_refuses_unmatched_frames_context_and_returned_selectors() {
    let [actuation_request, actuation_response, rapid_request, _] = reference_frames();
    assert_eq!(
        decode_reply(&actuation_response, &rapid_request),
        Err(ReplyError::Correlation)
    );
    let slot = NonZeroU8::new(2).unwrap();
    let read = Read::new(Setting::Actuation, slot, &[11]).unwrap();
    let decode = |payload| {
        read.decode(Reply {
            status: CommandStatus::Success,
            payload,
        })
    };
    assert_eq!(
        decode(&[0, 2, 11]),
        Err(ResponseError::PayloadLength {
            expected: 7,
            actual: 3
        })
    );
    assert_eq!(
        decode(&[1, 2, 11, 0, 0, 0, 0]),
        Err(ResponseError::UnexpectedContext {
            context: 1,
            slot: 2
        })
    );
    assert_eq!(
        decode(&[0, 3, 11, 0, 0, 0, 0]),
        Err(ResponseError::UnexpectedContext {
            context: 0,
            slot: 3
        })
    );
    assert_eq!(
        decode(&[0, 2, 12, 0, 0, 0, 0]),
        Err(ResponseError::UnexpectedSelector {
            expected: 11,
            actual: 12
        })
    );
    assert_eq!(
        read.decode(Reply {
            status: CommandStatus::NotSupported,
            payload: &[]
        }),
        Err(ResponseError::DeviceStatus(CommandStatus::NotSupported)),
    );
    assert!(decode_reply(&actuation_response, &actuation_request).is_ok());
}
