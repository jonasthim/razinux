#![cfg(feature = "keyboard-onboard-key-write-lab")]

use razinux_protocol::{
    frame25::{Protocol25Encoder, decode_reply},
    keyboard25::onboard_edit::{
        ApplyError, KeyError, Layer, OnboardKeyEdit,
        batch::{BatchPlanError, OnboardKeyBatch, SlotFailure, SlotOutcome},
    },
    profiles25::{ProfileMetadata, ProfileRead},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Capture {
    product: u16,
    refused: u8,
    slots: Vec<SlotCapture>,
}

#[derive(Deserialize)]
struct SlotCapture {
    slot: u8,
    baseline: Baseline,
    normal: Readback,
    alternate: Readback,
}

#[derive(Deserialize)]
struct Baseline {
    keys: [[u8; 2]; 2],
    metadata: String,
}

#[derive(Deserialize)]
struct Readback {
    keys: [[u8; 2]; 2],
    hash: String,
}

fn captures() -> Vec<Capture> {
    serde_json::from_str(include_str!("fixtures/keyboard-onboard-slots.json")).unwrap()
}

fn record(hex: &str) -> [u8; 250] {
    assert_eq!(hex.len(), 500);
    std::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
}

fn checksum(body: &[u8]) -> u8 {
    body[2..88].iter().fold(0, |sum, byte| sum ^ byte)
}

fn finish(body: &mut [u8; 90]) -> [u8; 91] {
    body[88] = checksum(body);
    let mut reply = [0; 91];
    reply[1..].copy_from_slice(body);
    reply
}

fn prepare_body(request: &[u8; 90]) -> [u8; 90] {
    assert_eq!(request[88], checksum(request));
    let mut body = *request;
    body[0] = 2;
    body
}

fn offset(frame: &[u8; 90]) -> usize {
    let offset = usize::from(u16::from_be_bytes([frame[9], frame[10]]));
    assert!([0, 64, 128, 192].contains(&offset));
    offset
}

fn metadata_reply(body: &mut [u8; 90], metadata: &[u8; 250]) {
    let start = offset(body);
    let length = usize::from(body[5]) - 5;
    assert_eq!(length, 64.min(250 - start));
    body[11..13].copy_from_slice(&250_u16.to_be_bytes());
    body[13..13 + length].copy_from_slice(&metadata[start..start + length]);
}

impl SlotCapture {
    fn observed_baseline(&self) -> ProfileMetadata {
        let read = ProfileRead {
            slot: self.slot.try_into().unwrap(),
        };
        let mut encoder = Protocol25Encoder::default();
        let requests = read.fragments().map(|f| f.encode(&mut encoder).unwrap());
        let source = record(&self.baseline.metadata);
        let replies = requests.map(|request| {
            let mut body = prepare_body(&request);
            metadata_reply(&mut body, &source);
            finish(&mut body)
        });
        read.decode(std::array::from_fn(|i| {
            decode_reply(&replies[i], &requests[i]).unwrap()
        }))
        .unwrap()
    }
}

impl Capture {
    fn plans(&self, layer: Layer) -> Vec<OnboardKeyEdit> {
        self.slots
            .iter()
            .map(|slot| {
                let (new_usage, hash) = match layer {
                    Layer::Normal => (self.slots[0].normal.keys[0][1], &self.slots[0].normal.hash),
                    Layer::Hypershift => (slot.alternate.keys[1][1], &slot.alternate.hash),
                };
                OnboardKeyEdit::new(
                    &slot.observed_baseline(),
                    31,
                    layer,
                    slot.baseline.keys,
                    new_usage,
                    hash.as_bytes().try_into().unwrap(),
                )
                .unwrap()
            })
            .collect()
    }
}

struct SlotState {
    slot: u8,
    keys: [[u8; 2]; 2],
    metadata: [u8; 250],
}

#[derive(Clone, Copy)]
enum Fault {
    None,
    Refuse(u8),
    UnknownStatus(u8),
    WrongRefusalSlot(u8),
    MutateOnRefusal(u8),
    DisconnectOnWrite(u8),
    DriftOnLaterWrite { trigger: u8, victim: u8 },
}

#[derive(Debug, PartialEq, Eq)]
struct Disconnected;

struct Device {
    slots: Vec<SlotState>,
    requests: Vec<(u8, u8, u8)>,
    fault: Fault,
}

impl Device {
    fn new(capture: &Capture, fault: Fault) -> Self {
        Self {
            slots: capture
                .slots
                .iter()
                .map(|slot| SlotState {
                    slot: slot.slot,
                    keys: slot.baseline.keys,
                    metadata: record(&slot.baseline.metadata),
                })
                .collect(),
            requests: Vec::new(),
            fault,
        }
    }

    fn key_writes(&self) -> Vec<u8> {
        self.requests
            .iter()
            .filter_map(|&(group, command, slot)| (group == 2 && command == 13).then_some(slot))
            .collect()
    }

    fn metadata_writes(&self) -> Vec<u8> {
        self.requests
            .iter()
            .filter_map(|&(group, command, slot)| (group == 5 && command == 8).then_some(slot))
            .collect()
    }

    fn exchange(&mut self, request: &[u8; 90]) -> Result<[u8; 91], Disconnected> {
        let mut body = prepare_body(request);
        let [group, command, slot] = request[6..9].try_into().unwrap();
        self.requests.push((group, command, slot));
        let current = self
            .slots
            .iter_mut()
            .find(|state| state.slot == slot)
            .unwrap();
        match (group, command) {
            (2, 13 | 141) => {
                let mode = usize::from(request[10]);
                assert_eq!((request[5], request[9]), (10, 31));
                if command == 13 {
                    let keys = request[13..15].try_into().unwrap();
                    assert_eq!(&request[11..13], &[2, 2]);
                    match self.fault {
                        Fault::Refuse(target) if target == slot => body[0] = 3,
                        Fault::UnknownStatus(target) if target == slot => body[0] = 6,
                        Fault::WrongRefusalSlot(target) if target == slot => {
                            body[0] = 3;
                            body[8] = 3;
                        }
                        Fault::MutateOnRefusal(target) if target == slot => {
                            body[0] = 3;
                            current.keys[mode] = keys;
                        }
                        Fault::DisconnectOnWrite(target) if target == slot => {
                            return Err(Disconnected);
                        }
                        _ => current.keys[mode] = keys,
                    }
                }
                body[11..13].copy_from_slice(&[2, 2]);
                body[13..15].copy_from_slice(&current.keys[mode]);
            }
            (5, 136) => metadata_reply(&mut body, &current.metadata),
            (5, 8) => {
                let start = offset(request);
                let length = usize::from(request[5]) - 5;
                assert_eq!(length, 64.min(250 - start));
                assert_eq!(&request[11..13], &250_u16.to_be_bytes());
                current.metadata[start..start + length].copy_from_slice(&request[13..13 + length]);
                if let Fault::DriftOnLaterWrite { trigger, victim } = self.fault
                    && trigger == slot
                    && start == 192
                {
                    self.slots
                        .iter_mut()
                        .find(|state| state.slot == victim)
                        .unwrap()
                        .keys[0][1] = 4;
                }
            }
            _ => panic!("unexpected group {group} command {command}"),
        }
        Ok(finish(&mut body))
    }

    fn verify(&self, capture: &Capture, layer: Option<Layer>) {
        for (actual, expected) in self.slots.iter().zip(&capture.slots) {
            let mut metadata = record(&expected.baseline.metadata);
            let keys = match layer {
                Some(layer) => {
                    let state = match layer {
                        Layer::Normal => &expected.normal,
                        Layer::Hypershift => &expected.alternate,
                    };
                    metadata[244..].copy_from_slice(state.hash.as_bytes());
                    state.keys
                }
                None => expected.baseline.keys,
            };
            assert_eq!(actual.slot, expected.slot);
            assert_eq!(actual.keys, keys);
            assert_eq!(actual.metadata, metadata);
        }
    }

    fn apply(&mut self, edits: &[OnboardKeyEdit]) -> Vec<SlotOutcome<Disconnected>> {
        let result = OnboardKeyBatch::new(edits)
            .unwrap()
            .apply_with_transport(&mut Protocol25Encoder::default(), |request| {
                self.exchange(request)
            });
        assert!(result.final_readback_complete);
        result
            .slots
            .into_iter()
            .map(|result| result.outcome)
            .collect()
    }
}

#[test]
fn verifies_partial_normal_edits_and_complete_hypershift_edits_then_restores() {
    for capture in captures() {
        let refused = capture.refused;
        let mut device = Device::new(&capture, Fault::Refuse(refused));
        let edits = capture.plans(Layer::Normal);
        assert_eq!(
            device.apply(&edits),
            [
                SlotOutcome::Applied,
                SlotOutcome::RefusedUnchanged,
                SlotOutcome::Applied
            ],
            "{}",
            capture.product
        );
        assert_eq!(device.key_writes(), [3, refused, 1]);
        assert_eq!(device.metadata_writes(), [3, 3, 3, 3, 1, 1, 1, 1]);
        device.verify(&capture, Some(Layer::Normal));

        let restore = [edits[0].restore(), edits[2].restore()];
        device.fault = Fault::None;
        device.requests.clear();
        assert_eq!(
            device.apply(&restore),
            [SlotOutcome::Applied, SlotOutcome::Applied]
        );
        assert_eq!(device.key_writes(), [3, 1]);
        device.verify(&capture, None);

        let alternate = capture.plans(Layer::Hypershift);
        device.requests.clear();
        assert_eq!(
            device.apply(&alternate),
            [
                SlotOutcome::Applied,
                SlotOutcome::Applied,
                SlotOutcome::Applied
            ]
        );
        assert_eq!(device.key_writes(), [3, refused, 1]);
        device.verify(&capture, Some(Layer::Hypershift));
        let restore: Vec<_> = alternate.iter().map(OnboardKeyEdit::restore).collect();
        device.requests.clear();
        assert_eq!(
            device.apply(&restore),
            [
                SlotOutcome::Applied,
                SlotOutcome::Applied,
                SlotOutcome::Applied
            ]
        );
        assert_eq!(device.key_writes(), [3, refused, 1]);
        device.verify(&capture, None);
    }
}

#[test]
fn stops_before_later_slots_if_refusal_is_uncorrelated_or_state_is_uncertain() {
    let capture = captures().remove(0);
    let middle = capture.refused;
    let edits = capture.plans(Layer::Normal);
    let batch = OnboardKeyBatch::new(&edits).unwrap();
    let faults = [
        Fault::UnknownStatus(middle),
        Fault::WrongRefusalSlot(middle),
        Fault::MutateOnRefusal(middle),
        Fault::DisconnectOnWrite(middle),
    ];
    for fault in faults {
        let mut device = Device::new(&capture, fault);
        let result = batch.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
            device.exchange(request)
        });
        assert!(!result.final_readback_complete);
        assert_eq!(result.slots[0].outcome, SlotOutcome::Applied);
        assert_eq!(result.slots[1].slot.get(), middle);
        match fault {
            Fault::MutateOnRefusal(_) => assert!(matches!(
                result.slots[1].outcome,
                SlotOutcome::Unconfirmed(SlotFailure::RefusalReadback(ApplyError::BeforeKeyWrite(
                    KeyError::AssignmentMismatch
                )))
            )),
            _ => assert!(matches!(
                result.slots[1].outcome,
                SlotOutcome::Unconfirmed(SlotFailure::Apply(ApplyError::KeyWriteUnconfirmed(_)))
            )),
        }
        assert_eq!(result.slots[2].outcome, SlotOutcome::NotAttempted);
        assert_eq!(device.key_writes(), [3, middle]);
        assert_eq!(device.metadata_writes(), [3, 3, 3, 3]);
    }
}

