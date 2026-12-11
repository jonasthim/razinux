#![cfg(feature = "naga-power-write-lab")]

use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError},
    naga_pro::{
        wired_edit::{ApplyError, ExchangeError},
        wired_power_edit::WiredPowerEdit,
    },
    protocol25::CommandStatus,
};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Exchange {
    request: String,
    response: String,
}

#[derive(Deserialize)]
struct Fixture {
    frames: BTreeMap<String, Exchange>,
    sequences: BTreeMap<String, Vec<String>>,
}

fn decode_hex(data: &str) -> Vec<u8> {
    data.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn run(
    edit: &WiredPowerEdit,
    scenario: &str,
    modify_reply: impl Fn(usize, &mut [u8]) -> Result<(), &'static str>,
) -> Result<(), ApplyError<&'static str>> {
    let fixture: Fixture =
        serde_json::from_str(include_str!("fixtures/naga-wired-power-edit.json")).unwrap();
    let sequence = &fixture.sequences[scenario];
    let mut count = 0;
    let result = edit.apply_with_transport(&mut Protocol25Encoder::default(), |frame| {
        let expected = &fixture.frames[&sequence[count]];
        let mut request = decode_hex(&expected.request);
        assert_eq!(frame[1], u8::try_from(count).unwrap());
        request[1] = frame[1];
        assert_eq!(frame.as_slice(), request);
        let mut response = decode_hex(&expected.response);
        response[1] = frame[1];
        let index = count;
        count += 1;
        modify_reply(index, &mut response)?;
        Ok(response)
    });
    assert_eq!(count, sequence.len());
    result
}

fn subjects() -> [(&'static str, WiredPowerEdit); 2] {
    [
        ("idle", WiredPowerEdit::idle_timeout(60, 2).unwrap()),
        (
            "threshold",
            WiredPowerEdit::critical_threshold(13, 10).unwrap(),
        ),
    ]
}

#[test]
fn matches_vendor_set_requests_and_confirms_each_explicit_restoration() {
    for (name, edit) in subjects() {
        assert_eq!(run(&edit, &format!("{name}_apply"), |_, _| Ok(())), Ok(()));
        assert_eq!(
            run(&edit.restoration(), &format!("{name}_restore"), |_, _| Ok(
                ()
            )),
            Ok(())
        );
    }
}

#[test]
fn refuses_unsupported_inputs_and_unchanged_or_stale_drafts() {
    assert!(WiredPowerEdit::idle_timeout(60, 0).is_none());
    assert!(WiredPowerEdit::idle_timeout(60, 16).is_none());
    assert!(WiredPowerEdit::idle_timeout(60, 1).is_none());
    assert!(WiredPowerEdit::critical_threshold(13, 4).is_none());
    assert!(WiredPowerEdit::critical_threshold(13, 7).is_none());
    assert!(WiredPowerEdit::critical_threshold(13, 5).is_none());
    assert!(WiredPowerEdit::critical_threshold(13, 105).is_none());
    for (name, edit) in subjects() {
        assert_eq!(
            run(&edit, &format!("{name}_stale_baseline"), |_, _| Ok(())),
            Err(ApplyError::BaselineChanged)
        );
    }
}

#[test]
fn rejection_transport_loss_and_stale_readback_do_not_retry_writes() {
    for (name, edit) in subjects() {
        let rejected = format!("{name}_unsupported");
        assert_eq!(
            run(&edit, &rejected, |_, _| Ok(())),
            Err(ApplyError::Unconfirmed(ExchangeError::Rejected(
                CommandStatus::NotSupported
            )))
        );
        assert_eq!(
            run(&edit, &rejected, |index, _| if index == 4 {
                Err("transport lost")
            } else {
                Ok(())
            }),
            Err(ApplyError::Unconfirmed(ExchangeError::Transport(
                "transport lost"
            )))
        );
        assert_eq!(
            run(&edit, &rejected, |index, reply| {
                if index == 4 {
                    reply[1] ^= 0x80;
                }
                Ok(())
            }),
            Err(ApplyError::Unconfirmed(ExchangeError::Reply(
                ReplyError::Correlation
            )))
        );
        assert_eq!(
            run(&edit, &format!("{name}_stale_after_set"), |_, _| Ok(())),
            Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState
            ))
        );
    }
}

#[test]
fn requires_mode_zero_after_the_readback() {
    for (name, edit) in subjects() {
        assert_eq!(
            run(&edit, &format!("{name}_apply"), |index, reply| {
                if index == 6 {
                    reply[9] = 1;
                    reply[88] ^= 1;
                }
                Ok(())
            }),
            Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState
            ))
        );
    }
}
