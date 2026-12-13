#![cfg(feature = "keyboard-onboard-key-write-lab")]

use md5::{Digest, Md5};
use razinux_protocol::{
    frame25::Protocol25Encoder,
    keyboard25::onboard_edit::{
        Layer,
        snapshot::{ReadStrategy, SlotRead, SlotReadError},
    },
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Capture {
    product: u16,
    slot: u8,
    buttons: Vec<u8>,
    ignored_normal: Vec<u8>,
    ignored_hypershift: Vec<u8>,
    requests: usize,
    assignment_rows: usize,
    request_md5: String,
    reply_md5: String,
}

fn captures() -> Vec<Capture> {
    serde_json::from_str(include_str!("fixtures/keyboard-slot-collectors.json")).unwrap()
}

impl Capture {
    fn plan(&self) -> SlotRead<'_> {
        SlotRead {
            slot: self.slot.try_into().unwrap(),
            strategy: match self.product {
                647 => ReadStrategy::Single,
                678 => ReadStrategy::Batch,
                product => panic!("unexpected fixture product {product}"),
            },
            button_ids: &self.buttons,
            ignored_normal: &self.ignored_normal,
            ignored_hypershift: &self.ignored_hypershift,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FixtureChange {
    None,
    AliasFirstLayer,
    DuplicateFirstRow,
    ShortFirstBatch,
    ShortSingleBody,
    ReorderBatches,
    MetadataChanged,
}

struct Wire {
    request_hash: Md5,
    reply_hash: Md5,
    metadata_reads: usize,
    assignment_reads: usize,
    change: FixtureChange,
}

impl Wire {
    fn new(change: FixtureChange) -> Self {
        Self {
            request_hash: Md5::new(),
            reply_hash: Md5::new(),
            metadata_reads: 0,
            assignment_reads: 0,
            change,
        }
    }

    fn exchange(&mut self, request: &[u8; 90]) -> Result<[u8; 91], ()> {
        assert_eq!(request[88], checksum(request));
        let mut reply = *request;
        reply[0] = 2;
        match (request[6], request[7]) {
            (5, 136) => {
                self.metadata_reads += 1;
                let offset = usize::from(u16::from_be_bytes([request[9], request[10]]));
                reply[12] = 250;
                if self.change == FixtureChange::MetadataChanged && self.metadata_reads == 8 {
                    assert_eq!(offset, 192);
                    reply[13] = b'X';
                }
            }
            (2, 141 | 158) => {
                self.assignment_reads += 1;
                let count = if request[7] == 141 {
                    assert_eq!(request[5], 10);
                    1
                } else {
                    (usize::from(request[5]) - 1) / 9
                };
                let mut rows: Vec<_> = (0..count)
                    .map(|index| {
                        let offset = 9 + index * 9;
                        let key = request[offset];
                        let layer = request[offset + 1];
                        let usage = if (key, layer) == (31, 1) { 6 } else { 4 };
                        [key, layer, 2, 2, 0, usage, 0, 0, 0]
                    })
                    .collect();
                match self.change {
                    FixtureChange::AliasFirstLayer if self.assignment_reads == 1 => {
                        rows[0][1] = 1;
                    }
                    FixtureChange::DuplicateFirstRow if self.assignment_reads == 1 => {
                        rows[1] = rows[0];
                    }
                    FixtureChange::ShortFirstBatch if self.assignment_reads == 1 => {
                        rows.pop();
                    }
                    FixtureChange::ReorderBatches => rows.reverse(),
                    _ => {}
                }
                set_rows(&mut reply, &rows);
                if self.change == FixtureChange::ShortSingleBody && self.assignment_reads == 1 {
                    reply[5] -= 1;
                }
                let mut normalized = *request;
                normalized[1] = 0;
                self.request_hash.update(normalized);
            }
            _ => panic!("unexpected command, snapshot collection must be read-only"),
        }
        reply[88] = checksum(&reply);
        if request[6] == 2 {
            let mut normalized = reply;
            normalized[1] = 0;
            self.reply_hash.update(normalized);
        }
        let mut framed = [0; 91];
        framed[1..].copy_from_slice(&reply);
        Ok(framed)
    }
}

fn checksum(body: &[u8; 90]) -> u8 {
    body[2..88].iter().fold(0, |sum, byte| sum ^ byte)
}

fn set_rows(reply: &mut [u8; 90], rows: &[[u8; 9]]) {
    reply[5] = (1 + 9 * rows.len()).try_into().unwrap();
    reply[9..88].fill(0);
    for (index, row) in rows.iter().enumerate() {
        let start = 9 + index * 9;
        reply[start..start + 9].copy_from_slice(row);
    }
}

#[test]
fn collects_both_stock_layouts_and_matches_the_reference_assignment_frames() {
    for capture in captures() {
        let mut wire = Wire::new(FixtureChange::None);
        let snapshot = capture
            .plan()
            .read_with_transport(&mut Protocol25Encoder::default(), |request| {
                wire.exchange(request)
            })
            .unwrap();
        assert_eq!(snapshot.metadata.as_bytes(), &[0; 250]);
        assert_eq!(wire.metadata_reads, 8);
        assert_eq!(wire.assignment_reads, capture.requests);
        assert_eq!(snapshot.assignments.len(), capture.assignment_rows);
        assert_eq!(
            format!("{:x}", wire.request_hash.finalize()),
            capture.request_md5
        );
        assert_eq!(
            format!("{:x}", wire.reply_hash.finalize()),
            capture.reply_md5
        );
        let expected = [
            (Layer::Normal, capture.ignored_normal),
            (Layer::Hypershift, capture.ignored_hypershift),
        ]
        .into_iter()
        .flat_map(|(layer, ignored)| {
            capture
                .buttons
                .iter()
                .filter(move |id| !ignored.contains(id))
                .map(move |id| (layer, *id))
        });
        assert!(
            snapshot
                .assignments
                .iter()
                .map(|row| (row.layer, row.key_id))
                .eq(expected)
        );
    }
}

#[test]
fn rejects_aliases_and_incomplete_batches() {
    for capture in captures() {
        let mut changes = vec![FixtureChange::AliasFirstLayer];
        if capture.product == 678 {
            changes.extend([
                FixtureChange::DuplicateFirstRow,
                FixtureChange::ShortFirstBatch,
            ]);
        } else {
            changes.push(FixtureChange::ShortSingleBody);
        }
        for change in changes {
            let mut wire = Wire::new(change);
            let result = capture
                .plan()
                .read_with_transport(&mut Protocol25Encoder::default(), |request| {
                    wire.exchange(request)
                });
            assert_eq!(result, Err(SlotReadError::UnexpectedSelectors));
            assert_eq!(wire.assignment_reads, 1);
            assert_eq!(wire.metadata_reads, 4);
        }
    }
}

#[test]
fn reorders_matching_rows_but_rejects_a_changed_profile_record() {
    let capture = captures().remove(1);
    let read = |change| {
        let mut wire = Wire::new(change);
        capture
            .plan()
            .read_with_transport(&mut Protocol25Encoder::default(), |request| {
                wire.exchange(request)
            })
    };
    assert_eq!(
        read(FixtureChange::None),
        read(FixtureChange::ReorderBatches)
    );
    assert_eq!(
        read(FixtureChange::MetadataChanged),
        Err(SlotReadError::MetadataChanged)
    );
}