#[test]
fn final_readback_checks_for_state_changes_in_an_earlier_slot() {
    let capture = captures().remove(0);
    let edits = capture.plans(Layer::Normal);
    let mut device = Device::new(
        &capture,
        Fault::DriftOnLaterWrite {
            trigger: 1,
            victim: 3,
        },
    );
    let result = OnboardKeyBatch::new(&edits)
        .unwrap()
        .apply_with_transport(&mut Protocol25Encoder::default(), |request| {
            device.exchange(request)
        });
    assert!(!result.final_readback_complete);
    assert_eq!(device.key_writes(), [3, capture.refused, 1]);
    assert!(matches!(
        result.slots[0].outcome,
        SlotOutcome::Unconfirmed(SlotFailure::FinalReadback(ApplyError::BeforeKeyWrite(
            KeyError::AssignmentMismatch
        )))
    ));
}

#[test]
fn rejects_empty_duplicate_and_mixed_layer_batches() {
    let capture = captures().remove(0);
    assert!(matches!(
        OnboardKeyBatch::new(&[]),
        Err(BatchPlanError::Empty)
    ));
    let mut duplicate = capture.plans(Layer::Normal);
    duplicate.push(capture.plans(Layer::Normal).remove(0));
    assert!(
        matches!(OnboardKeyBatch::new(&duplicate), Err(BatchPlanError::DuplicateSlot(slot)) if slot.get() == 3)
    );
    let edits = [
        duplicate.remove(0),
        capture.plans(Layer::Hypershift).remove(1),
    ];
    assert!(
        matches!(OnboardKeyBatch::new(&edits), Err(BatchPlanError::KeyOrLayerMismatch(slot)) if slot.get() == capture.refused)
    );
}
