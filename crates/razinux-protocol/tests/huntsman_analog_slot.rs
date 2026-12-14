#![cfg(feature = "huntsman-actuation-lab")]

#[path = "support/huntsman_adjustment_mode.rs"]
mod adjustment_mode;
#[path = "support/keyboard_profile_selection.rs"]
mod profile_selection;
#[path = "support/huntsman_snap_tap.rs"]
mod snap_tap;

use razinux_protocol::{
    frame25::Protocol25Encoder,
    keyboard25::huntsman_actuation::{
        Actuation, RapidTrigger, ResponseError, Setting,
        edit::{ApplyError, StageError, StagedEdit, Unconfirmed},
        snapshot::{BatchError, SlotRead, SlotReadError, SlotSnapshot},
    },
};
use serde::Deserialize;

#[derive(Deserialize)]
struct MetadataCapture {
    family: String,
    phase: String,
    slot: u8,
    pairs: Vec<ProfileExchange>,
}

#[derive(Deserialize)]
struct ProfileExchange {
    request: String,
    reply: String,
}

type WirePair = ([u8; 90], [u8; 90]);

fn frame(hex: &str) -> [u8; 90] {
    assert_eq!(hex.len(), 180);
    std::array::from_fn(|index| u8::from_str_radix(&hex[2 * index..2 * index + 2], 16).unwrap())
}

fn metadata_frames(phase: &str) -> Vec<WirePair> {
    let captures: Vec<MetadataCapture> =
        serde_json::from_str(include_str!("fixtures/onboard-profile-metadata.json")).unwrap();
    captures
        .into_iter()
        .find(|row| row.family == "huntsman" && row.slot == 3 && row.phase == phase)
        .unwrap()
        .pairs
        .iter()
        .map(|pair| (frame(&pair.request), frame(&pair.reply)))
        .collect()
}

fn wire_frames(last_metadata: &str) -> Vec<WirePair> {
    with_metadata(
        &analog_frames(include_str!("fixtures/huntsman-analog-slot-replay.hex")),
        last_metadata,
    )
}

fn analog_frames(hex: &str) -> Vec<WirePair> {
    let lines: Vec<_> = hex.lines().collect();
    assert_eq!(lines.len() % 2, 0);
    lines
        .chunks_exact(2)
        .map(|pair| (frame(pair[0]), frame(pair[1])))
        .collect()
}

fn with_metadata(analog: &[WirePair], last_metadata: &str) -> Vec<WirePair> {
    metadata_frames("baseline")
        .into_iter()
        .chain(analog.iter().copied())
        .chain(metadata_frames(last_metadata))
        .collect()
}

fn exchange(pair: &WirePair, request: &[u8; 90]) -> [u8; 91] {
    // The Rust reader uses its own transaction IDs for the combined replay.
    assert_eq!(request[0], pair.0[0]);
    assert_eq!(request[2..], pair.0[2..]);
    let mut response = [0; 91];
    response[1..].copy_from_slice(&pair.1);
    response[2] = request[1];
    response
}

fn patch_reply(reply: &mut [u8; 90], index: usize, value: u8) {
    reply[index] = value;
    reply[88] = reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
}

#[test]
fn assembles_both_settings_across_maximum_and_partial_batches() {
    let selectors: Vec<_> = (1..=16).collect();
    let plan = SlotRead {
        slot: 3.try_into().unwrap(),
        selectors: &selectors,
    };
    let mut frames = wire_frames("baseline").into_iter();
    let snapshot = plan
        .read_with_transport(&mut Protocol25Encoder::default(), |request| {
            Ok::<_, ()>(exchange(&frames.next().unwrap(), request))
        })
        .unwrap();
    assert!(frames.next().is_none());
    assert_eq!(snapshot.metadata.name().unwrap(), "Fixture profile");
    assert_eq!(snapshot.metadata.slot(), plan.slot);
    assert_eq!(snapshot.rapid_trigger.len(), selectors.len());
    assert_eq!(snapshot.actuation.len(), selectors.len());
    for (selector, (rapid, actuation)) in selectors
        .into_iter()
        .zip(snapshot.rapid_trigger.into_iter().zip(snapshot.actuation))
    {
        assert_eq!(rapid.selector, selector);
        assert_eq!(rapid.enabled, selector % 2);
        assert_eq!(rapid.up_sensitivity, 0x1300 + u16::from(selector));
        assert_eq!(rapid.down_sensitivity, 0x1900 + u16::from(selector));
        assert_eq!(actuation.selector, selector);
        assert_eq!(actuation.actuation, 0x0c00 + u16::from(selector));
        assert_eq!(actuation.release, 0x0600 + u16::from(selector));
    }
}

