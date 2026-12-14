//! Guarded analog operations on the isolated keyboard slot transport.

use super::slot_digest;
use razinux_core::ipc::keyboard_slot::{
    Action, AnalogObservation, Outcome, Request, SlotSelection,
};
use razinux_platform::hid::{
    DiagnosticError, DiagnosticSession, HuntsmanAnalogSlot, KeyboardActuationApplyError,
    UsbParentObservation,
};
use razinux_protocol::keyboard25::huntsman_actuation::{
    Actuation,
    edit::{ApplyError, StagedEdit},
};
use sha2::{Digest, Sha256};

pub(super) fn perform(
    session: &mut DiagnosticSession,
    parent: &UsbParentObservation,
    mut scope: Sha256,
    request: &Request,
) -> Result<Outcome, String> {
    let SlotSelection::Reported(selection) = &request.selection else {
        return Err("Analog settings require a reported keyboard layout".into());
    };
    scope.update(b"huntsman-analog-slot");
    let baseline = session
        .read_huntsman_analog_slot(parent, selection.slot)
        .map_err(|error| format!("Keyboard analog observation failed: {error:?}"))?;
    let before = observe(&scope, &baseline)
        .ok_or("Keyboard analog observation did not cover the reported layout")?;
    let Action::ApplyActuation { draft } = &request.action else {
        return Ok(Outcome::ReadAnalog { analog: before });
    };
    if draft.edition != before.edition || draft.observed != before.observed {
        return Ok(Outcome::StaleBaseline);
    }
    let target = Actuation {
        selector: draft.selector,
        actuation: draft.actuation,
        release: draft.release,
    };
    let edit = StagedEdit::new(baseline.snapshot, target)
        .map_err(|error| format!("Cannot stage actuation change: {error:?}"))?;
    let outcome = match session.apply_huntsman_analog_edit(parent, baseline.edition, &edit) {
        Ok(result) => match observe(&scope, &result) {
            Some(analog) => Outcome::ActuationApplied { analog },
            None => Outcome::Unconfirmed {
                message: "Actuation readback did not cover the reported layout".into(),
            },
        },
        Err(KeyboardActuationApplyError::Edit(
            ApplyError::BaselineChanged
            | ApplyError::BeforeWriteGuard(DiagnosticError::KeyboardEditionChanged { .. }),
        )) => Outcome::StaleBaseline,
        Err(
            error @ (KeyboardActuationApplyError::Admission(_)
            | KeyboardActuationApplyError::Edit(
                ApplyError::BaselineRead(_)
                | ApplyError::BeforeWriteGuard(_)
                | ApplyError::Encode(_),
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

fn observe(scope: &Sha256, observation: &HuntsmanAnalogSlot) -> Option<AnalogObservation> {
    let snapshot = &observation.snapshot;
    let edition = observation.edition;
    AnalogObservation::from_snapshot(edition, snapshot, |bytes| {
        slot_digest(scope, &snapshot.metadata, Some(edition), bytes)
    })
}
