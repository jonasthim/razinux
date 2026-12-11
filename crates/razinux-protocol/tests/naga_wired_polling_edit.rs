#![cfg(feature = "naga-polling-write-lab")]

//! Physical getter replies and an offline vendor SET request, with synthetic
//! edits and failures. The exchange closure owns no hardware.
use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError},
    naga_pro::{
        Error,
        PollingRate::{self, Hz500, Hz1000},
        wired_edit::{ApplyError, ExchangeError},
        wired_polling_edit::WiredPollingEdit,
    },
    protocol25::CommandStatus,
};

const FIRMWARE: [u8; 2] = [0, 0x81];
const MODE: [u8; 2] = [0, 0x84];
const ACTIVE: [u8; 2] = [5, 0x84];
const GET: [u8; 2] = [0, 0x8e];
const SET: [u8; 2] = [0, 0x0e];
const PREFLIGHT: [[u8; 2]; 6] = [FIRMWARE, MODE, ACTIVE, GET, MODE, ACTIVE];
const EDIT: [[u8; 2]; 10] = [
    FIRMWARE, MODE, ACTIVE, GET, MODE, ACTIVE, SET, MODE, ACTIVE, GET,
];
const TRANSACTION: [[u8; 2]; 12] = [
    FIRMWARE, MODE, ACTIVE, GET, MODE, ACTIVE, SET, MODE, ACTIVE, GET, MODE, ACTIVE,
];

type ResultRate = Result<PollingRate, ApplyError<&'static str>>;

fn fixture() -> std::collections::BTreeMap<String, String> {
    serde_json::from_str(include_str!("fixtures/naga-wired-polling-edit.json")).unwrap()
}

fn bytes(label: &str) -> Vec<u8> {
    fixture()[label]
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn reply(frame: &[u8; 90], data: &[u8], status: u8) -> Vec<u8> {
    let mut raw = vec![0; 90];
    raw[0] = status;
    raw[1] = frame[1];
    raw[5] = data.len() as u8;
    raw[6..8].copy_from_slice(&frame[6..8]);
    raw[8..8 + data.len()].copy_from_slice(data);
    raw[88] = raw[2..88].iter().fold(0, |sum, byte| sum ^ byte);
    raw
}

fn captured(frame: &[u8; 90], label: &str) -> Vec<u8> {
    let mut raw = bytes(label);
    // Rewrite the transaction byte for this transport sequence only.
    // Byte 1 of the body is outside the checksum.
    raw[2] = frame[1];
    raw
}

fn run(
    edit: &WiredPollingEdit,
    sequence: &[[u8; 2]],
    mut exchange: impl FnMut(usize, &[u8; 90]) -> Result<Vec<u8>, &'static str>,
) -> (ResultRate, Vec<[u8; 90]>) {
    let mut encoder = Protocol25Encoder::default();
    let mut requests = Vec::new();
    let result = edit.apply_with_transport(&mut encoder, |frame| {
        let index = requests.len();
        assert_eq!(frame[6..8], sequence[index]);
        assert_eq!(usize::from(frame[1]), index);
        requests.push(*frame);
        exchange(index, frame)
    });
    assert_eq!(requests.len(), sequence.len());
    (result, requests)
}

fn accepted(frame: &[u8; 90], period: u8) -> Vec<u8> {
    match ([frame[6], frame[7]], period) {
        (FIRMWARE, _) => captured(frame, "firmware"),
        (MODE, _) => captured(frame, "mode"),
        (ACTIVE, _) => captured(frame, "active_profile"),
        (GET, 2) => captured(frame, "profile_one_rate"),
        (GET, period) => reply(frame, &[1, period], 2),
        (SET, _) => reply(frame, &[1, frame[9]], 2),
        _ => panic!("unexpected lab request"),
    }
}

#[test]
fn confirms_each_edit_and_restoration_with_fresh_readback() {
    let edit = WiredPollingEdit::new(Hz500, Hz1000).unwrap();
    let (result, requests) = run(&edit, &TRANSACTION, |index, frame| {
        Ok(accepted(frame, if index < 6 { 2 } else { 1 }))
    });
    let readback = result.unwrap();
    assert_eq!(readback, Hz1000);
    let mut expected = bytes("vendor_set_1000");
    expected[1] = 6;
    assert_eq!(requests[6].as_slice(), expected);
    let mut expected_get = bytes("profile_one_get");
    expected_get[1] = 3;
    assert_eq!(requests[3].as_slice(), expected_get);

    let restore = WiredPollingEdit::new(readback, Hz500).unwrap();
    let (restored, requests) = run(&restore, &TRANSACTION, |index, frame| {
        Ok(accepted(frame, if index < 6 { 1 } else { 2 }))
    });
    assert_eq!(restored, Ok(Hz500));
    assert_eq!(requests[6][5..10], [2, 0, SET[1], 1, 2]);
}

#[test]
fn unchanged_or_stale_draft_cannot_write() {
    assert!(WiredPollingEdit::new(Hz500, Hz500).is_none());
    let edit = WiredPollingEdit::new(Hz500, Hz1000).unwrap();
    let (result, _) = run(&edit, &PREFLIGHT, |_, frame| Ok(accepted(frame, 1)));
    assert_eq!(result, Err(ApplyError::BaselineChanged));
}

#[test]
fn checks_firmware_mode_and_active_profile_before_setting() {
    let edit = WiredPollingEdit::new(Hz500, Hz1000).unwrap();
    for (index, wrong) in [
        (0, &[2, 2][..]),
        (1, &[0, 1]),
        (2, &[2]),
        (4, &[3, 0]),
        (5, &[2]),
    ] {
        let (result, _) = run(&edit, &PREFLIGHT[..=index], |at, frame| {
            Ok(if at == index {
                reply(frame, wrong, 2)
            } else {
                accepted(frame, 2)
            })
        });
        assert_eq!(
            result,
            Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState
            ))
        );
    }
}