#[test]
fn invalid_selector_lists_send_no_reports_even_across_batch_boundaries() {
    let slot = 3.try_into().unwrap();
    let mut encoder = Protocol25Encoder::default();
    let mut selectors: Vec<_> = (1..=16).collect();
    selectors.push(1);
    assert_eq!(
        SlotRead {
            slot,
            selectors: &selectors
        }
        .read_with_transport(&mut encoder, |_| {
            panic!("duplicate selector must fail before reading metadata")
        }),
        Err(SlotReadError::<()>::DuplicateSelector(1))
    );
    assert_eq!(
        SlotRead {
            slot,
            selectors: &[]
        }
        .read_with_transport(&mut encoder, |_| {
            panic!("empty selector list must fail before reading metadata")
        }),
        Err(SlotReadError::<()>::EmptySelectors)
    );
}

#[test]
fn changed_metadata_discards_all_collected_rows() {
    let selectors: Vec<_> = (1..=16).collect();
    let plan = SlotRead {
        slot: 3.try_into().unwrap(),
        selectors: &selectors,
    };
    let mut frames = wire_frames("edited").into_iter();
    assert_eq!(
        plan.read_with_transport(&mut Protocol25Encoder::default(), |request| {
            Ok::<_, ()>(exchange(&frames.next().unwrap(), request))
        }),
        Err(SlotReadError::MetadataChanged)
    );
    assert!(frames.next().is_none());
}

#[test]
fn wrong_slot_in_the_second_rapid_batch_stops_the_read() {
    let selectors: Vec<_> = (1..=16).collect();
    let plan = SlotRead {
        slot: 3.try_into().unwrap(),
        selectors: &selectors,
    };
    let mut frames = wire_frames("baseline");
    patch_reply(&mut frames[5].1, 9, 4);
    let mut frames = frames.into_iter();
    assert_eq!(
        plan.read_with_transport(&mut Protocol25Encoder::default(), |request| {
            Ok::<_, ()>(exchange(&frames.next().unwrap(), request))
        }),
        Err(SlotReadError::Batch {
            setting: Setting::RapidTrigger,
            batch_number: 2,
            error: BatchError::Response(ResponseError::UnexpectedContext {
                context: 0,
                slot: 4,
            }),
        })
    );
    assert_eq!(frames.len(), 6);
}

const ORIGINAL: Actuation = Actuation {
    selector: 16,
    actuation: 3088,
    release: 1552,
};
const EDITED: Actuation = Actuation {
    selector: 16,
    actuation: 32760,
    release: 31122,
};

fn edit_capture() -> [WirePair; 14] {
    analog_frames(include_str!("fixtures/huntsman-analog-edit-replay.hex"))
        .try_into()
        .unwrap()
}

fn baseline_for_edit(frames: &[WirePair]) -> SlotSnapshot {
    let selectors: Vec<_> = (1..=16).collect();
    let mut wire = with_metadata(frames, "baseline").into_iter();
    let slot = SlotRead {
        slot: 3.try_into().unwrap(),
        selectors: &selectors,
    }
    .read_with_transport(&mut Protocol25Encoder::default(), |request| {
        Ok::<_, ()>(exchange(&wire.next().unwrap(), request))
    })
    .unwrap();
    assert!(wire.next().is_none());
    slot
}

fn apply_wire(
    before: &[WirePair],
    writes: &[WirePair],
    after: &[WirePair],
) -> std::vec::IntoIter<WirePair> {
    let mut frames = with_metadata(before, "baseline");
    frames.extend_from_slice(writes);
    frames.extend(with_metadata(after, "baseline"));
    frames.into_iter()
}

