#![cfg(feature = "keyboard-onboard-key-write-lab")]

use razinux_protocol::{
    frame25::{Protocol25Encoder, decode_reply},
    keyboard25::onboard_edit::{ApplyError, KeyError, Layer, ObservedMappingError, OnboardKeyEdit},
    profiles25::{ProfileMetadata, ProfileRead, hash_write},
};
use serde::Deserialize;

const BLACKWIDOW: &str = include_str!("fixtures/blackwidow-key-and-metadata.json");
const HUNTSMAN: &str = include_str!("fixtures/huntsman-key-and-metadata.json");
const OBSERVED_MAPPING: &str = r#"
{
  "31": {
    "NormalMode": {
      "mapping": {
        "inputID": "KEY_A",
        "outputType": "keyboardGroup",
        "keyboardGroup": {
          "key": {"HID": "4", "flag": 0, "pageID": "7"},
          "modifiers": []
        }
      }
    },
    "HypershiftMode": {
      "mapping": {
        "inputID": "KEY_A",
        "outputType": "keyboardGroup",
        "keyboardGroup": {
          "key": {"HID": "6", "flag": 0, "pageID": "7"},
          "modifiers": []
        }
      }
    }
  }
}
"#;

#[derive(Deserialize)]
struct Capture {
    baseline: [Exchange; 6],
    normal: LayerCapture,
    alternate: LayerCapture,
    refused_slot: [Exchange; 6],
    refused_write: Exchange,
}

#[derive(Deserialize)]
struct LayerCapture {
    edited: [Exchange; 6],
    edit_frames: [Exchange; 5],
    restore_frames: [Exchange; 5],
}

#[derive(Clone, Deserialize)]
struct Exchange {
    request: String,
    reply: String,
}

fn capture(json: &str) -> Capture {
    serde_json::from_str(json).unwrap()
}

fn frame(text: &str) -> [u8; 90] {
    assert_eq!(text.len(), 180);
    std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
}

fn metadata(reports: &[Exchange; 6], slot: u8) -> ProfileMetadata {
    let replies: [[u8; 90]; 4] = std::array::from_fn(|i| frame(&reports[i + 2].reply));
    let read = ProfileRead {
        slot: slot.try_into().unwrap(),
    };
    read.decode(std::array::from_fn(|i| {
        decode_reply(&replies[i], &frame(&reports[i + 2].request)).unwrap()
    }))
    .unwrap()
}

fn reply_for(pair: &Exchange, request: &[u8; 90]) -> Result<[u8; 91], ()> {
    let expected_request = frame(&pair.request);
    // Rust adds fresh verification passes, so its transaction IDs differ.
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

fn exchanges<'a>(
    before: &'a [Exchange; 6],
    after: &'a [Exchange; 6],
    writes: &'a [Exchange; 5],
) -> impl Iterator<Item = &'a Exchange> {
    before
        .iter()
        .chain(&writes[..1])
        .chain(&after[..2])
        .chain(&before[2..])
        .chain(&writes[1..])
        .chain(&after[2..])
        .chain(&after[..2])
}

#[test]
fn matches_pinned_blackwidow_key_and_hash_writes_and_restores_both_layers() {
    let cases = capture(BLACKWIDOW);
    verify_edit_and_restore(&cases);
    verify_refused_key_write(&cases, 4);
}

#[test]
fn matches_pinned_huntsman_key_and_hash_writes_and_restores_both_layers() {
    let cases = capture(HUNTSMAN);
    verify_edit_and_restore(&cases);
    verify_refused_key_write(&cases, 5);
}

fn verify_edit_and_restore(cases: &Capture) {
    let baseline = metadata(&cases.baseline, 3);
    for (layer, usage, capture) in [
        (Layer::Normal, 7, &cases.normal),
        (Layer::Hypershift, 8, &cases.alternate),
    ] {
        let expected = metadata(&capture.edited, 3);
        let plan = OnboardKeyEdit::from_observed_mapping(
            &baseline,
            &[31],
            OBSERVED_MAPPING,
            31,
            layer,
            usage,
        )
        .unwrap();
        let mut encoder = Protocol25Encoder::default();
        let mut edit = exchanges(&cases.baseline, &capture.edited, &capture.edit_frames);
        let result = plan
            .apply_with_transport(&mut encoder, |request| {
                reply_for(edit.next().unwrap(), request)
            })
            .unwrap();
        assert_eq!(result.as_bytes(), expected.as_bytes());
        assert!(edit.next().is_none());

        let mut restore = exchanges(&capture.edited, &cases.baseline, &capture.restore_frames);
        let result = plan
            .restore()
            .apply_with_transport(&mut encoder, |request| {
                reply_for(restore.next().unwrap(), request)
            })
            .unwrap();
        assert_eq!(result.as_bytes(), baseline.as_bytes());
        assert!(restore.next().is_none());
    }
}

