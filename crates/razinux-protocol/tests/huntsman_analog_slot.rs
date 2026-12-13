#![cfg(feature = "huntsman-actuation-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    keyboard25::huntsman_actuation::{
        ResponseError, Setting,
        snapshot::{BatchError, SlotRead, SlotReadError},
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
    let mut frames = metadata_frames("baseline");
    let mut analog = include_str!("fixtures/huntsman-analog-slot-replay.hex").lines();
    while let Some(request) = analog.next() {
        frames.push((frame(request), frame(analog.next().unwrap())));
    }
    frames.extend(metadata_frames(last_metadata));
    frames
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
    let bad_reply = &mut frames[5].1;
    bad_reply[9] = 4;
    bad_reply[88] = bad_reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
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
