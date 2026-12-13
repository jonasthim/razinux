#![cfg(feature = "keyboard-onboard-key-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    keyboard25::onboard_edit::{
        Layer, ObservedMappingError,
        snapshot::{
            ReadStrategy, SlotEditError, SlotRead, SlotSnapshot,
            mapping::{MappingLayout, SnapshotMappingError},
        },
    },
    profiles25::mapping_hash::compute,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
struct Capture {
    product: u16,
    button_ids: Vec<u8>,
    ignored_normal: Vec<u8>,
    ignored_hypershift: Vec<u8>,
    layout: MappingLayout,
    examples: Vec<Example>,
    hash: String,
    edited_hash: String,
}

#[derive(Debug, Deserialize)]
struct Example {
    id: u8,
    raw: [u8; 7],
    projected: Value,
}

fn captures() -> Vec<Capture> {
    serde_json::from_str(include_str!("fixtures/keyboard-slot-mappings.json")).unwrap()
}

impl Capture {
    fn read_plan(&self) -> SlotRead<'_> {
        SlotRead {
            slot: 3.try_into().unwrap(),
            strategy: match self.product {
                647 => ReadStrategy::Single,
                678 => ReadStrategy::Batch,
                product => panic!("unexpected fixture product {product}"),
            },
            button_ids: &self.button_ids,
            ignored_normal: &self.ignored_normal,
            ignored_hypershift: &self.ignored_hypershift,
        }
    }

    fn snapshot(&self) -> SlotSnapshot {
        self.read_plan()
            .read_with_transport(&mut Protocol25Encoder::default(), |frame| {
                Ok::<_, ()>(self.reply(frame))
            })
            .unwrap()
    }

    fn reply(&self, request: &[u8; 90]) -> [u8; 91] {
        let mut reply = *request;
        reply[0] = 2;
        match (request[6], request[7]) {
            (5, 136) => {
                let offset = usize::from(u16::from_be_bytes([request[9], request[10]]));
                reply[12] = 250;
                if offset == 192 {
                    reply[65..71].copy_from_slice(self.hash.as_bytes());
                }
            }
            (2, 141 | 158) => {
                let count = (usize::from(request[5]) - 1) / 9;
                for index in 0..count {
                    let offset = 9 + index * 9;
                    let key = request[offset];
                    let layer = request[offset + 1];
                    let usage = if (key, layer) == (31, 1) { 6 } else { 4 };
                    let encoded = self
                        .examples
                        .iter()
                        .find(|row| row.id == key && layer == 0)
                        .map_or([2, 2, 0, usage, 0, 0, 0], |row| row.raw);
                    reply[offset + 2..offset + 9].copy_from_slice(&encoded);
                }
            }
            _ => panic!("the slot collector must send reads only"),
        }
        reply[88] = reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
        let mut framed = [0; 91];
        framed[1..].copy_from_slice(&reply);
        framed
    }
}

#[test]
fn raw_mixed_slots_match_both_engine_hashes_before_and_after_a_plain_key_change() {
    for capture in captures() {
        let mut snapshot = capture.snapshot();
        let mapping = snapshot.mapping_json(&capture.layout).unwrap();
        let document: Value = serde_json::from_str(&mapping).unwrap();
        for example in &capture.examples {
            assert_eq!(
                document[example.id.to_string()]["NormalMode"]["mapping"],
                example.projected
            );
        }
        assert_eq!(
            compute(&snapshot.button_ids, &mapping).unwrap(),
            capture.hash.as_bytes(),
            "product {}",
            capture.product
        );
        assert!(
            snapshot
                .prepare_plain_key_edit(&capture.layout, 31, Layer::Normal, 7)
                .is_ok()
        );
        assert!(matches!(
            snapshot.prepare_plain_key_edit(&capture.layout, 31, Layer::Normal, 255),
            Err(SnapshotMappingError::UnsupportedTarget(255))
        ));

        let edited = snapshot
            .assignments
            .iter_mut()
            .find(|row| row.key_id == 31 && row.layer == Layer::Normal)
            .unwrap();
        edited.data[1] = 7;
        let mapping = snapshot.mapping_json(&capture.layout).unwrap();
        assert_eq!(
            compute(&snapshot.button_ids, &mapping).unwrap(),
            capture.edited_hash.as_bytes(),
            "product {}",
            capture.product
        );
        assert!(matches!(
            snapshot.prepare_plain_key_edit(&capture.layout, 31, Layer::Normal, 4),
            Err(SnapshotMappingError::Edit(
                ObservedMappingError::BaselineHashMismatch
            ))
        ));
    }
}

#[test]
fn refuses_a_plain_key_edit_when_another_slot_row_cannot_be_decoded() {
    let capture = captures().remove(0);
    let mut snapshot = capture.snapshot();
    let row = snapshot
        .assignments
        .iter_mut()
        .find(|row| row.key_id != 31)
        .unwrap();
    row.function_id = 15;
    assert!(matches!(
        snapshot.prepare_plain_key_edit(&capture.layout, 31, Layer::Normal, 7),
        Err(SnapshotMappingError::Unsupported {
            function_id: 15,
            ..
        })
    ));
}

#[test]
fn staged_edit_rejects_an_unrelated_change_even_when_metadata_is_unchanged() {
    for capture in captures() {
        let snapshot = capture.snapshot();
        let unrelated = snapshot
            .assignments
            .iter()
            .find(|row| row.layer == Layer::Hypershift && row.key_id != 31)
            .unwrap()
            .key_id;
        let edit = snapshot
            .stage_plain_key_edit(&capture.layout, 31, Layer::Normal, 7)
            .unwrap();
        let mut plan = capture.read_plan();
        let mut encoder = Protocol25Encoder::default();
        plan.slot = 4.try_into().unwrap();
        assert!(matches!(
            edit.apply_with_transport::<()>(&plan, &mut encoder, |_| {
                panic!("wrong-slot Apply must send no reports")
            }),
            Err(SlotEditError::WrongSlot)
        ));
        plan.slot = 3.try_into().unwrap();

        let mut changed = 0;
        let outcome = edit.apply_with_transport(&plan, &mut encoder, |frame| {
            let mut reply = capture.reply(frame);
            if matches!(frame[7], 141 | 158) {
                let count = (usize::from(frame[5]) - 1) / 9;
                for row in reply[10..10 + count * 9].chunks_exact_mut(9) {
                    if row[..2] == [unrelated, 1] {
                        row[5] = 8;
                        changed += 1;
                    }
                }
                reply[89] = reply[3..89].iter().fold(0, |sum, byte| sum ^ byte);
            }
            Ok::<_, ()>(reply)
        });
        assert_eq!(changed, 1);
        assert!(matches!(outcome, Err(SlotEditError::StaleBaseline)));
    }
}
