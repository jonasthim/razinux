#![cfg(feature = "naga-side-button-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::{
        AssignmentLayer, NagaButton,
        wired_edit::{ApplyError, ExchangeError},
        wired_side_button_edit::{
            SideButtonAssignment, SideButtonClick, SideButtonKey, WiredSideButtonEdit,
        },
    },
};

use std::num::NonZeroU8;

const KEY_5: [u8; 7] = key(0x22);
const KEY_6: [u8; 7] = key(0x23);
const KEY_7: [u8; 7] = key(0x24);
const LEFT_CLICK: [u8; 7] = [1, 1, 1, 0, 0, 0, 0];
const HOLD_SECOND_LAYER: [u8; 7] = [12, 1, 1, 0, 0, 0, 0];
const SET_ASSIGNMENT: [u8; 2] = [2, 0x0c];

// Normal slot 1 rows from the physical wired 2.1.0.0 bulk read.
const MEASURED_BANK: [[u8; 8]; 30] = [
    [0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00],
    [0x02, 0x01, 0x01, 0x02, 0x00, 0x00, 0x00, 0x00],
    [0x03, 0x01, 0x01, 0x03, 0x00, 0x00, 0x00, 0x00],
    [0x34, 0x0e, 0x03, 0x09, 0x00, 0x14, 0x00, 0x00],
    [0x35, 0x0e, 0x03, 0x0a, 0x00, 0x14, 0x00, 0x00],
    [0x0e, 0x07, 0x01, 0x04, 0x00, 0x00, 0x00, 0x00],
    [0x0b, 0x06, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00],
    [0x0c, 0x06, 0x01, 0x02, 0x00, 0x00, 0x00, 0x00],
    [0x40, 0x02, 0x02, 0x00, 0x1e, 0x00, 0x00, 0x00],
    [0x41, 0x02, 0x02, 0x00, 0x1f, 0x00, 0x00, 0x00],
    [0x42, 0x02, 0x02, 0x00, 0x20, 0x00, 0x00, 0x00],
    [0x43, 0x02, 0x02, 0x00, 0x21, 0x00, 0x00, 0x00],
    [0x44, 0x02, 0x02, 0x00, 0x22, 0x00, 0x00, 0x00],
    [0x45, 0x02, 0x02, 0x00, 0x23, 0x00, 0x00, 0x00],
    [0x46, 0x02, 0x02, 0x00, 0x24, 0x00, 0x00, 0x00],
    [0x47, 0x02, 0x02, 0x00, 0x25, 0x00, 0x00, 0x00],
    [0x48, 0x02, 0x02, 0x00, 0x26, 0x00, 0x00, 0x00],
    [0x49, 0x02, 0x02, 0x00, 0x27, 0x00, 0x00, 0x00],
    [0x4a, 0x02, 0x02, 0x00, 0x2d, 0x00, 0x00, 0x00],
    [0x4b, 0x02, 0x02, 0x00, 0x2e, 0x00, 0x00, 0x00],
    [0x50, 0x02, 0x02, 0x00, 0x1e, 0x00, 0x00, 0x00],
    [0x51, 0x02, 0x02, 0x00, 0x1f, 0x00, 0x00, 0x00],
    [0x52, 0x02, 0x02, 0x00, 0x20, 0x00, 0x00, 0x00],
    [0x53, 0x02, 0x02, 0x00, 0x21, 0x00, 0x00, 0x00],
    [0x54, 0x02, 0x02, 0x00, 0x22, 0x00, 0x00, 0x00],
    [0x55, 0x02, 0x02, 0x00, 0x23, 0x00, 0x00, 0x00],
    [0x05, 0x01, 0x01, 0x05, 0x00, 0x00, 0x00, 0x00],
    [0x04, 0x01, 0x01, 0x04, 0x00, 0x00, 0x00, 0x00],
    [0x09, 0x01, 0x01, 0x09, 0x00, 0x00, 0x00, 0x00],
    [0x0a, 0x01, 0x01, 0x0a, 0x00, 0x00, 0x00, 0x00],
];

const fn key(usage: u8) -> [u8; 7] {
    [2, 2, 0, usage, 0, 0, 0]
}