#[test]
fn applies_and_restores_one_actuation_setting_with_complete_slot_readback() {
    let capture = edit_capture();
    let baseline = baseline_for_edit(&capture[..4]);
    assert_eq!(baseline.actuation[15], ORIGINAL);
    let edit = StagedEdit::new(baseline, EDITED).unwrap();
    let mut wire = apply_wire(&capture[..4], &capture[4..5], &capture[5..9]);
    let mut encoder = Protocol25Encoder::default();
    let actual = edit
        .apply_with_transport(&mut encoder, |request| {
            Ok::<_, ()>(exchange(&wire.next().unwrap(), request))
        })
        .unwrap();
    assert_eq!(actual.actuation[15], EDITED);
    assert!(wire.next().is_none());

    let restore = StagedEdit::new(actual, ORIGINAL).unwrap();
    let mut wire = apply_wire(&capture[5..9], &capture[9..10], &capture[10..]);
    let restored = restore
        .apply_with_transport(&mut encoder, |request| {
            Ok::<_, ()>(exchange(&wire.next().unwrap(), request))
        })
        .unwrap();
    assert_eq!(restored, baseline_for_edit(&capture[..4]));
    assert!(wire.next().is_none());
}

#[test]
fn an_acknowledged_set_with_stale_or_unrelated_changes_is_unconfirmed() {
    let capture = edit_capture();
    let edit = StagedEdit::new(baseline_for_edit(&capture[..4]), EDITED).unwrap();
    let mut changed_rapid: [WirePair; 4] = capture[5..9].try_into().unwrap();
    patch_reply(&mut changed_rapid[0].1, 11, 0);
    let mut changed_actuation: [WirePair; 4] = capture[5..9].try_into().unwrap();
    patch_reply(&mut changed_actuation[2].1, 12, 42);
    for readback in [&capture[..4], &changed_rapid, &changed_actuation] {
        let mut wire = apply_wire(&capture[..4], &capture[4..5], readback);
        assert_eq!(
            edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
                Ok::<_, ()>(exchange(&wire.next().unwrap(), request))
            }),
            Err(ApplyError::Unconfirmed(Unconfirmed::ReadbackMismatch))
        );
        assert!(wire.next().is_none());
    }
}

#[test]
fn stale_draft_stops_before_emitting_the_setter() {
    let capture = edit_capture();
    let edit = StagedEdit::new(baseline_for_edit(&capture[..4]), EDITED).unwrap();
    let mut wire = with_metadata(&capture[5..9], "baseline").into_iter();
    assert_eq!(
        edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
            Ok::<_, ()>(exchange(&wire.next().unwrap(), request))
        }),
        Err(ApplyError::BaselineChanged)
    );
    assert!(wire.next().is_none());
}

#[test]
fn a_setter_acknowledgement_for_another_slot_leaves_the_result_unconfirmed() {
    let capture = edit_capture();
    let edit = StagedEdit::new(baseline_for_edit(&capture[..4]), EDITED).unwrap();
    let mut setter = capture[4];
    patch_reply(&mut setter.1, 9, 4);
    let mut wire = with_metadata(&capture[..4], "baseline")
        .into_iter()
        .chain([setter]);
    assert_eq!(
        edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
            Ok::<_, ()>(exchange(&wire.next().unwrap(), request))
        }),
        Err(ApplyError::Unconfirmed(
            Unconfirmed::UnexpectedAcknowledgement
        ))
    );
    assert!(wire.next().is_none());
}

#[test]
fn stage_rejects_an_unchanged_or_inverted_threshold_pair() {
    let capture = edit_capture();
    assert_eq!(
        StagedEdit::new(baseline_for_edit(&capture[..4]), ORIGINAL).unwrap_err(),
        StageError::Unchanged
    );
    assert_eq!(
        StagedEdit::new(
            baseline_for_edit(&capture[..4]),
            Actuation {
                release: u16::MAX,
                ..EDITED
            },
        )
        .unwrap_err(),
        StageError::ReleaseAboveActuation
    );
}

const ORIGINAL_RAPID: RapidTrigger = RapidTrigger {
    selector: 16,
    enabled: 0,
    up_sensitivity: 1638,
    down_sensitivity: 3276,
};
const EDITED_RAPID: RapidTrigger = RapidTrigger {
    selector: 16,
    enabled: 1,
    up_sensitivity: 4914,
    down_sensitivity: 6552,
};

