#![cfg(feature = "viper-button-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    protocol25::CommandStatus,
    viper_buttons::{
        ReadError,
        edit::{ApplyError, ViperButtonEdit},
    },
};
use std::convert::Infallible;

type Pair = ([u8; 90], [u8; 90]);

const SWEEP_REPORTS: usize = 29;
const SET_REPORT: usize = SWEEP_REPORTS;
const AFTER: usize = SET_REPORT + 1;

fn parse_pairs(source: &str) -> Vec<Pair> {
    fn bytes(text: &str) -> [u8; 90] {
        assert_eq!(text.len(), 180);
        std::array::from_fn(|i| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).unwrap())
    }
    source
        .lines()
        .map(|line| {
            let (request, response) = line.split_once(' ').unwrap();
            (bytes(request), bytes(response))
        })
        .collect()
}

fn transaction(edit: ViperButtonEdit) -> Vec<Pair> {
    let edits = parse_pairs(include_str!(
        "fixtures/viper-mini-assignment-edit-replay.hex"
    ));
    let reads = parse_pairs(include_str!(
        "fixtures/viper-mini-assignment-read-replay.hex"
    ));
    let (before, setter, after) = match edit {
        ViperButtonEdit::Apply => (edits[1], edits[2], edits[3]),
        ViperButtonEdit::Restore => (edits[5], edits[6], edits[7]),
    };
    [sweep(&reads, before), vec![setter], sweep(&reads, after)].concat()
}

fn sweep(reads: &[Pair], target: Pair) -> Vec<Pair> {
    assert_eq!(reads.len(), SWEEP_REPORTS);
    reads
        .iter()
        .copied()
        .map(|(mut request, mut response)| {
            match request[6..8] {
                [5, 0x84] => response[8] = 1,
                [2, 0x8c] => {
                    request[8] = 1;
                    response[8] = 1;
                    // The collector fixture exercises aliases. Use the distinct
                    // reply policy from the same reference replay as our baseline.
                    response[10] = request[10];
                    response[13] = if request[10] == 0 { 4 } else { 5 };
                    request[88] = checksum(&request);
                    if request[9..11] == [ViperButtonEdit::BUTTON, 1] {
                        assert_eq!(request[2..], target.0[2..]);
                        return target;
                    }
                }
                _ => {}
            }
            (request, response)
        })
        .collect()
}

fn checksum(frame: &[u8; 90]) -> u8 {
    frame[2..88].iter().fold(0, |sum, byte| sum ^ byte)
}

fn run(
    edit: ViperButtonEdit,
    replay: &mut impl Iterator<Item = Pair>,
) -> Result<razinux_protocol::naga_pro::ButtonAssignmentReport, ApplyError<Infallible>> {
    edit.apply_with_transport(&mut Protocol25Encoder::default(), |frame| {
        let (mut expected, mut response) = replay.next().unwrap();
        expected[1] = frame[1];
        assert_eq!(*frame, expected);
        response[1] = frame[1];
        response[88] = checksum(&response);
        let mut prefixed = [0; 91];
        prefixed[1..].copy_from_slice(&response);
        Ok(prefixed)
    })
}

#[test]
fn edit_and_restore_match_the_reference_setters_and_verify_every_row() {
    for (edit, expected) in [(ViperButtonEdit::Apply, 3), (ViperButtonEdit::Restore, 5)] {
        let mut replay = transaction(edit).into_iter();
        let reply = run(edit, &mut replay).unwrap();
        assert_eq!(
            (reply.reported_mode, reply.data),
            (1, [expected, 0, 0, 0, 0])
        );
        assert!(replay.next().is_none());
    }
}

#[test]
fn an_aliased_reply_and_a_stale_baseline_stop_before_set() {
    let edit = ViperButtonEdit::Apply;
    let mut alias = transaction(edit);
    sample(&mut alias[..SET_REPORT], 5, 1).1[10] = 0;
    let mut alias = alias.into_iter();
    assert_eq!(
        run(edit, &mut alias),
        Err(ApplyError::BeforeWrite(ReadError::AssignmentLayerMismatch)),
    );
    assert_eq!(alias.next().unwrap().0[7], 0x0c);
    let mut stale = transaction(edit);
    sample(&mut stale[..SET_REPORT], 4, 1).1[13] = 6;
    let mut stale = stale.into_iter();
    assert_eq!(run(edit, &mut stale), Err(ApplyError::BaselineChanged));
    assert_eq!(stale.next().unwrap().0[7], 0x0c);
}

#[test]
fn changed_profile_false_ack_and_other_layer_drift_remain_unconfirmed() {
    let edit = ViperButtonEdit::Apply;
    let mut profile = transaction(edit);
    profile.last_mut().unwrap().1[8] = 7;
    assert_eq!(
        run(edit, &mut profile.into_iter()),
        Err(ApplyError::Unconfirmed(ReadError::ContextChanged))
    );
    let mut ack_only = transaction(edit);
    sample(&mut ack_only[AFTER..], 4, 1).1[13] = 5;
    assert_eq!(
        run(edit, &mut ack_only.into_iter()),
        Err(ApplyError::Unconfirmed(
            ReadError::UnexpectedAssignmentReply
        )),
    );
    for (selector, layer) in [(4, 0), (5, 1), (96, 0)] {
        let mut collateral = transaction(edit);
        let mut changed = 0;
        for (request, reply) in &mut collateral[AFTER..] {
            if is_sample(request, selector, layer) {
                reply[13] = 6;
                changed += 1;
            }
        }
        assert_eq!(changed, if layer == 0 { 2 } else { 1 });
        assert_eq!(
            run(edit, &mut collateral.into_iter()),
            Err(ApplyError::Unconfirmed(
                ReadError::UnexpectedAssignmentReply
            )),
        );
    }
    let mut alias = transaction(edit);
    sample(&mut alias[AFTER..], 96, 1).1[10] = 0;
    assert_eq!(
        run(edit, &mut alias.into_iter()),
        Err(ApplyError::Unconfirmed(ReadError::AssignmentLayerMismatch)),
    );
    let mut refused = transaction(edit);
    refused[SET_REPORT].1[0] = 4;
    let mut refused = refused.into_iter();
    assert_eq!(
        run(edit, &mut refused),
        Err(ApplyError::Unconfirmed(ReadError::RejectedAssignment(
            CommandStatus::Timeout,
        ))),
    );
    assert_eq!(refused.next().unwrap().0[7], 0x81);
}

fn is_sample(request: &[u8; 90], selector: u8, layer: u8) -> bool {
    request[6..11] == [2, 0x8c, 1, selector, layer]
}

fn sample(rows: &mut [Pair], selector: u8, layer: u8) -> &mut Pair {
    rows.iter_mut()
        .find(|(request, _)| is_sample(request, selector, layer))
        .unwrap()
}