#[test]
fn classifies_ambiguous_or_rejected_writes_as_unconfirmed_without_retrying() {
    let edit = WiredPollingEdit::new(Hz500, Hz1000).unwrap();
    for (ack, expected) in [
        (None, ExchangeError::Transport("disconnect")),
        (Some(3), ExchangeError::Rejected(CommandStatus::Failed)),
    ] {
        let (result, _) = run(&edit, &EDIT[..7], |index, frame| {
            if index != 6 {
                Ok(accepted(frame, 2))
            } else {
                ack.map(|status| reply(frame, &[], status))
                    .ok_or("disconnect")
            }
        });
        assert_eq!(result, Err(ApplyError::Unconfirmed(expected)));
    }
    let (result, _) = run(&edit, &EDIT[..7], |index, frame| {
        let mut raw = accepted(frame, 2);
        if index == 6 {
            raw[1] += 1;
        }
        Ok(raw)
    });
    assert_eq!(
        result,
        Err(ApplyError::Unconfirmed(ExchangeError::Reply(
            ReplyError::Correlation
        )))
    );
}

#[test]
fn a_successful_ack_requires_the_requested_rate_in_the_original_context() {
    let edit = WiredPollingEdit::new(Hz500, Hz1000).unwrap();
    let (result, _) = run(&edit, &TRANSACTION, |_, frame| Ok(accepted(frame, 2)));
    assert_eq!(
        result,
        Err(ApplyError::Unconfirmed(
            ExchangeError::UnexpectedDeviceState
        ))
    );

    for (data, error) in [
        ([2, 1], Error::SelectorMismatch),
        ([1, 0xfe], Error::PollingPeriod(0xfe)),
    ] {
        let (result, _) = run(&edit, &EDIT, |index, frame| {
            Ok(if index == 9 {
                reply(frame, &data, 2)
            } else {
                accepted(frame, 2)
            })
        });
        assert_eq!(
            result,
            Err(ApplyError::Unconfirmed(ExchangeError::Command(error)))
        );
    }

    for index in [8, 11] {
        assert_eq!(TRANSACTION[index], ACTIVE);
        let (result, _) = run(&edit, &TRANSACTION[..=index], |at, frame| {
            Ok(if at == index {
                reply(frame, &[2], 2)
            } else {
                accepted(frame, if at < 6 { 2 } else { 1 })
            })
        });
        assert_eq!(
            result,
            Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState
            ))
        );
    }
}
