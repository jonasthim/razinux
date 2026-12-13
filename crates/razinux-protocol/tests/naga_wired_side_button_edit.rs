#![cfg(feature = "naga-side-button-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::{
        AssignmentLayer, NagaButton,
        wired_edit::{ApplyError, ExchangeError},
        wired_side_button_edit::{SideButtonAssignment, SideButtonKey, WiredSideButtonEdit},
    },
};

const KEY_6: [u8; 7] = key(0x23);
const KEY_7: [u8; 7] = key(0x24);
const LEFT_CLICK: [u8; 7] = [1, 1, 1, 0, 0, 0, 0];
const HOLD_SECOND_LAYER: [u8; 7] = [12, 1, 1, 0, 0, 0, 0];
const SET_ASSIGNMENT: [u8; 2] = [2, 0x0c];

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
        let payload = match (frame[6], frame[7]) {
            (0, 0x81) => vec![2, 1],
            (0, 0x84) => vec![0, 0],
            (5, 0x84) => vec![self.active],
            (0, 0xb9) => vec![self.sideplate],
            (2, 0x8c) => {
                assert_eq!(frame[8], 1);
                let selector = frame[9];
                let requested = frame[10];
                assert!(requested <= 1);
                let reported = if self.alias { 1 } else { requested };
                let assignment = if selector == self.selector {
                    if reported == 0 {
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
            (2, 0x0c) => {
                let layer = frame[10];
                assert!(layer <= 1);
                assert_eq!(frame[5..11], [10, 2, 0x0c, 1, self.selector, layer]);
                let assignment: [u8; 7] = frame[11..18].try_into().unwrap();
                assert!(
                    matches!(
                        assignment,
                        [0, 0, 0, 0, 0, 0, 0] | [1, 1, 1..=3, 0, 0, 0, 0] | [2, 2, _, _, 0, 0, 0]
                    ) || (layer == 0 && assignment == HOLD_SECOND_LAYER)
                );
                self.sets.push(*frame);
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
fn physical_alias_and_stale_target_layer_fail_before_set() {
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
        assert_eq!(
            apply(&mut alias, &edit),
            Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState
            ))
        );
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
