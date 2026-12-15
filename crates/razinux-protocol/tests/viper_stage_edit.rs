#![cfg(feature = "viper-dpi-write-lab")]

use razinux_protocol::{
    frame25::{Protocol25Encoder, decode_reply},
    naga_pro::{
        stages::{Error as StageError, Observation, decode_observation},
        viper_stage_edit::ViperStageEdit,
        wired_edit::{ApplyError, ExchangeError, PlanError},
    },
};
use std::collections::BTreeMap;

const READ_FIRMWARE: [u8; 2] = [0, 0x81];
const READ_MODE: [u8; 2] = [0, 0x84];
const READ_BANK: [u8; 2] = [4, 0x86];
const SET_BANK: [u8; 2] = [4, 6];
const ORIGINAL: [u16; 5] = [400, 800, 1600, 3200, 6400];
const EDITED: [u16; 5] = [400, 800, 1700, 3200, 6400];

type Step = ([u8; 2], Vec<u8>);

struct Capture(BTreeMap<String, String>);

impl Capture {
    fn new() -> Self {
        Self(serde_json::from_str(include_str!("fixtures/viper-mini-stage-edit.json")).unwrap())
    }

    fn report(&self, label: &str) -> Vec<u8> {
        self.0[label]
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    fn bank(&self, label: &str) -> Observation {
        let mut get: [u8; 90] = self.report("physical_request").try_into().unwrap();
        let reply = self.report(label);
        get[1] = reply[transaction_index(&reply)];
        decode_observation(decode_reply(&reply, &get).unwrap()).unwrap()
    }

    fn preflight(&self, baseline: &str) -> Vec<Step> {
        vec![
            (READ_FIRMWARE, success(READ_FIRMWARE, &[1, 3])),
            (READ_MODE, success(READ_MODE, &[0, 0])),
            (READ_BANK, self.report(baseline)),
        ]
    }

    fn transaction(&self, baseline: &str, readback: &str) -> Vec<Step> {
        let mut steps = self.preflight(baseline);
        steps.extend([
            (READ_MODE, success(READ_MODE, &[0, 0])),
            (SET_BANK, self.report("set_ack")),
            (READ_BANK, self.report(readback)),
            (READ_MODE, success(READ_MODE, &[0, 0])),
        ]);
        steps
    }
}

fn transaction_index(report: &[u8]) -> usize {
    match report.len() {
        90 => 1,
        91 => 2,
        size => panic!("Unexpected report length {size}"),
    }
}

fn success(command: [u8; 2], payload: &[u8]) -> Vec<u8> {
    let mut reply = vec![0; 90];
    reply[0] = 2;
    reply[5] = payload.len() as u8;
    reply[6..8].copy_from_slice(&command);
    reply[8..8 + payload.len()].copy_from_slice(payload);
    reply[88] = reply[2..88].iter().fold(0, |crc, byte| crc ^ byte);
    reply
}

fn replay(
    edit: &ViperStageEdit,
    steps: Vec<Step>,
    expected_set: Option<Vec<u8>>,
) -> Result<Observation, ApplyError<()>> {
    let mut steps = steps.into_iter();
    let mut sent_set = false;
    let result = edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
        let (command, mut reply) = steps.next().expect("unexpected extra USB exchange");
        assert_eq!(request[6..8], command);
        if command == SET_BANK {
            assert!(!sent_set);
            let mut expected = expected_set.clone().expect("unexpected setting write");
            expected[1] = request[1];
            assert_eq!(request.as_slice(), expected);
            sent_set = true;
        }
        let transaction = transaction_index(&reply);
        reply[transaction] = request[1];
        Ok(reply)
    });
    assert!(steps.next().is_none());
    assert_eq!(sent_set, expected_set.is_some());
    result
}

#[test]
fn measured_baseline_can_replay_edit_and_only_zero_z_restoration() {
    let capture = Capture::new();
    let measured = capture.bank("physical_reply");
    assert!(measured.stages.iter().all(|row| row.z == row.x));
    let edit = ViperStageEdit::new(measured.clone(), EDITED).unwrap();
    let edited = replay(
        &edit,
        capture.transaction("physical_reply", "edited-xy-zero-z_readback"),
        Some(capture.report("edited-xy-zero-z_set")),
    )
    .unwrap();
    assert_eq!(edited, capture.bank("edited-xy-zero-z_readback"));

    let restore = ViperStageEdit::new(edited, ORIGINAL).unwrap();
    let restored = replay(
        &restore,
        capture.transaction("edited-xy-zero-z_readback", "zero-z-restoration_readback"),
        Some(capture.report("zero-z-restoration_set")),
    )
    .unwrap();
    assert_eq!(restored, capture.bank("zero-z-restoration_readback"));
    assert_ne!(restored, measured);
    assert_eq!(
        replay(
            &restore,
            capture.transaction("edited-xy-zero-z_readback", "physical_reply"),
            Some(capture.report("zero-z-restoration_set")),
        ),
        Err(ApplyError::Unconfirmed(ExchangeError::StageBank(
            StageError::ReadbackMismatch
        )))
    );
}