struct Device {
    selector: u8,
    sideplate: u8,
    normal: [u8; 7],
    alternate: [u8; 7],
    active: u8,
    alias: bool,
    button_banks: bool,
    shared_mode: u8,
    repeat_bank_selector: bool,
    existing_other_trigger: bool,
    corrupt_other_button: bool,
    lose_acknowledgement: bool,
    ignore_edit: bool,
    clobber_other_layer: bool,
    change_profile_after_edit: bool,
    backup_left_click: Option<NagaButton>,
    lose_backup_after_edit: bool,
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
            button_banks: false,
            shared_mode: 1,
            repeat_bank_selector: false,
            existing_other_trigger: false,
            corrupt_other_button: false,
            lose_acknowledgement: false,
            ignore_edit: false,
            clobber_other_layer: false,
            change_profile_after_edit: false,
            backup_left_click: Some(NagaButton::Primary),
            lose_backup_after_edit: false,
            sets: vec![],
        }
    }
}

impl Device {
    fn exchange(&mut self, frame: &[u8; 90]) -> Result<Vec<u8>, &'static str> {
        let mut status = 2;
        let payload = match (frame[6], frame[7]) {
            (0, 0x81) => vec![2, 1],
            (0, 0x87) => vec![2, 1, 0, 0],
            (0, 0x84) => vec![0, 0],
            (5, 0x84) => vec![self.active],
            (0, 0xb9) => vec![self.sideplate],
            (2, 0x8c) => {
                assert_eq!(frame[8], 1);
                let selector = frame[9];
                let requested = frame[10];
                assert!(requested <= 1);
                let reported = if self.button_banks {
                    self.shared_mode
                } else if self.alias {
                    1
                } else {
                    requested
                };
                let bank = if self.button_banks {
                    requested
                } else {
                    reported
                };
                let assignment = if selector == self.selector {
                    if bank == 0 {
                        self.normal
                    } else {
                        self.alternate
                    }
                } else if self
                    .backup_left_click
                    .is_some_and(|button| button.selector() == selector)
                {
                    LEFT_CLICK
                } else {
                    KEY_6
                };
                let mut payload = vec![1, selector, reported];
                payload.extend(assignment);
                payload
            }
            (2, 0x8e) if self.button_banks => self.bank_page(frame),
            (2, 0x8e) => {
                status = 5;
                vec![]
            }
            (2, 0x0c) => {
                let layer = frame[10];
                assert!(layer <= 1);
                assert_eq!(frame[5..11], [10, 2, 0x0c, 1, self.selector, layer]);
                let assignment: [u8; 7] = frame[11..18].try_into().unwrap();
                assert!(
                    matches!(
                        assignment,
                        [0, 0, 0, 0, 0, 0, 0]
                            | [1, 1, 1..=3, 0, 0, 0, 0]
                            | [2, 2, _, _, 0, 0, 0]
                            | [14, 3, 1..=3, _, _, 0, 0]
                    ) || (layer == 0 && assignment == HOLD_SECOND_LAYER)
                );
                self.sets.push(*frame);
                self.shared_mode = layer;
                let (selected, other) = if layer == 0 {
                    (&mut self.normal, &mut self.alternate)
                } else {
                    (&mut self.alternate, &mut self.normal)
                };
                if !self.ignore_edit {
                    *selected = assignment;
                }
                if self.clobber_other_layer {
                    *other = assignment;
                }
                if self.change_profile_after_edit {
                    self.active = 2;
                }
                if self.lose_backup_after_edit {
                    self.backup_left_click = None;
                }
                if self.lose_acknowledgement {
                    return Err("lost acknowledgement");
                }
                vec![]
            }
            pair => panic!("unexpected request {pair:?}"),
        };
        let mut reply = vec![0; 90];
        reply[0] = status;
        reply[1] = frame[1];
        reply[5] = payload.len() as u8;
        reply[6..8].copy_from_slice(&frame[6..8]);
        reply[8..8 + payload.len()].copy_from_slice(&payload);
        reply[88] = reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
        Ok(reply)
    }

    fn bank_page(&self, frame: &[u8; 90]) -> Vec<u8> {
        let bank = frame[9];
        let offset = usize::from(frame[10]);
        assert_eq!(frame[5..9], [80, 2, 0x8e, 1]);
        assert!(bank <= 1 && matches!(offset, 0 | 9 | 18 | 27));
        let mut payload = vec![0; 80];
        payload[..3].copy_from_slice(&frame[8..11]);
        if self.repeat_bank_selector {
            payload[1] = 1;
        }
        for (index, row) in MEASURED_BANK[offset..].iter().take(9).enumerate() {
            let mut row = *row;
            if row[0] == self.selector {
                row[1..].copy_from_slice(if bank == 0 {
                    &self.normal
                } else {
                    &self.alternate
                });
            }
            if row[0] == NagaButton::Primary.selector() && self.backup_left_click.is_none() {
                row[1..].copy_from_slice(&KEY_6);
            }
            if self.corrupt_other_button && !self.sets.is_empty() && bank == 1 && row[0] == 3 {
                row[3] = 4;
            }
            if self.existing_other_trigger && bank == 0 && row[0] == NagaButton::Side1.selector() {
                row[1..].copy_from_slice(&HOLD_SECOND_LAYER);
            }
            let start = 3 + index * 8;
            payload[start..start + 8].copy_from_slice(&row);
        }
        payload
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
    let edit = WiredSideButtonEdit::new(
        button,
        AssignmentLayer::Normal,
        SideButtonKey::Equals,
        SideButtonKey::Hyphen,
    )
    .unwrap();
    let mut device = Device {
        selector: button.selector(),
        sideplate: 3,
        normal: key(SideButtonKey::Equals as u8),
        alternate: key(SideButtonKey::Equals as u8),
        ..Default::default()
    };
    assert_eq!(apply(&mut device, &edit), Ok(()));
    assert_eq!(device.normal, key(SideButtonKey::Hyphen as u8));
    assert_eq!(device.alternate, key(SideButtonKey::Equals as u8));
    assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
    assert_eq!(device.normal, key(SideButtonKey::Equals as u8));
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
fn second_layer_edits_match_all_reference_selectors_and_preserve_the_base_layer() {
    let cases = NagaButton::SIX_KEY_SIDE
        .into_iter()
        .zip(SideButtonKey::ALL)
        .chain(
            NagaButton::TWELVE_KEY_SIDE
                .into_iter()
                .zip(SideButtonKey::ALL),
        );
    let frames: Vec<_> = include_str!("fixtures/naga-wired-second-layer-set-replay.hex")
        .lines()
        .collect();
    assert_eq!(frames.len(), 36);
    for ((button, baseline), sets) in cases.zip(frames.chunks_exact(2)) {
        let target = if baseline == SideButtonKey::Seven {
            SideButtonKey::Six
        } else {
            SideButtonKey::Seven
        };
        let edit = WiredSideButtonEdit::new(button, AssignmentLayer::Hypershift, baseline, target)
            .unwrap();
        let mut device = Device {
            selector: button.selector(),
            sideplate: WiredSideButtonEdit::sideplate_for(button).unwrap(),
            normal: key(baseline as u8),
            alternate: key(baseline as u8),
            ..Default::default()
        };
        assert_eq!(apply(&mut device, &edit), Ok(()));
        assert_eq!(
            (device.normal, device.alternate),
            (key(baseline as u8), key(target as u8))
        );
        assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
        assert_eq!(
            (device.normal, device.alternate),
            (key(baseline as u8), key(baseline as u8))
        );
        compare_set_frames(&device, &sets.join("\n"));
    }
}

#[test]
fn letter_edits_and_restores_match_the_reference_for_both_layers() {
    let buttons = NagaButton::SIX_KEY_SIDE
        .into_iter()
        .zip(SideButtonKey::ALL)
        .chain(
            NagaButton::TWELVE_KEY_SIDE
                .into_iter()
                .zip(SideButtonKey::ALL),
        );
    let targets = SideButtonKey::ALL
        .into_iter()
        .filter(|key| (0x04..=0x1d).contains(&(*key as u8)));
    let mut frames = include_str!("fixtures/naga-wired-letter-set-replay.hex").lines();

    for (button, baseline) in buttons {
        for layer in [AssignmentLayer::Normal, AssignmentLayer::Hypershift] {
            for target in targets.clone() {
                let edit = WiredSideButtonEdit::new(button, layer, baseline, target).unwrap();
                let baseline = key(baseline as u8);
                let mut device = Device {
                    selector: button.selector(),
                    sideplate: WiredSideButtonEdit::sideplate_for(button).unwrap(),
                    normal: baseline,
                    alternate: baseline,
                    ..Default::default()
                };
                assert_eq!(apply(&mut device, &edit), Ok(()));
                let selected = match layer {
                    AssignmentLayer::Normal => (key(target as u8), baseline),
                    AssignmentLayer::Hypershift => (baseline, key(target as u8)),
                };
                assert_eq!((device.normal, device.alternate), selected);
                assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
                assert_eq!((device.normal, device.alternate), (baseline, baseline));
                let reference = [frames.next().unwrap(), frames.next().unwrap()];
                compare_set_frames(&device, &reference.join("\n"));
            }
        }
    }

    assert!(frames.next().is_none());
}

#[test]
fn base_layer_hold_and_restore_match_all_reference_selectors() {
    let buttons = NagaButton::SIX_KEY_SIDE
        .into_iter()
        .zip(SideButtonKey::ALL)
        .chain(
            NagaButton::TWELVE_KEY_SIDE
                .into_iter()
                .zip(SideButtonKey::ALL),
        );
    let mut frames = include_str!("fixtures/naga-wired-trigger-set-replay.hex").lines();

    for (button, baseline) in buttons {
        let hold = SideButtonAssignment::HoldSecondLayer;
        assert!(
            WiredSideButtonEdit::new(button, AssignmentLayer::Hypershift, baseline, hold).is_none()
        );
        assert!(
            WiredSideButtonEdit::new(button, AssignmentLayer::Hypershift, hold, baseline).is_none()
        );
        let edit =
            WiredSideButtonEdit::new(button, AssignmentLayer::Normal, baseline, hold).unwrap();
        let baseline = key(baseline as u8);
        let mut device = Device {
            selector: button.selector(),
            sideplate: WiredSideButtonEdit::sideplate_for(button).unwrap(),
            normal: baseline,
            alternate: baseline,
            ..Default::default()
        };
        assert_eq!(apply(&mut device, &edit), Ok(()));
        assert_eq!(
            (device.normal, device.alternate),
            (HOLD_SECOND_LAYER, baseline)
        );
        assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
        assert_eq!((device.normal, device.alternate), (baseline, baseline));
        let reference = [frames.next().unwrap(), frames.next().unwrap()];
        compare_set_frames(&device, &reference.join("\n"));
    }

    assert!(frames.next().is_none());
}

#[test]
fn click_and_disabled_assignments_match_the_reference_for_both_layers() {
    let buttons = NagaButton::SIX_KEY_SIDE
        .into_iter()
        .zip(SideButtonKey::ALL)
        .chain(
            NagaButton::TWELVE_KEY_SIDE
                .into_iter()
                .zip(SideButtonKey::ALL),
        );
    let actions = [
        (SideButtonAssignment::LeftClick, [1, 1, 1, 0, 0, 0, 0]),
        (SideButtonAssignment::RightClick, [1, 1, 2, 0, 0, 0, 0]),
        (SideButtonAssignment::MiddleClick, [1, 1, 3, 0, 0, 0, 0]),
        (SideButtonAssignment::Disabled, [0; 7]),
    ];
    let mut frames = include_str!("fixtures/naga-wired-click-set-replay.hex").lines();

    for (button, baseline) in buttons {
        let original = key(baseline as u8);
        for layer in [AssignmentLayer::Normal, AssignmentLayer::Hypershift] {
            for (target, report) in actions {
                let edit = WiredSideButtonEdit::new(button, layer, baseline, target).unwrap();
                let mut device = Device {
                    selector: button.selector(),
                    sideplate: WiredSideButtonEdit::sideplate_for(button).unwrap(),
                    normal: original,
                    alternate: original,
                    ..Default::default()
                };
                assert_eq!(apply(&mut device, &edit), Ok(()));
                let expected = match layer {
                    AssignmentLayer::Normal => (report, original),
                    AssignmentLayer::Hypershift => (original, report),
                };
                assert_eq!((device.normal, device.alternate), expected);
                assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
                assert_eq!((device.normal, device.alternate), (original, original));
                let reference = [frames.next().unwrap(), frames.next().unwrap()];
                compare_set_frames(&device, &reference.join("\n"));
            }
        }
    }

    assert!(frames.next().is_none());
}

#[test]
fn keyboard_chords_and_restores_match_the_reference_for_both_layers() {
    let buttons = NagaButton::SIX_KEY_SIDE
        .into_iter()
        .zip(SideButtonKey::ALL)
        .chain(
            NagaButton::TWELVE_KEY_SIDE
                .into_iter()
                .zip(SideButtonKey::ALL),
        );
    let masks = [1, 2, 4, 8, 16, 32, 64, 128, 33];
    let mut frames = include_str!("fixtures/naga-wired-modifier-set-replay.hex").lines();

    for (button, baseline) in buttons {
        let original = key(baseline as u8);
        for layer in [AssignmentLayer::Normal, AssignmentLayer::Hypershift] {
            for mask in masks {
                let target = SideButtonAssignment::keyboard(SideButtonKey::A, mask);
                let edit = WiredSideButtonEdit::new(button, layer, baseline, target).unwrap();
                let mut device = Device {
                    selector: button.selector(),
                    sideplate: WiredSideButtonEdit::sideplate_for(button).unwrap(),
                    normal: original,
                    alternate: original,
                    ..Default::default()
                };
                assert_eq!(apply(&mut device, &edit), Ok(()));
                let report = [2, 2, mask, 4, 0, 0, 0];
                let expected = match layer {
                    AssignmentLayer::Normal => (report, original),
                    AssignmentLayer::Hypershift => (original, report),
                };
                assert_eq!((device.normal, device.alternate), expected);
                assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
                assert_eq!((device.normal, device.alternate), (original, original));
                let reference = [frames.next().unwrap(), frames.next().unwrap()];
                compare_set_frames(&device, &reference.join("\n"));
            }
        }
    }

    assert!(frames.next().is_none());
}

#[test]
fn repeating_clicks_and_restores_match_the_reference_for_both_plates_and_layers() {
    let buttons = NagaButton::SIX_KEY_SIDE
        .into_iter()
        .zip(SideButtonKey::ALL)
        .chain(
            NagaButton::TWELVE_KEY_SIDE
                .into_iter()
                .zip(SideButtonKey::ALL),
        );
    let mut frames = include_str!("fixtures/naga-wired-repeat-click-set-replay.hex").lines();
    for (button, key) in buttons {
        let baseline = self::key(key as u8);
        for layer in [AssignmentLayer::Normal, AssignmentLayer::Hypershift] {
            for click in [
                SideButtonClick::Left,
                SideButtonClick::Right,
                SideButtonClick::Middle,
            ] {
                for rate in std::iter::once(SideButtonAssignment::DEFAULT_REPEAT_RATE)
                    .chain(SideButtonAssignment::REPEAT_RATES.filter_map(NonZeroU8::new))
                {
                    let mut device = Device {
                        selector: button.selector(),
                        sideplate: WiredSideButtonEdit::sideplate_for(button).unwrap(),
                        normal: baseline,
                        alternate: baseline,
                        ..Default::default()
                    };
                    let target = SideButtonAssignment::RepeatClick {
                        click,
                        per_second: rate,
                    };
                    let edit = WiredSideButtonEdit::new(button, layer, key, target).unwrap();
                    assert_eq!(apply(&mut device, &edit), Ok(()));
                    let [high, low] = (1000 / u16::from(rate.get())).to_be_bytes();
                    let expected = [14, 3, click as u8, high, low, 0, 0];
                    let (changed, retained) = if layer == AssignmentLayer::Normal {
                        (device.normal, device.alternate)
                    } else {
                        (device.alternate, device.normal)
                    };
                    assert_eq!((changed, retained), (expected, baseline));
                    assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
                    assert_eq!((device.normal, device.alternate), (baseline, baseline));
                    let reference = [frames.next().unwrap(), frames.next().unwrap()];
                    compare_set_frames(&device, &reference.join("\n"));
                }
            }
        }
    }
    assert!(frames.next().is_none());
}

#[test]
fn shared_mode_repeating_click_checks_both_banks_and_keeps_a_plain_left_click() {
    let repeat = SideButtonAssignment::RepeatClick {
        click: SideButtonClick::Left,
        per_second: NonZeroU8::new(9).unwrap(),
    };
    let edit = WiredSideButtonEdit::new(
        NagaButton::Side6,
        AssignmentLayer::Normal,
        SideButtonKey::Six,
        repeat,
    )
    .unwrap();
    let mut device = Device {
        button_banks: true,
        ..Default::default()
    };
    assert_eq!(apply(&mut device, &edit), Ok(()));
    assert_eq!(device.normal, [14, 3, 1, 0, 111, 0, 0]);
    assert_eq!(device.alternate, KEY_6);
    assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
    assert_eq!((device.normal, device.alternate), (KEY_6, KEY_6));

    let mut cross_layer = Device {
        button_banks: true,
        clobber_other_layer: true,
        ..Default::default()
    };
    assert_eq!(
        apply(&mut cross_layer, &edit),
        Err(ApplyError::Unconfirmed(
            ExchangeError::UnexpectedDeviceState
        ))
    );
    assert_eq!(cross_layer.sets.len(), 1);
    let mut last_left_click = Device {
        normal: [14, 3, 1, 0, 111, 0, 0],
        button_banks: true,
        backup_left_click: None,
        ..Default::default()
    };
    assert_eq!(
        apply(&mut last_left_click, &edit.restoration()),
        Err(ApplyError::BeforeWrite(
            ExchangeError::UnexpectedDeviceState
        ))
    );
    assert!(last_left_click.sets.is_empty());
}

#[test]
fn removing_left_click_requires_another_confirmed_assignment_on_that_layer() {
    let edit = WiredSideButtonEdit::new(
        NagaButton::Side6,
        AssignmentLayer::Normal,
        SideButtonAssignment::LeftClick,
        SideButtonAssignment::Disabled,
    )
    .unwrap();
    let mut device = Device {
        normal: LEFT_CLICK,
        backup_left_click: None,
        ..Default::default()
    };
    assert_eq!(
        apply(&mut device, &edit),
        Err(ApplyError::BeforeWrite(
            ExchangeError::UnexpectedDeviceState
        ))
    );
    assert!(device.sets.is_empty());

    device.backup_left_click = Some(NagaButton::Side5);
    assert_eq!(apply(&mut device, &edit), Ok(()));
    assert_eq!((device.normal, device.alternate), ([0; 7], KEY_6));
    assert_eq!(device.sets.len(), 1);

    let mut lost = Device {
        normal: LEFT_CLICK,
        lose_backup_after_edit: true,
        ..Default::default()
    };
    assert_eq!(
        apply(&mut lost, &edit),
        Err(ApplyError::Unconfirmed(
            ExchangeError::UnexpectedDeviceState
        ))
    );
    assert_eq!(lost.sets.len(), 1);
}

#[test]
fn uncorroborated_alias_and_stale_target_layer_fail_before_set() {
    for layer in [AssignmentLayer::Normal, AssignmentLayer::Hypershift] {
        let edit = WiredSideButtonEdit::new(
            NagaButton::Side6,
            layer,
            SideButtonKey::Six,
            SideButtonKey::Seven,
        )
        .unwrap();
        let mut alias = Device {
            alias: true,
            ..Default::default()
        };
        assert!(matches!(
            apply(&mut alias, &edit),
            Err(ApplyError::BeforeWrite(_))
        ));
        assert!(alias.sets.is_empty());
        let mut stale = Device::default();
        match layer {
            AssignmentLayer::Normal => stale.normal = KEY_7,
            AssignmentLayer::Hypershift => stale.alternate = KEY_7,
        }
        assert_eq!(apply(&mut stale, &edit), Err(ApplyError::BaselineChanged));
        assert!(stale.sets.is_empty());
    }
}

#[test]
fn shared_mode_with_matching_banks_verifies_one_edit_and_restore_per_layer() {
    for layer in [AssignmentLayer::Normal, AssignmentLayer::Hypershift] {
        let edit = WiredSideButtonEdit::new(
            NagaButton::Side6,
            layer,
            SideButtonKey::Six,
            SideButtonKey::Seven,
        )
        .unwrap();
        let mut device = Device {
            button_banks: true,
            ..Default::default()
        };
        assert_eq!(apply(&mut device, &edit), Ok(()));
        let expected = if layer == AssignmentLayer::Normal {
            (KEY_7, KEY_6)
        } else {
            (KEY_6, KEY_7)
        };
        assert_eq!((device.normal, device.alternate), expected);
        assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
        assert_eq!((device.normal, device.alternate), (KEY_6, KEY_6));
        assert_eq!(device.sets.len(), 2);
        assert!(
            device
                .sets
                .iter()
                .all(|frame| frame[10] == layer.selector())
        );
        if layer == AssignmentLayer::Normal {
            compare_set_frames(
                &device,
                include_str!("fixtures/naga-wired-side-button-set-replay.hex"),
            );
        }
    }
}

#[cfg(feature = "naga-side-button-wired-trial")]
#[test]
fn wired_trial_only_changes_the_normal_key_and_verifies_restoration() {
    let edit = WiredSideButtonEdit::key_six_to_seven();
    let trial = |device: &mut Device, edit: &WiredSideButtonEdit| {
        edit.apply_wired_trial(&mut Protocol25Encoder::default(), |report| {
            device.exchange(report)
        })
    };
    for (mut device, other_layer) in [
        (Device::default(), false),
        (
            Device {
                button_banks: true,
                repeat_bank_selector: true,
                ..Device::default()
            },
            false,
        ),
        (
            Device {
                button_banks: true,
                ..Device::default()
            },
            true,
        ),
    ] {
        let plan = if other_layer {
            WiredSideButtonEdit::new(
                NagaButton::Side6,
                AssignmentLayer::Hypershift,
                SideButtonKey::Six,
                SideButtonKey::Seven,
            )
            .unwrap()
        } else {
            WiredSideButtonEdit::key_six_to_seven()
        };
        assert!(trial(&mut device, &plan).is_err());
        assert!(device.sets.is_empty());
    }
    let mut device = Device {
        button_banks: true,
        ..Device::default()
    };
    assert_eq!(trial(&mut device, &edit), Ok(()));
    assert_eq!((device.normal, device.alternate), (KEY_7, KEY_6));
    assert_eq!(trial(&mut device, &edit.restoration()), Ok(()));
    assert_eq!((device.normal, device.alternate), (KEY_6, KEY_6));
    compare_set_frames(
        &device,
        include_str!("fixtures/naga-wired-side-button-set-replay.hex"),
    );
    let mut collateral = Device {
        button_banks: true,
        corrupt_other_button: true,
        ..Device::default()
    };
    assert!(matches!(
        trial(&mut collateral, &edit),
        Err(ApplyError::Unconfirmed(_))
    ));
    assert_eq!(collateral.sets.len(), 1);
}

#[cfg(feature = "naga-side-button-wired-trial")]
#[test]
fn wired_base_keys_match_the_pinned_frames_for_every_six_button_position() {
    let decode = |hex: &str| -> [u8; 90] {
        std::array::from_fn(|index| u8::from_str_radix(&hex[2 * index..2 * index + 2], 16).unwrap())
    };
    let lookup = |usage| {
        SideButtonKey::ALL
            .into_iter()
            .find(|key| *key as u8 == usage)
            .unwrap()
    };
    let mut cases = 0;
    for fixture in [
        include_str!("fixtures/naga-wired-base-key-set-replay.hex"),
        include_str!("fixtures/naga-wired-letter-set-replay.hex"),
    ] {
        let frames: Vec<_> = fixture.lines().collect();
        for pair in frames.chunks_exact(2) {
            let set = decode(pair[0]);
            let Some(button) = NagaButton::SIX_KEY_SIDE
                .into_iter()
                .find(|button| button.selector() == set[9])
            else {
                continue;
            };
            if set[10] != AssignmentLayer::Normal.selector() {
                continue;
            }
            let restore = decode(pair[1]);
            let baseline = lookup(restore[14]);
            let target = lookup(set[14]);
            let edit = WiredSideButtonEdit::new(button, AssignmentLayer::Normal, baseline, target)
                .unwrap();
            let alternate = key(SideButtonKey::Z as u8);
            let mut device = Device {
                selector: button.selector(),
                button_banks: true,
                normal: key(baseline as u8),
                alternate,
                ..Device::default()
            };
            let reverse = edit.restoration();
            for (plan, expected) in [(&edit, target), (&reverse, baseline)] {
                assert_eq!(
                    plan.apply_wired_trial(&mut Protocol25Encoder::default(), |report| device
                        .exchange(report)),
                    Ok(())
                );
                assert_eq!(
                    (device.normal, device.alternate),
                    (key(expected as u8), alternate)
                );
            }
            compare_set_frames(&device, &pair.join("\n"));
            cases += 1;
        }
        assert!(frames.len().is_multiple_of(2));
    }
    assert_eq!(cases, 222);
}

#[test]
fn shared_mode_verifies_trial_trigger_and_key_five_restoration() {
    let edit = WiredSideButtonEdit::new(
        NagaButton::Side5,
        AssignmentLayer::Normal,
        SideButtonKey::Five,
        SideButtonAssignment::HoldSecondLayer,
    )
    .unwrap();
    let mut device = Device {
        selector: NagaButton::Side5.selector(),
        normal: KEY_5,
        alternate: KEY_5,
        button_banks: true,
        ..Default::default()
    };
    assert_eq!(apply(&mut device, &edit), Ok(()));
    assert_eq!(device.normal, HOLD_SECOND_LAYER);
    assert_eq!(device.alternate, KEY_5);
    assert_eq!(apply(&mut device, &edit.restoration()), Ok(()));
    assert_eq!((device.normal, device.alternate), (KEY_5, KEY_5));
    compare_set_frames(
        &device,
        include_str!("fixtures/naga-wired-trigger-bank-set-replay.hex"),
    );
}

#[test]
fn banked_trial_trigger_requires_the_measured_baseline_and_single_trigger_scope() {
    for (baseline, normal, other_trigger, expected) in [
        (
            SideButtonKey::Five,
            KEY_6,
            false,
            ApplyError::BaselineChanged,
        ),
        (
            SideButtonKey::Six,
            KEY_6,
            false,
            ApplyError::BeforeWrite(ExchangeError::UnexpectedDeviceState),
        ),
        (
            SideButtonKey::Five,
            KEY_5,
            true,
            ApplyError::BeforeWrite(ExchangeError::UnexpectedDeviceState),
        ),
    ] {
        let edit = WiredSideButtonEdit::new(
            NagaButton::Side5,
            AssignmentLayer::Normal,
            baseline,
            SideButtonAssignment::HoldSecondLayer,
        )
        .unwrap();
        let mut device = Device {
            selector: NagaButton::Side5.selector(),
            normal,
            alternate: KEY_5,
            existing_other_trigger: other_trigger,
            button_banks: true,
            ..Default::default()
        };
        assert_eq!(apply(&mut device, &edit), Err(expected));
        assert!(device.sets.is_empty());
    }
}

#[test]
fn banked_edit_rejects_repeated_selectors_and_detects_collateral_changes() {
    let edit = WiredSideButtonEdit::key_six_to_seven();
    let mut repeated = Device {
        button_banks: true,
        repeat_bank_selector: true,
        ..Default::default()
    };
    assert!(matches!(
        apply(&mut repeated, &edit),
        Err(ApplyError::BeforeWrite(_))
    ));
    assert!(repeated.sets.is_empty());

    for mut device in [
        Device {
            button_banks: true,
            clobber_other_layer: true,
            ..Default::default()
        },
        Device {
            button_banks: true,
            corrupt_other_button: true,
            ..Default::default()
        },
        Device {
            button_banks: true,
            ignore_edit: true,
            ..Default::default()
        },
    ] {
        assert_eq!(
            apply(&mut device, &edit),
            Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState
            ))
        );
        assert_eq!(device.sets.len(), 1);
    }
}

#[test]
fn unsafe_or_unconfirmed_readback_never_issues_a_second_set() {
    for layer in [AssignmentLayer::Normal, AssignmentLayer::Hypershift] {
        let edit = WiredSideButtonEdit::new(
            NagaButton::Side6,
            layer,
            SideButtonKey::Six,
            SideButtonKey::Seven,
        )
        .unwrap();
        for mut device in [
            Device {
                ignore_edit: true,
                ..Default::default()
            },
            Device {
                clobber_other_layer: true,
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
}
