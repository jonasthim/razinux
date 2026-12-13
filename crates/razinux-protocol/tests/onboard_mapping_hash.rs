#![cfg(feature = "profile-mapping-hash-write-lab")]

use razinux_protocol::{
    frame25::{Protocol25Encoder, decode_reply},
    profiles25::{
        ProfileMetadata, ProfileRead,
        hash_write::{ApplyError, ExchangeError, MappingHashEdit, PlanError},
    },
    protocol25::CommandStatus,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Capture {
    phase: String,
    pairs: [Exchange; 4],
}

#[derive(Deserialize)]
struct CapturedWrites {
    edited: [Exchange; 4],
    restored: [Exchange; 4],
}

#[derive(Clone, Deserialize)]
struct Exchange {
    request: String,
    reply: String,
}

fn frame(text: &str) -> [u8; 90] {
    assert_eq!(text.len(), 180);
    std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
}

fn reads(phase: &str) -> [Exchange; 4] {
    let captures: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/onboard-profile-metadata.json")).unwrap();
    captures
        .into_iter()
        .find(|capture| capture.phase == phase)
        .unwrap()
        .pairs
}

fn writes() -> CapturedWrites {
    serde_json::from_str(include_str!("fixtures/huntsman-profile-mapping-hash.json")).unwrap()
}

fn decode_reads(pairs: &[Exchange; 4]) -> ProfileMetadata {
    let replies = pairs.each_ref().map(|pair| frame(&pair.reply));
    let read = ProfileRead {
        slot: 3.try_into().unwrap(),
    };
    read.decode(std::array::from_fn(|i| {
        decode_reply(&replies[i], &frame(&pairs[i].request)).unwrap()
    }))
    .unwrap()
}

fn reply_for(pair: &Exchange, request: &[u8; 90]) -> Result<[u8; 91], ()> {
    let expected_request = frame(&pair.request);
    // The Rust transaction adds its own baseline reads, so it assigns its own
    // transaction IDs. Compare everything outside the transaction byte.
    assert_eq!(request[0], expected_request[0]);
    assert_eq!(request[2..], expected_request[2..]);
    let mut reply = [0; 91];
    reply[1..].copy_from_slice(&frame(&pair.reply));
    reply[2] = request[1];
    Ok(reply)
}

fn alter_reply(pair: &mut Exchange, index: usize, value: u8) {
    let mut reply = frame(&pair.reply);
    reply[index] = value;
    reply[88] = reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
    pair.reply = reply.iter().map(|byte| format!("{byte:02x}")).collect();
}

#[test]
fn matches_huntsman_metadata_writes_and_restores_every_byte() {
    let original = reads("baseline");
    let changed = reads("edited");
    let restored = reads("restored");
    let baseline = decode_reads(&original);
    let target = decode_reads(&changed);
    assert_eq!(baseline.slot().get(), 3);
    assert!(matches!(
        MappingHashEdit::new(&baseline, *baseline.mapping_hash()),
        Err(PlanError::Unchanged)
    ));
    let plan = MappingHashEdit::new(&baseline, *target.mapping_hash()).unwrap();
    let mut encoder = Protocol25Encoder::default();
    let CapturedWrites {
        edited,
        restored: restore_writes,
    } = writes();

    let mut apply_steps = original.iter().chain(&edited).chain(&changed);
    let report = plan
        .apply_with_transport(&mut encoder, |request| {
            reply_for(apply_steps.next().unwrap(), request)
        })
        .unwrap();
    assert_eq!(report.as_bytes(), target.as_bytes());
    assert_eq!(report.as_bytes()[..244], baseline.as_bytes()[..244]);
    assert!(apply_steps.next().is_none());

    let mut restore_steps = changed.iter().chain(&restore_writes).chain(&restored);
    let report = plan
        .restore()
        .apply_with_transport(&mut encoder, |request| {
            reply_for(restore_steps.next().unwrap(), request)
        })
        .unwrap();
    assert_eq!(report.as_bytes(), baseline.as_bytes());
    assert!(restore_steps.next().is_none());
}

#[test]
fn makes_no_writes_when_the_full_baseline_has_changed() {
    let mut original = reads("baseline");
    let baseline = decode_reads(&original);
    let plan = MappingHashEdit::new(&baseline, *b"6911d5").unwrap();
    // The owner changed while the mapping hash and slot stayed the same.
    alter_reply(&mut original[1], 13 + (116 - 64), b'F');
    let mut replay = original.iter();
    let result = plan.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
        reply_for(replay.next().unwrap(), request)
    });
    assert_eq!(result, Err(ApplyError::BaselineChanged));
    assert!(replay.next().is_none());
}

#[test]
fn stops_at_the_first_unconfirmed_write_and_refuses_a_mixed_readback() {
    let original = reads("baseline");
    let baseline = decode_reads(&original);
    let plan = MappingHashEdit::new(&baseline, *b"6911d5").unwrap();

    let mut rejected = writes().edited;
    alter_reply(&mut rejected[1], 0, 3);
    let mut replay = original.iter().chain(&rejected[..2]);
    let result = plan.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
        reply_for(replay.next().unwrap(), request)
    });
    assert_eq!(
        result,
        Err(ApplyError::Unconfirmed {
            accepted_fragments: 1,
            failure: ExchangeError::DeviceStatus(CommandStatus::Failed),
        })
    );
    assert!(replay.next().is_none());

    let edited = writes().edited;
    let mut readback = reads("edited");
    alter_reply(&mut readback[1], 13 + (116 - 64), b'F');
    let mut replay = original.iter().chain(&edited).chain(&readback);
    let result = plan.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
        reply_for(replay.next().unwrap(), request)
    });
    assert_eq!(
        result,
        Err(ApplyError::Unconfirmed {
            accepted_fragments: 4,
            failure: ExchangeError::RecordMismatch,
        })
    );
    assert!(replay.next().is_none());
}
