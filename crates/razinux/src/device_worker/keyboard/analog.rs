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
    Actuation, RapidTrigger,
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
    let (edition, observed, staged) = match &request.action {
        Action::ApplyActuation { draft } => (
            draft.edition,
            draft.observed,
            StagedEdit::new(
                baseline.snapshot,
                Actuation {
                    selector: draft.selector,
                    actuation: draft.actuation,
                    release: draft.release,
                },
            ),
        ),
        Action::ApplyRapidTrigger { draft } => (
            draft.edition,
            draft.observed,
            StagedEdit::new_rapid_trigger(
                baseline.snapshot,
                RapidTrigger {
                    selector: draft.selector,
                    enabled: draft.enabled.into(),
                    up_sensitivity: draft.up_sensitivity,
                    down_sensitivity: draft.down_sensitivity,
                },
            ),
        ),
        Action::ReadAnalog => return Ok(Outcome::ReadAnalog { analog: before }),
        _ => return Err("Expected an analog keyboard operation".into()),
    };
    if edition != before.edition || observed != before.observed {
        return Ok(Outcome::StaleBaseline);
    }
    let edit = staged.map_err(|error| format!("Cannot stage analog change: {error:?}"))?;
    let outcome = match session.apply_huntsman_analog_edit(parent, baseline.edition, &edit) {
        Ok(result) => match observe(&scope, &result) {
            Some(analog) if matches!(request.action, Action::ApplyRapidTrigger { .. }) => {
                Outcome::RapidTriggerApplied { analog }
            }
            Some(analog) => Outcome::ActuationApplied { analog },
            None => Outcome::Unconfirmed {
                message: "Analog readback did not cover the reported layout".into(),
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