#[test]
fn complete_readback_is_required_after_acknowledgement() {
    let capture = Capture::new();
    let edit = ViperStageEdit::new(capture.bank("physical_reply"), EDITED).unwrap();
    for result in [
        "unchanged-xy_readback",
        "edited-xy-coupled-z_readback",
        "accepted-wrong-selection_readback",
        "accepted-missing-final-row_readback",
        "wrong-stage-id_readback",
    ] {
        assert_eq!(
            replay(
                &edit,
                capture.transaction("physical_reply", result),
                Some(capture.report("edited-xy-zero-z_set")),
            ),
            Err(ApplyError::Unconfirmed(ExchangeError::StageBank(
                StageError::ReadbackMismatch
            ))),
            "{result}"
        );
    }
}

#[test]
fn stale_z_values_and_wrong_firmware_stop_before_set() {
    let capture = Capture::new();
    let edit = ViperStageEdit::new(capture.bank("physical_reply"), EDITED).unwrap();
    assert_eq!(
        replay(
            &edit,
            capture.preflight("zero-z-restoration_readback"),
            None
        ),
        Err(ApplyError::BaselineChanged)
    );
    assert_eq!(
        replay(
            &edit,
            vec![(READ_FIRMWARE, success(READ_FIRMWARE, &[1, 4]))],
            None,
        ),
        Err(ApplyError::BeforeWrite(
            ExchangeError::UnexpectedDeviceState
        ))
    );
}

#[test]
fn edit_enforces_viper_ranges_and_baseline_shape() {
    let capture = Capture::new();
    let mut baseline = capture.bank("physical_reply");
    assert_eq!(
        ViperStageEdit::new(baseline.clone(), ORIGINAL),
        Err(PlanError::Unchanged)
    );
    assert_eq!(
        ViperStageEdit::new(baseline.clone(), [400, 800, 1650, 3200, 6400]),
        Err(PlanError::StageBank(StageError::DpiValue(1650)))
    );
    baseline.stages[0].y = 500;
    assert_eq!(
        ViperStageEdit::new(baseline, EDITED),
        Err(PlanError::UnsupportedBank)
    );
}

#[test]
fn raw_restore_sends_and_verifies_original_rank_ids_and_axes() {
    let capture = Capture::new();
    let original = capture.bank("physical_reply");
    let edited = capture.bank("edited-xy-zero-z_readback");
    let restore = ViperStageEdit::restore(edited, &original).unwrap();
    assert_eq!(
        replay(
            &restore,
            capture.transaction("edited-xy-zero-z_readback", "physical_reply"),
            Some(capture.report("raw_restore_set")),
        ),
        Ok(original)
    );
    for result in [
        "direct-restore-zero-reply_readback",
        "direct-restore-wrong-rank_readback",
        "direct-restore-missing-row_readback",
        "direct-restore-wrong-id_readback",
    ] {
        assert_eq!(
            replay(
                &restore,
                capture.transaction("edited-xy-zero-z_readback", result),
                Some(capture.report("raw_restore_set")),
            ),
            Err(ApplyError::Unconfirmed(ExchangeError::StageBank(
                StageError::ReadbackMismatch
            ))),
            "{result}"
        );
    }
    assert_eq!(
        replay(&restore, capture.preflight("physical_reply"), None),
        Err(ApplyError::BaselineChanged)
    );
}

#[test]
fn raw_restore_refuses_unmeasured_axes_and_an_unchanged_bank() {
    let capture = Capture::new();
    let original = capture.bank("physical_reply");
    let mut invalid = original.clone();
    invalid.stages[0].z = 17;
    assert_eq!(
        ViperStageEdit::restore(capture.bank("edited-xy-zero-z_readback"), &invalid),
        Err(PlanError::UnsupportedBank)
    );
    let mut same = original.clone();
    same.padding_bytes = 0;
    assert_eq!(
        ViperStageEdit::restore(same, &original),
        Err(PlanError::Unchanged)
    );
}
