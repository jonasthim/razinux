#![cfg(feature = "naga-side-button-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::{
        NagaButton,
        wired_edit::{ApplyError, ExchangeError},
        wired_side_button_edit::{SideButtonKey, WiredSideButtonEdit},
    },
};

const KEY_6: u8 = 0x23;
const KEY_7: u8 = 0x24;
const SET_ASSIGNMENT: [u8; 2] = [2, 0x0c];

struct Device {
    selector: u8,
    sideplate: u8,
    normal: u8,
    alternate: u8,
    active: u8,
    alias: bool,
    lose_acknowledgement: bool,
    ignore_edit: bool,
    clobber_alternate: bool,
    change_profile_after_edit: bool,
    sets: Vec<[u8; 90]>,
}

impl Default for Device {
    fn default() -> Self {
        Self {
            selector: NagaButton::Side6.selector(),
            sideplate: 4,
            normal: KEY_6,
            alternate: KEY_6,
            active: 1,
            alias: false,
            lose_acknowledgement: false,
            ignore_edit: false,
            clobber_alternate: false,
            change_profile_after_edit: false,
            sets: vec![],
        }
    }
}

impl Device {
    fn exchange(&mut self, frame: &[u8; 90]) -> Result<Vec<u8>, &'static str> {
        let payload = match (frame[6], frame[7]) {
            (0, 0x81) => vec![2, 1],
            (0, 0x84) => vec![0, 0],
            (5, 0x84) => vec![self.active],
            (0, 0xb9) => vec![self.sideplate],
            (2, 0x8c) => {
                assert_eq!(frame[8..10], [1, self.selector]);
                let requested = frame[10];
                assert!(requested <= 1);
                let reported = if self.alias { 1 } else { requested };
                let key = if reported == 0 {
                    self.normal
                } else {
                    self.alternate
                };
                vec![1, self.selector, reported, 2, 2, 0, key, 0, 0, 0]
            }
            (2, 0x0c) => {
                assert_eq!(frame[5..14], [10, 2, 0x0c, 1, self.selector, 0, 2, 2, 0]);
                self.sets.push(*frame);
                if !self.ignore_edit {
                    self.normal = frame[14];
                }
                if self.clobber_alternate {
                    self.alternate = frame[14];
                }
                if self.change_profile_after_edit {
                    self.active = 2;
                }
                if self.lose_acknowledgement {
                    return Err("lost acknowledgement");
                }
                vec![]
            }
            pair => panic!("unexpected request {pair:?}"),
        };
        let mut reply = vec![0; 90];
        reply[0] = 2;
        reply[1] = frame[1];
        reply[5] = payload.len() as u8;
        reply[6..8].copy_from_slice(&frame[6..8]);
        reply[8..8 + payload.len()].copy_from_slice(&payload);
        reply[88] = reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
        Ok(reply)
    }
}

fn apply(device: &mut Device, edit: &WiredSideButtonEdit) -> Result<(), ApplyError<&'static str>> {
    edit.apply_with_transport(&mut Protocol25Encoder::default(), |frame| {
        device.exchange(frame)
    })
}

#[test]
fn exact_reference_set_and_restore_keep_the_alternate_layer() {
    let mut device = Device::default();
    let edit = WiredSideButtonEdit::key_six_to_seven();
    assert_eq!(apply(&mut device, &edit), Ok(()));
    assert_eq!((device.normal, device.alternate), (KEY_7, KEY_6));
    assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
    assert_eq!((device.normal, device.alternate), (KEY_6, KEY_6));
    compare_set_frames(
        &device,
        include_str!("fixtures/naga-wired-side-button-set-replay.hex"),
    );
}

fn compare_set_frames(device: &Device, reference_frames: &str) {
    assert_eq!(device.sets.len(), reference_frames.lines().count());
    // Compare the pinned renderer frames with the counter normalised.
    for (sent, reference) in device.sets.iter().zip(reference_frames.lines()) {
        let received = (0..reference.len())
            .step_by(2)
            .map(|start| u8::from_str_radix(&reference[start..start + 2], 16).unwrap())
            .collect::<Vec<_>>();
        let mut exact = *sent;
        exact[1] = received[1];
        assert_eq!(exact.as_slice(), received);
        assert_eq!(exact[6..8], SET_ASSIGNMENT);
    }
}

#[test]
fn twelve_button_edit_uses_its_own_selector_and_preserves_the_second_layer() {
    let button = NagaButton::TwelveSide12;
    let edit =
        WiredSideButtonEdit::new(button, SideButtonKey::Equals, SideButtonKey::Hyphen).unwrap();
    let mut device = Device {
        selector: button.selector(),
        sideplate: 3,
        normal: SideButtonKey::Equals as u8,
        alternate: SideButtonKey::Equals as u8,
        ..Default::default()
    };
    assert_eq!(apply(&mut device, &edit), Ok(()));
    assert_eq!(device.normal, SideButtonKey::Hyphen as u8);
    assert_eq!(device.alternate, SideButtonKey::Equals as u8);
    assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
    assert_eq!(device.normal, SideButtonKey::Equals as u8);
    compare_set_frames(
        &device,
        include_str!("fixtures/naga-wired-twelve-button-set-replay.hex"),
    );
    device.sideplate = 4;
    assert_eq!(
        apply(&mut device, &edit),
        Err(ApplyError::BeforeWrite(
            ExchangeError::UnexpectedDeviceState
        ))
    );
    assert_eq!(device.sets.len(), 2);
}

#[test]
fn physical_alias_and_stale_baseline_fail_before_set() {
    let edit = WiredSideButtonEdit::key_six_to_seven();
    let mut alias = Device {
        alias: true,
        ..Default::default()
    };
    assert_eq!(
        apply(&mut alias, &edit),
        Err(ApplyError::BeforeWrite(
            ExchangeError::UnexpectedDeviceState
        ))
    );
    assert!(alias.sets.is_empty());
    let mut stale = Device {
        normal: KEY_7,
        ..Default::default()
    };
    assert_eq!(apply(&mut stale, &edit), Err(ApplyError::BaselineChanged));
    assert!(stale.sets.is_empty());
}

#[test]
fn unsafe_or_unconfirmed_readback_never_issues_a_second_set() {
    let edit = WiredSideButtonEdit::key_six_to_seven();
    for mut device in [
        Device {
            ignore_edit: true,
            ..Default::default()
        },
        Device {
            clobber_alternate: true,
            ..Default::default()
        },
        Device {
            change_profile_after_edit: true,
            ..Default::default()
        },
        Device {
            lose_acknowledgement: true,
            ..Default::default()
        },
    ] {
        assert!(matches!(
            apply(&mut device, &edit),
            Err(ApplyError::Unconfirmed(_))
        ));
        assert_eq!(device.sets.len(), 1);
    }
}
