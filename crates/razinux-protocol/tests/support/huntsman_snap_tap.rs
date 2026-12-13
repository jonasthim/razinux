use super::{WirePair, analog_frames, exchange, metadata_frames, patch_reply, with_metadata};
use razinux_protocol::{
    frame25::Protocol25Encoder,
    keyboard25::huntsman_snap_tap::{
        ApplyError, ReadError, Settings, Snapshot, StageError, StagedEdit, read_with_transport,
    },
};

const DISABLED: Settings = Settings {
    enabled: false,
    keys: [30, 31],
};
const ENABLED: Settings = Settings {
    enabled: true,
    keys: DISABLED.keys,
};

fn capture() -> [WirePair; 6] {
    analog_frames(include_str!("../fixtures/huntsman-snap-tap-replay.hex"))
        .try_into()
        .unwrap()
}

fn slot_read(pair: WirePair) -> Vec<WirePair> {
    with_metadata(&[pair], "baseline")
}

fn snapshot(pair: WirePair) -> Snapshot {
    let mut frames = slot_read(pair).into_iter();
    let observed = read_with_transport(
        3.try_into().unwrap(),
        &mut Protocol25Encoder::default(),
        |request| Ok::<_, ()>(exchange(&frames.next().unwrap(), request)),
    )
    .unwrap();
    assert!(frames.next().is_none());
    observed
}

fn apply(
    edit: &StagedEdit,
    frames: impl IntoIterator<Item = WirePair>,
) -> Result<Snapshot, ApplyError<()>> {
    let mut frames = frames.into_iter();
    let outcome = edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
        Ok::<_, ()>(exchange(&frames.next().unwrap(), request))
    });
    assert!(frames.next().is_none());
    outcome
}

#[test]
fn enables_and_restores_the_ordered_pair_in_the_selected_slot() {
    let [get_disabled, enable, get_enabled, disable, get_restored, _] = capture();
    let before = snapshot(get_disabled);
    assert_eq!(before.metadata().slot().get(), 3);
    assert_eq!(before.settings(), DISABLED);

    let edit = StagedEdit::new(before, ENABLED, &ENABLED.keys).unwrap();
    let enabled = apply(
        &edit,
        slot_read(get_disabled)
            .into_iter()
            .chain([enable])
            .chain(slot_read(get_enabled)),
    )
    .unwrap();
    assert_eq!(enabled.settings(), ENABLED);

    let restore = StagedEdit::new(enabled, DISABLED, &[]).unwrap();
    let restored = apply(
        &restore,
        slot_read(get_enabled)
            .into_iter()
            .chain([disable])
            .chain(slot_read(get_restored)),
    )
    .unwrap();
    assert_eq!(restored, snapshot(get_disabled));
}

#[test]
fn replaces_an_enabled_pair_and_refuses_a_stale_pair_readback() {
    let pairs: [WirePair; 6] = analog_frames(include_str!(
        "../fixtures/huntsman-snap-tap-pair-replay.hex"
    ))
    .try_into()
    .unwrap();
    let [
        get_original,
        change,
        get_updated,
        restore,
        get_restored,
        stale,
    ] = pairs;
    let target = Settings {
        enabled: true,
        keys: [30, 32],
    };
    let edit = StagedEdit::new(snapshot(get_original), target, &[30, 31, 32]).unwrap();
    let apply_pair = |readback| {
        apply(
            &edit,
            slot_read(get_original)
                .into_iter()
                .chain([change])
                .chain(slot_read(readback)),
        )
    };
    assert_eq!(apply_pair(stale), Err(ApplyError::ReadbackMismatch));
    let applied = apply_pair(get_updated).unwrap();
    assert_eq!(applied.settings(), target);

    let revert = StagedEdit::new(applied, ENABLED, &[30, 31, 32]).unwrap();
    let restored = apply(
        &revert,
        slot_read(get_updated)
            .into_iter()
            .chain([restore])
            .chain(slot_read(get_restored)),
    )
    .unwrap();
    assert_eq!(restored, snapshot(get_original));
}

#[test]
fn changed_baseline_and_wrong_acknowledgement_stop_the_edit() {
    let [get_disabled, mut enable, get_enabled, ..] = capture();
    let edit = StagedEdit::new(snapshot(get_disabled), ENABLED, &ENABLED.keys).unwrap();
    assert_eq!(
        apply(&edit, slot_read(get_enabled)),
        Err(ApplyError::BaselineChanged)
    );

    patch_reply(&mut enable.1, 8, 4);
    assert_eq!(
        apply(&edit, slot_read(get_disabled).into_iter().chain([enable])),
        Err(ApplyError::UnexpectedAcknowledgement)
    );
}

#[test]
fn acknowledged_edit_requires_matching_settings_and_metadata_in_a_fresh_read() {
    let [get_disabled, enable, mut reversed, _, _, stale] = capture();
    let edit = StagedEdit::new(snapshot(get_disabled), ENABLED, &ENABLED.keys).unwrap();
    patch_reply(&mut reversed.1, 10, 31);
    patch_reply(&mut reversed.1, 11, 30);
    let mut different_profile = metadata_frames("edited");
    different_profile.push(capture()[2]);
    different_profile.extend(metadata_frames("edited"));
    for readback in [slot_read(stale), slot_read(reversed), different_profile] {
        assert_eq!(
            apply(
                &edit,
                slot_read(get_disabled)
                    .into_iter()
                    .chain([enable])
                    .chain(readback),
            ),
            Err(ApplyError::ReadbackMismatch)
        );
    }
}

#[test]
fn getter_rejects_another_slot_and_an_invalid_enable_byte() {
    let [mut wrong_slot, _, mut invalid_enable, ..] = capture();
    patch_reply(&mut wrong_slot.1, 8, 4);
    patch_reply(&mut invalid_enable.1, 9, 2);
    for (pair, error) in [
        (wrong_slot, ReadError::UnexpectedSlot(4)),
        (invalid_enable, ReadError::InvalidEnable(2)),
    ] {
        let mut frames = metadata_frames("baseline").into_iter().chain([pair]);
        let read = read_with_transport(
            3.try_into().unwrap(),
            &mut Protocol25Encoder::default(),
            |request| Ok::<_, ()>(exchange(&frames.next().unwrap(), request)),
        );
        assert_eq!(read, Err(error));
        assert!(frames.next().is_none());
    }
}

#[test]
fn staging_rejects_unchanged_unmapped_and_duplicate_pairs() {
    let [get_disabled, ..] = capture();
    for (target, error) in [
        (DISABLED, StageError::Unchanged),
        (
            Settings {
                enabled: true,
                keys: [30, 30],
            },
            StageError::DuplicateSelector(30),
        ),
        (
            Settings {
                enabled: true,
                keys: [30, 32],
            },
            StageError::UnmappedSelector(32),
        ),
        (
            Settings {
                enabled: true,
                keys: [30, 255],
            },
            StageError::UnmappedSelector(255),
        ),
    ] {
        assert_eq!(
            StagedEdit::new(snapshot(get_disabled), target, &[30, 31, 255]).unwrap_err(),
            error
        );
    }
}