fn rapid_edit_capture() -> [WirePair; 20] {
    analog_frames(include_str!("fixtures/huntsman-rapid-edit-replay.hex"))
        .try_into()
        .unwrap()
}

#[test]
fn applies_and_restores_rapid_trigger_after_two_setters_for_each_change() {
    let capture = rapid_edit_capture();
    let baseline = baseline_for_edit(&capture[..4]);
    assert_eq!(baseline.rapid_trigger[15], ORIGINAL_RAPID);
    let edit = StagedEdit::new_rapid_trigger(baseline, EDITED_RAPID).unwrap();
    let mut wire = apply_wire(&capture[..4], &capture[4..6], &capture[6..10]);
    let mut encoder = Protocol25Encoder::default();
    let edited = edit
        .apply_with_transport(&mut encoder, |request| {
            Ok::<_, ()>(exchange(&wire.next().unwrap(), request))
        })
        .unwrap();
    assert_eq!(edited.rapid_trigger[15], EDITED_RAPID);
    assert!(wire.next().is_none());

    let restore = StagedEdit::new_rapid_trigger(edited, ORIGINAL_RAPID).unwrap();
    let mut wire = apply_wire(&capture[6..10], &capture[10..12], &capture[12..16]);
    let restored = restore
        .apply_with_transport(&mut encoder, |request| {
            Ok::<_, ()>(exchange(&wire.next().unwrap(), request))
        })
        .unwrap();
    assert_eq!(restored, baseline_for_edit(&capture[..4]));
    assert!(wire.next().is_none());
}

#[test]
fn rapid_trigger_readback_must_match_target_and_preserve_actuation() {
    let capture = rapid_edit_capture();
    let edit =
        StagedEdit::new_rapid_trigger(baseline_for_edit(&capture[..4]), EDITED_RAPID).unwrap();
    let mut changed_actuation: [WirePair; 4] = capture[6..10].try_into().unwrap();
    patch_reply(&mut changed_actuation[2].1, 12, 42);
    for readback in [&capture[16..20], &changed_actuation] {
        let mut wire = apply_wire(&capture[..4], &capture[4..6], readback);
        assert_eq!(
            edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
                Ok::<_, ()>(exchange(&wire.next().unwrap(), request))
            }),
            Err(ApplyError::Unconfirmed(Unconfirmed::ReadbackMismatch))
        );
        assert!(wire.next().is_none());
    }
}

#[test]
fn a_failed_rapid_trigger_acknowledgement_stops_the_write_sequence() {
    let capture = rapid_edit_capture();
    let edit =
        StagedEdit::new_rapid_trigger(baseline_for_edit(&capture[..4]), EDITED_RAPID).unwrap();
    for failing_set in 0..2 {
        let mut setters = capture[4..=4 + failing_set].to_vec();
        patch_reply(&mut setters[failing_set].1, 11, 0);
        let mut wire = with_metadata(&capture[..4], "baseline")
            .into_iter()
            .chain(setters);
        assert_eq!(
            edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
                Ok::<_, ()>(exchange(
                    &wire.next().expect("no further report after failed SET"),
                    request,
                ))
            }),
            Err(ApplyError::Unconfirmed(
                Unconfirmed::UnexpectedAcknowledgement
            ))
        );
        assert!(wire.next().is_none());
    }
}

#[test]
fn rapid_trigger_edits_reject_invalid_values_and_broadcast() {
    let capture = rapid_edit_capture();
    for (target, error) in [
        (
            RapidTrigger {
                enabled: 2,
                ..EDITED_RAPID
            },
            StageError::InvalidRapidTriggerEnable(2),
        ),
        (
            RapidTrigger {
                up_sensitivity: 1637,
                ..EDITED_RAPID
            },
            StageError::InvalidRapidTriggerSensitivity,
        ),
        (
            RapidTrigger {
                down_sensitivity: 16381,
                ..EDITED_RAPID
            },
            StageError::InvalidRapidTriggerSensitivity,
        ),
        (
            RapidTrigger {
                selector: 255,
                ..EDITED_RAPID
            },
            StageError::BroadcastSelector,
        ),
    ] {
        assert_eq!(
            StagedEdit::new_rapid_trigger(baseline_for_edit(&capture[..4]), target).unwrap_err(),
            error
        );
    }
}
