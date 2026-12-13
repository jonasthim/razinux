use super::{WirePair, analog_frames, exchange, patch_reply};
use razinux_protocol::{
    frame25::Protocol25Encoder,
    keyboard25::profile_selection::{
        ApplyError, Inventory, ReadError, StageError, StagedSelection, read_with_transport,
    },
};

fn capture() -> [WirePair; 18] {
    analog_frames(include_str!(
        "../fixtures/huntsman-onboard-selection-replay.hex"
    ))
    .try_into()
    .unwrap()
}

fn read(trace: &[WirePair]) -> Result<Inventory, ReadError<()>> {
    let mut trace = trace.iter();
    let result = read_with_transport(&mut Protocol25Encoder::default(), |request| {
        Ok::<_, ()>(exchange(trace.next().unwrap(), request))
    });
    assert!(trace.next().is_none());
    result
}

fn apply(
    selection: &StagedSelection,
    trace: impl IntoIterator<Item = WirePair>,
) -> Result<Inventory, ApplyError<()>> {
    let mut trace = trace.into_iter();
    let result = selection.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
        Ok::<_, ()>(exchange(&trace.next().unwrap(), request))
    });
    assert!(trace.next().is_none());
    result
}

fn verify_selection_and_restore(
    capture: &[WirePair; 18],
    slots: [u8; 3],
    original: u8,
    destination: u8,
) {
    let baseline = read(&capture[..4]).unwrap();
    assert_eq!(baseline.capacity(), 5);
    assert_eq!(
        baseline
            .slots()
            .iter()
            .map(|slot| slot.get())
            .collect::<Vec<_>>(),
        slots
    );
    assert_eq!(baseline.active().get(), original);

    let selection = StagedSelection::new(baseline, destination.try_into().unwrap()).unwrap();
    let selected = apply(&selection, capture[..9].iter().copied()).unwrap();
    assert_eq!(selected.active().get(), destination);

    let restore = StagedSelection::new(selected, original.try_into().unwrap()).unwrap();
    assert_eq!(
        apply(&restore, capture[5..14].iter().copied()).unwrap(),
        read(&capture[..4]).unwrap()
    );
}

#[test]
fn selects_and_restores_a_sparse_huntsman_slot_inventory() {
    verify_selection_and_restore(&capture(), [1, 3, 5], 3, 5);
}

#[test]
fn blackwidow_uses_the_same_catalogue_and_verification() {
    let blackwidow: [WirePair; 18] = analog_frames(include_str!(
        "../fixtures/blackwidow-onboard-selection-replay.hex"
    ))
    .try_into()
    .unwrap();
    verify_selection_and_restore(&blackwidow, [1, 2, 4], 2, 4);
    let selection =
        StagedSelection::new(read(&blackwidow[..4]).unwrap(), 4.try_into().unwrap()).unwrap();
    assert_eq!(
        apply(
            &selection,
            blackwidow[..5].iter().chain(&blackwidow[14..18]).copied(),
        ),
        Err(ApplyError::ReadbackMismatch)
    );
}

#[test]
fn stale_draft_stops_before_selecting_and_wrong_acknowledgement_is_unconfirmed() {
    let mut capture = capture();
    let selection =
        StagedSelection::new(read(&capture[..4]).unwrap(), 5.try_into().unwrap()).unwrap();
    assert_eq!(
        apply(&selection, capture[5..9].iter().copied()),
        Err(ApplyError::BaselineChanged)
    );
    patch_reply(&mut capture[4].1, 8, 3);
    assert_eq!(
        apply(&selection, capture[..5].iter().copied()),
        Err(ApplyError::UnexpectedAcknowledgement(3))
    );
}

#[test]
fn successful_acknowledgement_requires_active_slot_and_unchanged_catalogue() {
    let capture = capture();
    let selection =
        StagedSelection::new(read(&capture[..4]).unwrap(), 5.try_into().unwrap()).unwrap();
    let mut changed_list: [WirePair; 4] = capture[5..9].try_into().unwrap();
    patch_reply(&mut changed_list[2].1, 9, 2);
    for readback in [&capture[14..18], &changed_list] {
        assert_eq!(
            apply(&selection, capture[..5].iter().chain(readback).copied()),
            Err(ApplyError::ReadbackMismatch)
        );
    }
}

#[test]
fn malformed_catalogues_do_not_produce_selectable_slots() {
    let mut capture = capture();
    patch_reply(&mut capture[3].1, 8, 4);
    assert_eq!(read(&capture[..4]), Err(ReadError::ActiveSlotNotListed(4)));

    patch_reply(&mut capture[2].1, 10, 1);
    assert_eq!(read(&capture[..3]), Err(ReadError::DuplicateSelector(1)));
    patch_reply(&mut capture[2].1, 8, 2);
    assert_eq!(
        read(&capture[..3]),
        Err(ReadError::ListCount {
            count: 3,
            reported: 2
        })
    );
    patch_reply(&mut capture[2].1, 8, 3);
    patch_reply(&mut capture[2].1, 5, 2);
    assert_eq!(
        read(&capture[..3]),
        Err(ReadError::PayloadLength {
            command: 0x81,
            actual: 2
        })
    );
    patch_reply(&mut capture[0].1, 8, 2);
    assert_eq!(
        read(&capture[..2]),
        Err(ReadError::CountExceedsCapacity {
            count: 3,
            capacity: 2
        })
    );
}

#[test]
fn only_an_occupied_inactive_slot_can_be_staged() {
    let capture = capture();
    let active = 3.try_into().unwrap();
    let unavailable = 2.try_into().unwrap();
    assert_eq!(
        StagedSelection::new(read(&capture[..4]).unwrap(), active).unwrap_err(),
        StageError::Unchanged
    );
    assert_eq!(
        StagedSelection::new(read(&capture[..4]).unwrap(), unavailable).unwrap_err(),
        StageError::SlotNotListed(unavailable)
    );
}
