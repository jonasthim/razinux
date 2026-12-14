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
    let (firmware, mode, mut profile) = (reads[0], reads[1], reads[2]);
    profile.1[8] = 1;
    let (before, setter, after) = match edit {
        ViperButtonEdit::Apply => (edits[1], edits[2], edits[3]),
        ViperButtonEdit::Restore => (edits[5], edits[6], edits[7]),
    };
    let normal = edits[0];
    vec![
        firmware, mode, profile, normal, before, normal, mode, profile, setter, mode, profile,
        normal, after, normal, mode, profile,
    ]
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
        response[88] = response[2..88].iter().fold(0, |sum, byte| sum ^ byte);
        let mut prefixed = [0; 91];
        prefixed[1..].copy_from_slice(&response);
        Ok(prefixed)
    })
}

#[test]
fn edit_and_restore_match_the_reference_setters_and_verify_both_layers() {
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
    alias[4].1[10] = 0;
    alias[4].1[13] = 4;
    let mut alias = alias.into_iter();
    assert_eq!(
        run(edit, &mut alias),
        Err(ApplyError::BeforeWrite(ReadError::AssignmentLayerMismatch)),
    );
    assert_eq!(alias.next().unwrap().0[7], 0x0c);
    let mut stale = transaction(edit);
    stale[4].1[13] = 6;
    let mut stale = stale.into_iter();
    assert_eq!(run(edit, &mut stale), Err(ApplyError::BaselineChanged));
    assert_eq!(stale.next().unwrap().0[7], 0x0c);
}

#[test]
fn changed_profile_false_ack_and_other_layer_drift_remain_unconfirmed() {
    let edit = ViperButtonEdit::Apply;
    let mut profile = transaction(edit);
    profile[15].1[8] = 7;
    assert_eq!(
        run(edit, &mut profile.into_iter()),
        Err(ApplyError::Unconfirmed(ReadError::ContextChanged))
    );
    let mut ack_only = transaction(edit);
    ack_only[12].1[13] = 5;
    assert_eq!(
        run(edit, &mut ack_only.into_iter()),
        Err(ApplyError::Unconfirmed(
            ReadError::UnexpectedAssignmentReply
        )),
    );
    let mut collateral = transaction(edit);
    collateral[11].1[13] = 5;
    collateral[13].1[13] = 5;
    assert_eq!(
        run(edit, &mut collateral.into_iter()),
        Err(ApplyError::Unconfirmed(
            ReadError::UnexpectedAssignmentReply
        )),
    );
    let mut refused = transaction(edit);
    refused[8].1[0] = 4;
    let mut refused = refused.into_iter();
    assert_eq!(
        run(edit, &mut refused),
        Err(ApplyError::Unconfirmed(ReadError::RejectedAssignment(
            CommandStatus::Timeout,
        ))),
    );
    assert_eq!(refused.next().unwrap().0[7], 0x84);
}
