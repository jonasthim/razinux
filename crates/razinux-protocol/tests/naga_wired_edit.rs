//! Replays measured GETs plus synthetic SET acknowledgements/readback.
//! The exchange closure never opens a device.
use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError, decode_reply},
    naga_pro::{
        stages::{Error as StageError, Observation, decode_observation, encode_query},
        wired_edit::{ApplyError, ExchangeError, PlanError, WiredStageEdit},
    },
    protocol25::CommandStatus,
};
use std::collections::{BTreeMap, VecDeque};

const FIRMWARE: [u8; 2] = [0, 0x81];
const MODE: [u8; 2] = [0, 0x84];
const GET: [u8; 2] = [4, 0x86];
const SET: [u8; 2] = [4, 0x06];

type Case = ([u8; 2], Result<Vec<u8>, &'static str>);

struct Capture(BTreeMap<String, String>);

impl Capture {
    fn new() -> Self {
        Self(serde_json::from_str(include_str!("fixtures/naga-wired-stage-edit.json")).unwrap())
    }

    fn bytes(&self, label: &str) -> Vec<u8> {
        self.0[label]
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    fn reply(&self, label: &str, command: [u8; 2], transaction: u8) -> Case {
        let mut bytes = self.bytes(label);
        let prefix = match bytes.len() {
            90 => 0,
            91 => 1,
            _ => panic!("unexpected capture size"),
        };
        // The protocol checksum excludes transaction and status bytes.
        bytes[prefix + 1] = transaction;
        (command, Ok(bytes))
    }

    fn baseline(&self) -> Observation {
        let request: [u8; 90] = self.bytes("wired_get").try_into().unwrap();
        decode_observation(decode_reply(&self.bytes("wired_baseline_reply"), &request).unwrap())
            .unwrap()
    }

    fn preflight(&self) -> Vec<Case> {
        vec![
            self.reply("wired_firmware_reply", FIRMWARE, 2),
            self.reply("wired_mode_reply", MODE, 3),
            self.reply("wired_baseline_reply", GET, 4),
            self.reply("wired_mode_reply", MODE, 5),
        ]
    }
}

fn synthetic_reply(code: [u8; 2], transaction: u8, status: u8, payload: &[u8]) -> Case {
    let mut packet = vec![0u8; 90];
    packet[0] = status;
    packet[1] = transaction;
    packet[5] = payload.len() as u8;
    packet[6..8].copy_from_slice(&code);
    packet[8..8 + payload.len()].copy_from_slice(payload);
    packet[88] = packet[2..88].iter().fold(0, |sum, byte| sum ^ byte);
    (code, Ok(packet))
}

fn run(
    edit: &WiredStageEdit,
    replies: Vec<Case>,
) -> (Result<Observation, ApplyError<&'static str>>, Vec<[u8; 90]>) {
    let mut encoder = Protocol25Encoder::default();
    for _ in 0..2 {
        encode_query(&mut encoder).unwrap();
    }
    let mut replies = VecDeque::from(replies);
    let mut requests = Vec::new();
    let result = edit.apply_with_transport(&mut encoder, |frame| {
        let (expected, answer) = replies.pop_front().expect("unplanned HID exchange");
        assert_eq!(frame[6..8], expected);
        assert_eq!(frame[1], 2 + requests.len() as u8);
        requests.push(*frame);
        answer
    });
    assert!(replies.is_empty(), "planned exchange did not occur");
    (result, requests)
}

#[test]
fn edit_then_restore_preserves_full_observation_and_sends_one_set_each_time() {
    let capture = Capture::new();
    let baseline = capture.baseline();
    let edit = WiredStageEdit::new(&baseline, 1650).unwrap();
    let mut replies = capture.preflight();
    replies.extend([
        synthetic_reply(SET, 6, 2, &[]),
        capture.reply("synthetic_edited_reply", GET, 7),
        capture.reply("wired_mode_reply", MODE, 8),
    ]);
    let (result, requests) = run(&edit, replies);
    assert_eq!(requests[4].as_slice(), capture.bytes("middleware_set"));
    assert_eq!(requests[5].as_slice(), capture.bytes("wired_get"));
    let edited = result.unwrap();
    let mut expected = baseline.clone();
    expected.stages[2].x = 1650;
    expected.stages[2].y = 1650;
    assert_eq!(edited, expected);

    let restore = WiredStageEdit::new(&edited, 1600).unwrap();
    let mut replies = capture.preflight();
    replies[2] = capture.reply("synthetic_edited_reply", GET, 4);
    replies.extend([
        synthetic_reply(SET, 6, 2, &[]),
        capture.reply("wired_baseline_reply", GET, 7),
        capture.reply("wired_mode_reply", MODE, 8),
    ]);
    let (result, requests) = run(&restore, replies);
    assert_eq!(result, Ok(baseline));
    assert_eq!(
        requests[4].as_slice(),
        capture.bytes("middleware_restore_set")
    );
    assert_eq!(&requests[4][26..30], &[0x06, 0x40, 0x06, 0x40]);
}

#[test]
fn replacing_a_bank_matches_the_pinned_split_axis_replay_and_verifies_every_row() {
    let capture = Capture::new();
    let baseline = capture.baseline();
    let five = [
        [450, 500],
        [800, 850],
        [1600, 1650],
        [3250, 3300],
        [6400, 6450],
    ];
    let three = [[400, 450], [1700, 1750], [3100, 3150]];
    for (label, active, levels) in [
        ("middleware_split_five_new_active", 3, five.as_slice()),
        ("middleware_split_three_new_active", 1, three.as_slice()),
        ("middleware_split_one_new_active", 0, &[[900, 1100]]),
        (
            "middleware_split_two_new_active",
            1,
            &[[900, 1100], [1700, 1750]],
        ),
        (
            "middleware_split_four_new_active",
            2,
            &[[400, 450], [900, 1100], [1700, 1750], [3100, 3150]],
        ),
    ] {
        let edit = WiredStageEdit::replace_bank(&baseline, active, levels).unwrap();
        let reply = format!("{label}_reply");
        let mut replies = capture.preflight();
        replies.extend([
            synthetic_reply(SET, 6, 2, &[]),
            capture.reply(&reply, GET, 7),
            capture.reply("wired_mode_reply", MODE, 8),
        ]);
        let (result, frames) = run(&edit, replies);
        assert_eq!(frames[4].as_slice(), capture.bytes(&format!("{label}_set")));
        assert_eq!(frames[5].as_slice(), capture.bytes("wired_get"));
        let observed = result.unwrap();
        assert_eq!(usize::from(observed.active_stage), active + 1);
        assert_eq!(observed.stages.len(), levels.len());
        let mut different_axis = observed.clone();
        different_axis.stages[0].y += 50;
        assert_eq!(
            edit.verify_readback(&different_axis),
            Err(StageError::ReadbackMismatch)
        );
        let mut different_selection = observed.clone();
        different_selection.active_stage = u8::from(active != 0);
        assert_eq!(
            edit.verify_readback(&different_selection),
            Err(StageError::ReadbackMismatch)
        );
        assert_eq!(
            WiredStageEdit::replace_bank(&observed, active, levels),
            Err(PlanError::Unchanged)
        );

        let restored: Vec<_> = baseline
            .stages
            .iter()
            .map(|stage| [stage.x, stage.y])
            .collect();
        let restore = WiredStageEdit::replace_bank(&observed, 2, &restored).unwrap();
        let mut replies = capture.preflight();
        replies[2] = capture.reply(&reply, GET, 4);
        replies.extend([
            synthetic_reply(SET, 6, 2, &[]),
            capture.reply("wired_baseline_reply", GET, 7),
            capture.reply("wired_mode_reply", MODE, 8),
        ]);
        assert_eq!(run(&restore, replies).0, Ok(baseline.clone()));
    }
}

#[test]
fn refuses_unknown_or_unchanged_banks_before_encoding_any_write() {
    let baseline = Capture::new().baseline();
    assert!(WiredStageEdit::supports_baseline(&baseline));
    assert_eq!(
        WiredStageEdit::new(&baseline, 1600),
        Err(PlanError::Unchanged)
    );
    assert_eq!(
        WiredStageEdit::new(&baseline, 1610),
        Err(PlanError::StageBank(StageError::DpiValue(1610)))
    );
    let mut wrong_count = baseline.clone();
    wrong_count.stages.pop();
    let mut wrong_selection = baseline.clone();
    wrong_selection.active_stage = 0;
    let mut wrong_id = baseline.clone();
    wrong_id.stages[4].id = 0;
    let mut split_axes = baseline.clone();
    split_axes.stages[1].y = 200;
    let mut unknown_z = baseline.clone();
    unknown_z.stages[0].z = 1;
    let mut wrong_padding = baseline;
    wrong_padding.padding_bytes += 1;
    for unexpected in [
        wrong_count,
        wrong_selection,
        wrong_id,
        split_axes,
        unknown_z,
        wrong_padding,
    ] {
        assert!(!WiredStageEdit::supports_baseline(&unexpected));
        assert_eq!(
            WiredStageEdit::new(&unexpected, 1650),
            Err(PlanError::UnsupportedBank),
            "{unexpected:?}"
        );
    }
}

#[test]
fn preflight_refuses_changed_observation_or_operating_mode_without_a_set() {
    let capture = Capture::new();
    let edit = WiredStageEdit::new(&capture.baseline(), 1650).unwrap();
    let mut changed = capture.preflight();
    changed.truncate(3);
    changed[2] = capture.reply("synthetic_edited_reply", GET, 4);
    assert_eq!(run(&edit, changed).0, Err(ApplyError::BaselineChanged));

    let mut wrong_mode = capture.preflight();
    wrong_mode[3] = synthetic_reply(MODE, 5, 2, &[0, 1]);
    let failure = ApplyError::BeforeWrite(ExchangeError::UnexpectedDeviceState);
    assert_eq!(run(&edit, wrong_mode).0, Err(failure));
    assert_eq!(
        run(&edit, vec![synthetic_reply(FIRMWARE, 2, 2, &[2, 2])]).0,
        Err(ApplyError::BeforeWrite(
            ExchangeError::UnexpectedDeviceState
        ))
    );
}

#[test]
fn failed_write_reply_is_unconfirmed_and_never_resends_the_set() {
    let capture = Capture::new();
    let edit = WiredStageEdit::new(&capture.baseline(), 1650).unwrap();
    for (reply, expected) in [
        (
            (SET, Err("reply lost")),
            ExchangeError::Transport("reply lost"),
        ),
        (
            synthetic_reply(SET, 6, 5, &[]),
            ExchangeError::Rejected(CommandStatus::NotSupported),
        ),
        (
            synthetic_reply(SET, 7, 2, &[]),
            ExchangeError::Reply(ReplyError::Correlation),
        ),
    ] {
        let mut replies = capture.preflight();
        replies.push(reply);
        assert_eq!(
            run(&edit, replies).0,
            Err(ApplyError::Unconfirmed(expected))
        );
    }
}

#[test]
fn acknowledgement_requires_correct_readback_and_rechecked_mode() {
    let capture = Capture::new();
    let edit = WiredStageEdit::new(&capture.baseline(), 1650).unwrap();
    for readback in [
        "wired_baseline_reply",
        "synthetic_other_row_reply",
        "synthetic_wrong_active_reply",
    ] {
        let mut replies = capture.preflight();
        replies.extend([
            synthetic_reply(SET, 6, 2, &[]),
            capture.reply(readback, GET, 7),
            capture.reply("wired_mode_reply", MODE, 8),
        ]);
        assert_eq!(
            run(&edit, replies).0,
            Err(ApplyError::Unconfirmed(ExchangeError::StageBank(
                StageError::ReadbackMismatch
            ))),
            "{readback}"
        );
    }
    let mut wrong_mode = capture.preflight();
    wrong_mode.extend([
        synthetic_reply(SET, 6, 2, &[]),
        capture.reply("synthetic_edited_reply", GET, 7),
        synthetic_reply(MODE, 8, 2, &[3, 0]),
    ]);
    assert_eq!(
        run(&edit, wrong_mode).0,
        Err(ApplyError::Unconfirmed(
            ExchangeError::UnexpectedDeviceState
        ))
    );

    let mut no_readback = capture.preflight();
    no_readback.extend([synthetic_reply(SET, 6, 2, &[]), (GET, Err("unplugged"))]);
    assert_eq!(
        run(&edit, no_readback).0,
        Err(ApplyError::Unconfirmed(ExchangeError::Transport(
            "unplugged"
        )))
    );
}

#[cfg(feature = "naga-dpi-wired")]
#[test]
fn wired_dpi_checks_slot_and_firmware_and_verifies_edit_and_restore() {
    use razinux_protocol::naga_pro::wired_edit::WiredActiveStageEdit;
    const EXTENDED_FIRMWARE: [u8; 2] = [0, 0x87];
    const ACTIVE_SLOT: [u8; 2] = [5, 0x84];
    let capture = Capture::new();
    let original = capture.baseline();
    let mut edited = original.clone();
    edited.stages[2].x = 1650;
    edited.stages[2].y = 1650;
    let mut different_stage = original.clone();
    different_stage.active_stage = 0;
    assert!(WiredActiveStageEdit::new(&different_stage, 1650).is_err());
    let mut different_row = original.clone();
    different_row.stages[1].y += 50;
    assert!(WiredActiveStageEdit::new(&different_row, 1650).is_err());
    assert!(WiredActiveStageEdit::new(&original, 1701).is_err());
    for value in [100, 20000] {
        assert!(WiredActiveStageEdit::new(&original, value).is_ok());
    }
    let mut second_stage = original.clone();
    second_stage.active_stage = 2;
    assert!(WiredActiveStageEdit::new(&second_stage, 900).is_ok());

    let context = |first, slot| {
        [
            synthetic_reply(EXTENDED_FIRMWARE, first, 2, &[2, 1, 0, 0]),
            synthetic_reply(ACTIVE_SLOT, first + 1, 2, &[slot]),
            capture.reply("wired_mode_reply", MODE, first + 2),
        ]
    };
    for (before, before_reply, value, after, after_reply, reference) in [
        (
            &original,
            "wired_baseline_reply",
            1650,
            &edited,
            "synthetic_edited_reply",
            "middleware_set",
        ),
        (
            &edited,
            "synthetic_edited_reply",
            1600,
            &original,
            "wired_baseline_reply",
            "middleware_restore_set",
        ),
    ] {
        let plan = WiredActiveStageEdit::new(before, value).unwrap();
        let mut replies = VecDeque::from([capture.reply("wired_firmware_reply", FIRMWARE, 2)]);
        replies.extend(context(3, 1));
        replies.push_back(capture.reply(before_reply, GET, 6));
        replies.extend(context(7, 1));
        replies.push_back(synthetic_reply(SET, 10, 2, &[]));
        replies.push_back(capture.reply(after_reply, GET, 11));
        replies.extend(context(12, 1));
        let mut encoder = Protocol25Encoder::default();
        encode_query(&mut encoder).unwrap();
        encode_query(&mut encoder).unwrap();
        let mut set_count = 0;
        let result = plan.apply_with_transport(&mut encoder, |request| {
            let (command, reply) = replies.pop_front().unwrap();
            assert_eq!(request[6..8], command);
            if command == SET {
                let mut expected = capture.bytes(reference);
                expected[1] = request[1];
                assert_eq!(request.as_slice(), expected);
                set_count += 1;
            }
            reply
        });
        assert_eq!(result, Ok(after.clone()));
        assert!(replies.is_empty());
        assert_eq!(set_count, 1);
    }

    let trial = WiredActiveStageEdit::new(&original, 1650).unwrap();
    for change_after_set in [false, true] {
        let mut replies = VecDeque::from([capture.reply("wired_firmware_reply", FIRMWARE, 2)]);
        replies.extend(context(3, 1));
        replies.push_back(capture.reply("wired_baseline_reply", GET, 6));
        if change_after_set {
            replies.extend(context(7, 1));
            replies.push_back(synthetic_reply(SET, 10, 2, &[]));
            replies.push_back(capture.reply("synthetic_edited_reply", GET, 11));
        }
        let first = if change_after_set { 12 } else { 7 };
        replies.extend(context(first, 2).into_iter().take(2));
        let mut encoder = Protocol25Encoder::default();
        encode_query(&mut encoder).unwrap();
        encode_query(&mut encoder).unwrap();
        let mut set_count = 0;
        let result = trial.apply_with_transport(&mut encoder, |request| {
            let (command, reply) = replies.pop_front().unwrap();
            assert_eq!(request[6..8], command);
            set_count += u8::from(command == SET);
            reply
        });
        let cause = ExchangeError::UnexpectedDeviceState;
        let expected = if change_after_set {
            ApplyError::Unconfirmed(cause)
        } else {
            ApplyError::BeforeWrite(cause)
        };
        assert_eq!(result, Err(expected));
        assert!(replies.is_empty());
        assert_eq!(set_count, u8::from(change_after_set));
    }
}
