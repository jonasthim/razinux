//! Guarded single-pair Snap Tap operations for the isolated keyboard slot.

use super::slot_digest;
use razinux_core::ipc::keyboard_slot::{
    Action, Outcome, Request, SlotSelection, SnapTapObservation,
};
use razinux_platform::hid::{
    DiagnosticError, DiagnosticSession, HuntsmanSnapTapSlot, KeyboardSnapTapApplyError,
    UsbParentObservation,
};
use razinux_protocol::keyboard25::huntsman_snap_tap::{ApplyError, StagedEdit};
use sha2::{Digest, Sha256};

pub(super) fn perform(
    session: &mut DiagnosticSession,
    parent: &UsbParentObservation,
    mut scope: Sha256,
    request: &Request,
) -> Result<Outcome, String> {
    let SlotSelection::Reported(selection) = &request.selection else {
        return Err("Snap Tap requires a reported keyboard layout".into());
    };
    scope.update(b"huntsman-snap-tap");
    let baseline = session
        .read_huntsman_snap_tap_slot(parent, selection.slot)
        .map_err(|error| format!("Snap Tap observation failed: {error:?}"))?;
    let before = observe(&scope, &baseline);
    let Action::ApplySnapTap { draft } = &request.action else {
        return Ok(Outcome::ReadSnapTap { snap_tap: before });
    };
    if draft.edition != before.edition || draft.observed != before.observed {
        return Ok(Outcome::StaleBaseline);
    }
    if draft.settings == before.settings {
        return Ok(Outcome::SnapTapUnchanged { snap_tap: before });
    }
    let catalogue = selection
        .model
        .key_catalogue(before.edition.keyboard_layout)
        .ok_or("Snap Tap requires a mapped keyboard layout")?;
    let selectors: Vec<_> = catalogue.keys.iter().map(|key| key.selector).collect();
    let edit = StagedEdit::new(baseline.snapshot, draft.settings, &selectors)
        .map_err(|error| format!("Cannot stage Snap Tap change: {error:?}"))?;
    let outcome = match session.apply_huntsman_snap_tap_edit(parent, before.edition, &edit) {
        Ok(result) => Outcome::SnapTapApplied {
            snap_tap: observe(&scope, &result),
        },
        Err(KeyboardSnapTapApplyError::Edit(
            ApplyError::BaselineChanged
            | ApplyError::BeforeWriteGuard(DiagnosticError::KeyboardEditionChanged { .. }),
        )) => Outcome::StaleBaseline,
        Err(
            error @ (KeyboardSnapTapApplyError::Admission(_)
            | KeyboardSnapTapApplyError::Edit(
                ApplyError::BaselineRead(_) | ApplyError::BeforeWriteGuard(_),
            )),
        ) => Outcome::BeforeWrite {
            message: format!("{error:?}"),
        },
        Err(error) => Outcome::Unconfirmed {
            message: format!("{error:?}"),
        },
    };
    Ok(outcome)
}

fn observe(scope: &Sha256, observation: &HuntsmanSnapTapSlot) -> SnapTapObservation {
    let metadata = observation.snapshot.metadata();
    let settings = observation.snapshot.settings();
    let edition = observation.edition;
    let [first, second] = settings.keys;
    SnapTapObservation {
        slot: metadata.slot(),
        edition,
        observed: slot_digest(
            scope,
            metadata,
            Some(edition),
            &[u8::from(settings.enabled), first, second],
        ),
        settings,
    }
}
