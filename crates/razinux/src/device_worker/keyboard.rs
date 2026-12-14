//! Private device worker boundary for the isolated keyboard slot lab.

use super::{
    client::{command as worker_command, exchange_until},
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::UsbConnection,
    ipc::keyboard_slot::{Action, KeyboardEdition, Observation, Outcome, Request, SlotSelection},
};
use razinux_platform::hid::{
    ControlToken, DiagnosticError, DiagnosticSession, KeyboardSlotApplyError,
    discover_naga_controls,
};
use razinux_protocol::{
    keyboard25::onboard_edit::{
        ApplyError,
        snapshot::{SlotEditError, SlotEditOutcome, SlotSnapshot},
    },
    profiles25::ProfileMetadata,
};
use razinux_service::isolated_worker::{MAX_BODY, WorkerPool};
use sha2::{Digest, Sha256};
use std::{
    env,
    ffi::OsStr,
    io::{self, Read},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

mod analog;
mod snap_tap;

pub(super) fn execute(
    expected: &ControlToken,
    runtime: &Path,
    request: &Request,
) -> Result<Outcome, String> {
    let apply = request.is_apply();
    match perform(expected, runtime, request) {
        Err(message) if apply => Ok(Outcome::BeforeWrite {
            message: message.chars().take(256).collect(),
        }),
        result => result,
    }
}

fn perform(expected: &ControlToken, runtime: &Path, request: &Request) -> Result<Outcome, String> {
    request.validate()?;
    let candidate = discover_naga_controls()
        .map_err(|error| error.to_string())?
        .into_iter()
        .find(|candidate| candidate.token() == *expected)
        .ok_or("Selected lab control generation has disappeared")?;
    let parent = candidate.usb_parent().map_err(|error| error.to_string())?;
    let mut session =
        DiagnosticSession::open(&candidate, runtime).map_err(|error| format!("{error:?}"))?;
    let mut scope = Sha256::new();
    scope.update(serde_json::to_vec(expected).map_err(|error| error.to_string())?);
    scope.update(serde_json::to_vec(&parent).map_err(|error| error.to_string())?);
    scope.update(serde_json::to_vec(&request.selection).map_err(|error| error.to_string())?);
    if matches!(
        request.action,
        Action::ReadAnalog | Action::ApplyActuation { .. } | Action::ApplyRapidTrigger { .. }
    ) {
        return analog::perform(&mut session, &parent, scope, request);
    }
    if matches!(
        request.action,
        Action::ReadSnapTap | Action::ApplySnapTap { .. }
    ) {
        return snap_tap::perform(&mut session, &parent, scope, request);
    }
    let (plan, baseline, edition) = match &request.selection {
        SlotSelection::Explicit(selection) => {
            let plan = selection.plan()?;
            let baseline = session
                .read_keyboard_slot(&parent, &plan)
                .map_err(|error| format!("Keyboard slot observation failed: {error:?}"))?;
            (plan, baseline, None)
        }
        SlotSelection::Reported(selection) => {
            let result = session
                .read_keyboard_model_slot(&parent, selection.model, selection.slot)
                .map_err(|error| format!("Keyboard edition slot observation failed: {error:?}"))?;
            let plan = selection
                .model
                .slot_read(result.edition.keyboard_layout, selection.slot)
                .ok_or("Unsupported observed keyboard layout")?;
            (plan, result.snapshot, Some(result.edition))
        }
    };
    let observation = observe(&scope, &baseline, edition);
    match &request.action {
        Action::Read => Ok(Outcome::Read { slot: observation }),
        Action::ReadAnalog | Action::ApplyActuation { .. } | Action::ApplyRapidTrigger { .. } => {
            unreachable!("Analog operations return before reading assignments")
        }
        Action::ReadSnapTap | Action::ApplySnapTap { .. } => {
            unreachable!("Snap Tap operations return before reading assignments")
        }
        Action::Apply {
            observed,
            edition: expected_edition,
            layout,
            key_id,
            layer,
            usage,
        } => {
            if edition != *expected_edition || observation.observed != *observed {
                return Ok(Outcome::StaleBaseline);
            }
            let catalogue_mapping = match (&request.selection, edition, layout) {
                (SlotSelection::Reported(selection), Some(report), None) => selection
                    .model
                    .key_catalogue(report.keyboard_layout)
                    .map(|catalogue| catalogue.assignment_mapping()),
                _ => None,
            };
            let layout = layout
                .as_ref()
                .or(catalogue_mapping.as_ref())
                .ok_or("Verified keyboard mapping is unavailable")?;
            let edit = baseline
                .stage_plain_key_edit(layout, *key_id, *layer, *usage)
                .map_err(|error| format!("Cannot stage keyboard slot edit: {error:?}"))?;
            Ok(
                match session.apply_keyboard_slot_edit(&parent, &plan, &edit, edition) {
                    Ok(result) => {
                        let slot = observe(&scope, &result.readback, edition);
                        match result.outcome {
                            SlotEditOutcome::Applied => Outcome::Applied { slot },
                            SlotEditOutcome::RefusedUnchanged => Outcome::RefusedUnchanged { slot },
                        }
                    }
                    Err(KeyboardSlotApplyError::Edit(
                        SlotEditError::StaleBaseline
                        | SlotEditError::BeforeWriteGuard(DiagnosticError::KeyboardEditionChanged {
                            ..
                        }),
                    )) => Outcome::StaleBaseline,
                    Err(
                        error @ (KeyboardSlotApplyError::Admission(_)
                        | KeyboardSlotApplyError::Edit(
                            SlotEditError::WrongSlot
                            | SlotEditError::BeforeWriteGuard(_)
                            | SlotEditError::Before(_)
                            | SlotEditError::Edit(
                                ApplyError::BeforeKeyWrite(_) | ApplyError::MetadataBaseline(_),
                            ),
                        )),
                    ) => Outcome::BeforeWrite {
                        message: format!("{error:?}"),
                    },
                    Err(error) => Outcome::Unconfirmed {
                        message: format!("{error:?}"),
                    },
                },
            )
        }
    }
}

fn observe(
    scope: &Sha256,
    snapshot: &SlotSnapshot,
    edition: Option<KeyboardEdition>,
) -> Observation {
    Observation::from_snapshot(snapshot, edition, |bytes| {
        slot_digest(scope, &snapshot.metadata, edition, bytes)
    })
}

fn slot_digest(
    scope: &Sha256,
    metadata: &ProfileMetadata,
    edition: Option<KeyboardEdition>,
    bytes: &[u8],
) -> [u8; 32] {
    let mut digest = scope.clone();
    if let Some(report) = edition {
        digest.update([report.keyboard_layout, report.edition, report.firmware_id]);
    }
    digest.update(metadata.as_bytes());
    for size in metadata.reported_sizes() {
        digest.update(size.to_be_bytes());
    }
    digest.update(bytes);
    digest.finalize().into()
}

pub(crate) fn for_connection(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    request: &Request,
    cancel: &AtomicBool,
) -> Result<Outcome, String> {
    let result = super::dpi::Target::keyboard_lab_token(connection)
        .and_then(|expected| exchange(pool, runtime, expected, request.clone(), cancel));
    match result {
        Err(message) if request.is_apply() => Ok(Outcome::BeforeWrite { message }),
        result => result,
    }
}

fn exchange(
    pool: &WorkerPool,
    runtime: &Path,
    expected: ControlToken,
    request: Request,
    cancel: &AtomicBool,
) -> Result<Outcome, String> {
    request.validate()?;
    let apply = request.is_apply();
    let deadline = Instant::now() + Duration::from_secs(if apply { 30 } else { 15 });
    let generation = expected.generation_key();
    let operation = Operation::KeyboardSlotLab {
        expected,
        runtime: runtime.into(),
        request: Box::new(request),
    };
    if serde_json::to_vec(&operation)
        .map_err(|e| e.to_string())?
        .len()
        > MAX_BODY
    {
        return Err("Keyboard slot request exceeds the worker message limit".into());
    }
    let mut worker = pool
        .spawn(&generation, worker_command()?)
        .map_err(|e| e.to_string())?;
    match exchange_until(
        &mut worker,
        &Operation::Hello {},
        deadline.min(Instant::now() + Duration::from_secs(2)),
        cancel,
    )? {
        Reply::Hello {
            parent_pid,
            termination_guard: true,
        } if parent_pid == std::process::id() => {}
        _ => return Err("Device worker parent guard not confirmed".into()),
    }

    let result = (|| {
        let Reply::KeyboardSlotLab { outcome } =
            exchange_until(&mut worker, &operation, deadline, cancel)?
        else {
            return Err("Invalid keyboard slot worker reply".to_owned());
        };
        let Operation::KeyboardSlotLab { request, .. } = &operation else {
            unreachable!("launched a keyboard slot worker request")
        };
        if !outcome.matches_request(request) {
            return Err("Keyboard slot worker reply does not match the request".to_owned());
        }
        worker
            .finish_one_shot(deadline, cancel)
            .map_err(|e| e.to_string())?;
        Ok(outcome)
    })();
    match result {
        Err(message) if apply => Ok(Outcome::Unconfirmed { message }),
        result => result,
    }
}

/// Explicit opt-in entry point for the isolated USB acceptance fixture.
pub(crate) fn command(node: &OsStr) -> ExitCode {
    let result = (|| {
        let runtime = env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .ok_or("An absolute XDG_RUNTIME_DIR is required")?;
        let candidate = discover_naga_controls()
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|entry| entry.path().to_bytes() == node.as_bytes())
            .ok_or("Selected lab control interface is unavailable")?;
        let mut bytes = Vec::new();
        io::stdin()
            .take((MAX_BODY + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > MAX_BODY {
            return Err("Keyboard slot request exceeds the worker message limit".into());
        }
        let request = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let pool = WorkerPool::new(1).map_err(|e| e.to_string())?;
        let outcome = exchange(
            &pool,
            &runtime,
            candidate.token(),
            request,
            &AtomicBool::new(false),
        )?;
        serde_json::to_string(&outcome).map_err(|e| e.to_string())
    })();
    match result {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn maximum_slot_observation_fits_worker_frame() {
        let response = json!({
            "result": "keyboard_slot_lab",
            "outcome": {
                "state": "refused_unchanged",
                "slot": {
                    "slot": 255,
                    "observed": vec![255; 32],
                    "assignments": "A".repeat(300 * 12),
                }
            }
        });
        let packet = serde_json::to_vec(&response).unwrap();
        assert!(packet.len() <= MAX_BODY);
        assert!(matches!(
            serde_json::from_slice::<Reply>(&packet).unwrap(),
            Reply::KeyboardSlotLab { .. }
        ));
    }

    #[test]
    fn pinned_keyboard_apply_requests_fit_worker_frame() {
        let fixtures: Vec<Value> = serde_json::from_str(include_str!(
            "../../../razinux-protocol/tests/fixtures/keyboard-slot-mappings.json"
        ))
        .unwrap();
        for fixture in fixtures {
            let request = serde_json::from_value(json!({
                "selection": {
                    "slot": 3,
                    "strategy": if fixture["product"] == 647 { "single" } else { "batch" },
                    "button_ids": fixture["button_ids"],
                    "ignored_normal": fixture["ignored_normal"],
                    "ignored_hypershift": fixture["ignored_hypershift"]
                },
                "action": {
                    "operation": "apply",
                    "observed": vec![255; 32],
                    "layout": fixture["layout"],
                    "key_id": 31,
                    "layer": "normal",
                    "usage": 7
                }
            }))
            .unwrap();
            let operation = Operation::KeyboardSlotLab {
                expected: ControlToken {
                    product_id: 0x008f,
                    node: "/dev/hidraw255".into(),
                    sysfs_target: "/sys/devices/platform/dummy_hcd.0/usb1/1-1/1-1:1.0/0003:1532:008F.0001/hidraw/hidraw255".into(),
                    node_identity: (u64::MAX, u64::MAX, u64::MAX),
                    sysfs_identity: (u64::MAX, u64::MAX),
                },
                runtime: "/run/user/1000/razinux-acceptance".into(),
                request: Box::new(request),
            };
            let packet = serde_json::to_vec(&operation).unwrap();
            assert!(packet.len() <= MAX_BODY, "{} bytes", packet.len());
            assert!(matches!(
                serde_json::from_slice::<Operation>(&packet).unwrap(),
                Operation::KeyboardSlotLab { .. }
            ));
        }
    }
}
