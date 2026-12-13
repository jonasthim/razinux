#![cfg(feature = "viper-polling-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::{
        PollingRate::{Hz125, Hz500, Hz1000},
        viper_polling_edit::ViperPollingEdit,
        wired_edit::{ApplyError, ExchangeError},
    },
    protocol25::CommandStatus,
};

type Report = (u8, &'static [u8], &'static [u8]);
type FixtureTransport<'a> = dyn FnMut(&[u8; 90]) -> Result<Vec<u8>, ()> + 'a;

const FIRMWARE: Report = (0x81, &[0, 0], &[1, 3]);
const MODE: Report = (0x84, &[0, 0], &[0, 0]);
const BASELINE: Report = (0x85, &[0], &[2]);
const SET_1000: Report = (0x05, &[1], &[1]);
const READ_1000: Report = (0x85, &[0], &[1]);

fn replay<T>(calls: &[Report], apply: impl FnOnce(&mut FixtureTransport<'_>) -> T) -> T {
    let mut calls = calls.iter().enumerate();
    let result = apply(&mut |request| {
        let (index, &(command, outgoing, incoming)) =
            calls.next().expect("unexpected extra request");
        let mut expected = [0; 90];
        expected[1] = index as u8;
        expected[5] = outgoing.len() as u8;
        expected[7] = command;
        expected[8..8 + outgoing.len()].copy_from_slice(outgoing);
        expected[88] = expected[2..88].iter().fold(0, |crc, byte| crc ^ byte);
        assert_eq!(request, &expected, "wrong report at exchange {index}");

        let mut reply = expected;
        reply[0] = 2;
        reply[5] = incoming.len() as u8;
        reply[8..88].fill(0);
        reply[8..8 + incoming.len()].copy_from_slice(incoming);
        reply[88] = reply[2..88].iter().fold(0, |crc, byte| crc ^ byte);
        Ok(reply.to_vec())
    });
    assert!(calls.next().is_none(), "missing expected reports");
    result
}

#[test]
fn viper_polling_uses_one_device_wide_set_then_reads_back_and_checks_mode() {
    assert!(ViperPollingEdit::new(Hz500, Hz500).is_none());
    let edit = ViperPollingEdit::new(Hz500, Hz1000).unwrap();
    let calls = [FIRMWARE, MODE, BASELINE, MODE, SET_1000, READ_1000, MODE];
    assert_eq!(
        replay(&calls, |exchange| edit.apply_with_transport(
            &mut Protocol25Encoder::default(),
            exchange
        )),
        Ok(Hz1000)
    );

    let edit = ViperPollingEdit::new(Hz500, Hz125).unwrap();
    let calls = [
        FIRMWARE,
        MODE,
        BASELINE,
        MODE,
        (0x05, &[8], &[8]),
        (0x85, &[0], &[8]),
        MODE,
    ];
    assert_eq!(
        replay(&calls, |exchange| edit.apply_with_transport(
            &mut Protocol25Encoder::default(),
            exchange
        )),
        Ok(Hz125)
    );
}

#[test]
fn viper_polling_rejects_stale_baseline_and_unmeasured_context_before_setting() {
    let edit = ViperPollingEdit::new(Hz500, Hz1000).unwrap();
    let cases: [(&[Report], _); 3] = [
        (
            &[(0x81, &[0, 0], &[1, 4])],
            ApplyError::BeforeWrite(ExchangeError::UnexpectedDeviceState),
        ),
        (
            &[FIRMWARE, MODE, BASELINE, (0x84, &[0, 0], &[3, 0])],
            ApplyError::BeforeWrite(ExchangeError::UnexpectedDeviceState),
        ),
        (
            &[FIRMWARE, MODE, READ_1000, MODE],
            ApplyError::BaselineChanged,
        ),
    ];
    for (calls, error) in cases {
        assert_eq!(
            replay(calls, |exchange| edit.apply_with_transport(
                &mut Protocol25Encoder::default(),
                exchange
            )),
            Err(error)
        );
    }
}

#[test]
fn viper_polling_treats_an_ack_without_matching_readback_as_unconfirmed() {
    let edit = ViperPollingEdit::new(Hz500, Hz1000).unwrap();
    let cases: [&[Report]; 2] = [
        &[FIRMWARE, MODE, BASELINE, MODE, SET_1000, BASELINE, MODE],
        &[
            FIRMWARE,
            MODE,
            BASELINE,
            MODE,
            SET_1000,
            READ_1000,
            (0x84, &[0, 0], &[3, 0]),
        ],
    ];
    for calls in cases {
        assert_eq!(
            replay(calls, |exchange| edit.apply_with_transport(
                &mut Protocol25Encoder::default(),
                exchange
            )),
            Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState
            ))
        );
    }

    let mut command = Protocol25Encoder::default();
    assert_eq!(
        replay(&[FIRMWARE, MODE, BASELINE, MODE, SET_1000], |exchange| {
            edit.apply_with_transport(&mut command, |request| {
                let mut answer = exchange(request)?;
                if request[7] == 5 {
                    answer[0] = 5;
                }
                Ok::<_, ()>(answer)
            })
        }),
        Err(ApplyError::Unconfirmed(ExchangeError::Rejected(
            CommandStatus::NotSupported
        )))
    );
}
