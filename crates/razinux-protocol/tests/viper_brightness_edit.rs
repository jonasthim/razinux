#![cfg(feature = "viper-lighting-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::{
        lighting::Observation,
        wired_edit::{ApplyError, ExchangeError},
        wired_lighting_edit::{BrightnessTarget, WiredBrightnessEdit},
    },
};

type Frame = ([u8; 3], &'static [u8], &'static [u8]);
type Replay<'a> = dyn FnMut(&[u8; 90]) -> Result<Vec<u8>, ()> + 'a;

const FIRMWARE: Frame = ([2, 0, 0x81], &[], &[1, 3]);
const MODE: Frame = ([2, 0, 0x84], &[], &[0, 0]);
const REGIONS: Frame = ([80, 15, 0x80], &[], &[4, 25, 3, 1, 1]);
const ORIGINAL: Frame = ([3, 15, 0x84], &[1, 4], &[1, 4, 1]);
const CHANGED: Frame = ([3, 15, 0x84], &[1, 4], &[1, 4, 63]);
const APPLY: Frame = ([3, 15, 0x04], &[1, 0, 63], &[1, 0, 63]);
const RESTORE: Frame = ([3, 15, 0x04], &[1, 0, 1], &[1, 0, 1]);

fn replay<T>(calls: &[Frame], f: impl FnOnce(&mut Replay<'_>) -> T) -> T {
    let crc = |frame: &[u8; 90]| frame[2..88].iter().fold(0, |crc, byte| crc ^ byte);
    let mut calls = calls.iter().enumerate();
    let outcome = f(&mut |request| {
        let (index, &(header, body, payload)) = calls.next().expect("unexpected exchange");
        let mut frame = [0; 90];
        frame[1] = index as u8;
        frame[5..8].copy_from_slice(&header);
        frame[8..8 + body.len()].copy_from_slice(body);
        frame[88] = crc(&frame);
        assert_eq!(request, &frame);

        frame[0] = 2;
        frame[5] = payload.len() as u8;
        frame[8..88].fill(0);
        frame[8..8 + payload.len()].copy_from_slice(payload);
        frame[88] = crc(&frame);
        Ok(frame.to_vec())
    });
    assert!(calls.next().is_none(), "fewer exchanges than expected");
    outcome
}

fn apply(edit: &WiredBrightnessEdit, calls: &[Frame]) -> Result<Observation, ApplyError<()>> {
    replay(calls, |exchange| {
        edit.apply_with_transport(&mut Protocol25Encoder::default(), exchange)
    })
}

#[test]
fn viper_sets_all_regions_and_independently_reads_the_reported_logo() {
    let edit = WiredBrightnessEdit::new_viper_mini(1, 25).unwrap();
    assert_eq!(edit.target(), BrightnessTarget::ViperMini);
    let applied = apply(
        &edit,
        &[
            FIRMWARE, MODE, REGIONS, ORIGINAL, REGIONS, MODE, APPLY, MODE, REGIONS, CHANGED,
            REGIONS, MODE,
        ],
    )
    .unwrap();
    let restore = edit.restoration(&applied).unwrap();
    assert_eq!(restore.target(), BrightnessTarget::ViperMini);
    let original = apply(
        &restore,
        &[
            FIRMWARE, MODE, REGIONS, CHANGED, REGIONS, MODE, RESTORE, MODE, REGIONS, ORIGINAL,
            REGIONS, MODE,
        ],
    )
    .unwrap();
    assert_eq!(original.samples[0].raw, 1);
}

#[test]
fn viper_rejects_an_extra_zone_and_does_not_repeat_an_acknowledged_set() {
    let edit = WiredBrightnessEdit::new_viper_mini(1, 25).unwrap();
    let extra_zone = (
        [80, 15, 0x80],
        &[][..],
        &[4, 25, 3, 1, 1, 5, 25, 3, 1, 1][..],
    );
    assert_eq!(
        apply(
            &edit,
            &[
                FIRMWARE,
                MODE,
                extra_zone,
                ORIGINAL,
                ([3, 15, 0x84], &[1, 5], &[1, 5, 1]),
                extra_zone,
                MODE,
            ],
        ),
        Err(ApplyError::BaselineChanged)
    );
    assert_eq!(
        apply(
            &edit,
            &[
                FIRMWARE, MODE, REGIONS, ORIGINAL, REGIONS, MODE, APPLY, MODE, REGIONS, ORIGINAL,
                REGIONS, MODE,
            ],
        ),
        Err(ApplyError::Unconfirmed(
            ExchangeError::UnexpectedDeviceState
        ))
    );
}