#[test]
fn rejects_an_observed_mapping_that_disagrees_with_the_slot_hash() {
    let cases = capture(HUNTSMAN);
    let metadata = metadata(&cases.baseline, 3);
    let stale = OBSERVED_MAPPING.replace(r#""HID": "6""#, r#""HID": "8""#);
    let plan =
        OnboardKeyEdit::from_observed_mapping(&metadata, &[31], &stale, 31, Layer::Normal, 7);
    assert!(matches!(
        plan,
        Err(ObservedMappingError::BaselineHashMismatch)
    ));
}

#[test]
fn refuses_layer_aliases_before_writing() {
    let cases = capture(HUNTSMAN);
    let hash = *metadata(&cases.normal.edited, 3).mapping_hash();
    let plan = OnboardKeyEdit::new(
        &metadata(&cases.baseline, 3),
        31,
        Layer::Normal,
        [[0, 4], [0, 6]],
        7,
        hash,
    )
    .unwrap();
    let mut replies = cases.baseline[..2].to_vec();
    alter_reply(&mut replies[1], 10, 0);
    let mut alias = replies.iter();
    let result = plan.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
        reply_for(alias.next().unwrap(), request)
    });
    assert_eq!(
        result,
        Err(ApplyError::BeforeKeyWrite(KeyError::AssignmentMismatch))
    );
    assert!(alias.next().is_none());
}

fn verify_refused_key_write(cases: &Capture, refused_slot: u8) {
    let hash = *metadata(&cases.normal.edited, 3).mapping_hash();
    let plan = OnboardKeyEdit::new(
        &metadata(&cases.refused_slot, refused_slot),
        31,
        Layer::Normal,
        [[0, 4], [0, 6]],
        7,
        hash,
    )
    .unwrap();
    let mut refused = cases
        .refused_slot
        .iter()
        .chain(std::iter::once(&cases.refused_write));
    let result = plan.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
        reply_for(refused.next().unwrap(), request)
    });
    assert_eq!(result, Err(ApplyError::KeyWriteRefused));
    assert!(refused.next().is_none());
}

#[test]
fn detects_metadata_drift_before_the_hash_write_and_key_drift_after_it() {
    let cases = capture(HUNTSMAN);
    let expected = metadata(&cases.normal.edited, 3);
    let plan = OnboardKeyEdit::new(
        &metadata(&cases.baseline, 3),
        31,
        Layer::Normal,
        [[0, 4], [0, 6]],
        7,
        *expected.mapping_hash(),
    )
    .unwrap();
    let mut owner_changed = cases.baseline[2..].to_vec();
    alter_reply(&mut owner_changed[1], 13 + 116 - 64, b'F');
    let mut drift = cases
        .baseline
        .iter()
        .chain(&cases.normal.edit_frames[..1])
        .chain(&cases.normal.edited[..2])
        .chain(&owner_changed);
    let result = plan.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
        reply_for(drift.next().unwrap(), request)
    });
    assert_eq!(
        result,
        Err(ApplyError::MetadataUnconfirmed(
            hash_write::ApplyError::BaselineChanged
        ))
    );
    assert!(drift.next().is_none());

    let mut complete: Vec<_> = exchanges(
        &cases.baseline,
        &cases.normal.edited,
        &cases.normal.edit_frames,
    )
    .cloned()
    .collect();
    alter_reply(complete.last_mut().unwrap(), 10, 0);
    let mut final_drift = complete.iter();
    let result = plan.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
        reply_for(final_drift.next().unwrap(), request)
    });
    assert_eq!(
        result,
        Err(ApplyError::FinalKeyUnconfirmed(
            KeyError::AssignmentMismatch
        ))
    );
    assert!(final_drift.next().is_none());
}
