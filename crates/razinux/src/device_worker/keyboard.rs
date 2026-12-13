//! Private device worker boundary for the isolated keyboard slot lab.

use super::{
    client::{command as worker_command, exchange_until},
    protocol::{Operation, Reply},
};
use base64::{Engine as _, engine::general_purpose::STANDARD_NO_PAD};
use razinux_platform::hid::{
    ControlToken, DiagnosticSession, KeyboardSlotApplyError, discover_naga_controls,
};
use razinux_protocol::keyboard25::onboard_edit::{
    ApplyError, Layer,
    snapshot::{
        ReadStrategy, SlotEditError, SlotEditOutcome, SlotRead, SlotSnapshot,
        mapping::MappingLayout,
    },
};
use razinux_service::isolated_worker::{MAX_BODY, WorkerPool};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    env,
    ffi::OsStr,
    io::{self, Read},
    num::NonZeroU8,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

const ROW_BYTES: usize = 9;
const MAX_ROWS: usize = (MAX_BODY - 496) / 12;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    selection: Selection,
    action: Action,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    slot: NonZeroU8,
    strategy: ReadStrategy,
    button_ids: Vec<u8>,
    ignored_normal: Vec<u8>,
    ignored_hypershift: Vec<u8>,
}

impl Selection {
    fn row_count(&self) -> usize {
        [&self.ignored_normal, &self.ignored_hypershift]
            .into_iter()
            .map(|ignored| {
                self.button_ids
                    .iter()
                    .filter(|id| !ignored.contains(id))
                    .count()
            })
            .sum()
    }

    fn plan(&self) -> Result<SlotRead<'_>, String> {
        if !(1..=MAX_ROWS).contains(&self.row_count()) {
            return Err("Keyboard slot layout exceeds the worker observation limit".into());
        }
        Ok(SlotRead {
            slot: self.slot,
            strategy: self.strategy,
            button_ids: &self.button_ids,
            ignored_normal: &self.ignored_normal,
            ignored_hypershift: &self.ignored_hypershift,
        })
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    Read,
    Apply {
        observed: [u8; 32],
        layout: MappingLayout,
        key_id: u8,
        layer: Layer,
        usage: u8,
    },
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Outcome {
    Read { slot: Observation },
    Applied { slot: Observation },
    RefusedUnchanged { slot: Observation },
    StaleBaseline,
    BeforeWrite { message: String },
    Unconfirmed { message: String },
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Observation {
    slot: NonZeroU8,
    observed: [u8; 32],
    /// Ordered rows of key, layer, function, declared size and five bytes.
    assignments: String,
}

impl Outcome {
    fn matches_request(&self, request: &Request) -> bool {
        let observation = match (self, &request.action) {
            (Self::Read { slot }, Action::Read)
            | (Self::Applied { slot } | Self::RefusedUnchanged { slot }, Action::Apply { .. }) => {
                slot
            }
            (
                Self::StaleBaseline | Self::BeforeWrite { .. } | Self::Unconfirmed { .. },
                Action::Apply { .. },
            ) => return true,
            _ => return false,
        };
        observation.slot == request.selection.slot
            && STANDARD_NO_PAD
                .decode(&observation.assignments)
                .is_ok_and(|bytes| bytes.len() == request.selection.row_count() * ROW_BYTES)
    }
}

pub(super) fn execute(
    expected: &ControlToken,
    runtime: &Path,
    request: &Request,
) -> Result<Outcome, String> {
    let apply = matches!(request.action, Action::Apply { .. });
    match perform(expected, runtime, request) {
        Err(message) if apply => Ok(Outcome::BeforeWrite {
            message: message.chars().take(256).collect(),
        }),
        result => result,
    }
}

fn perform(expected: &ControlToken, runtime: &Path, request: &Request) -> Result<Outcome, String> {
    let plan = request.selection.plan()?;
    let candidate = discover_naga_controls()
        .map_err(|error| error.to_string())?
        .into_iter()
        .find(|candidate| candidate.token() == *expected)
        .ok_or("Selected lab control generation has disappeared")?;
    let parent = candidate.usb_parent().map_err(|error| error.to_string())?;
    let mut session =
        DiagnosticSession::open(&candidate, runtime).map_err(|error| format!("{error:?}"))?;
    let baseline = session
        .read_keyboard_slot(&parent, &plan)
        .map_err(|error| format!("Keyboard slot observation failed: {error:?}"))?;
    let mut scope = Sha256::new();
    scope.update(serde_json::to_vec(expected).map_err(|error| error.to_string())?);
    scope.update(serde_json::to_vec(&parent).map_err(|error| error.to_string())?);
    scope.update(serde_json::to_vec(&request.selection).map_err(|error| error.to_string())?);
    let observation = observe(&scope, &baseline);
    match &request.action {
        Action::Read => Ok(Outcome::Read { slot: observation }),
        Action::Apply {
            observed,
            layout,
            key_id,
            layer,
            usage,
        } => {
            if observation.observed != *observed {
                return Ok(Outcome::StaleBaseline);
            }
            let edit = baseline
                .stage_plain_key_edit(layout, *key_id, *layer, *usage)
                .map_err(|error| format!("Cannot stage keyboard slot edit: {error:?}"))?;
            Ok(
                match session.apply_keyboard_slot_edit(&parent, &plan, &edit) {
                    Ok(result) => {
                        let slot = observe(&scope, &result.readback);
                        match result.outcome {
                            SlotEditOutcome::Applied => Outcome::Applied { slot },
                            SlotEditOutcome::RefusedUnchanged => Outcome::RefusedUnchanged { slot },
                        }
                    }
                    Err(KeyboardSlotApplyError::Edit(SlotEditError::StaleBaseline)) => {
                        Outcome::StaleBaseline
                    }
                    Err(
                        error @ (KeyboardSlotApplyError::Admission(_)
                        | KeyboardSlotApplyError::Edit(
                            SlotEditError::WrongSlot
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

fn observe(scope: &Sha256, snapshot: &SlotSnapshot) -> Observation {
    let mut bytes = Vec::with_capacity(snapshot.assignments.len() * ROW_BYTES);
    for row in &snapshot.assignments {
        let layer = match row.layer {
            Layer::Normal => 0,
            Layer::Hypershift => 1,
        };
        bytes.extend([row.key_id, layer, row.function_id, row.reported_size]);
        bytes.extend(row.data);
    }
    let mut digest = scope.clone();
    digest.update(snapshot.metadata.as_bytes());
    for size in snapshot.metadata.reported_sizes() {
        digest.update(size.to_be_bytes());
    }
    digest.update(&bytes);
    Observation {
        slot: snapshot.metadata.slot(),
        observed: digest.finalize().into(),
        assignments: STANDARD_NO_PAD.encode(bytes),
    }
}

pub(in crate::device_worker) fn exchange(
    pool: &WorkerPool,
    runtime: &Path,
    expected: ControlToken,
    request: Request,
    cancel: &AtomicBool,
) -> Result<Outcome, String> {
    let apply = matches!(request.action, Action::Apply { .. });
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
        let response = Reply::KeyboardSlotLab {
            outcome: Outcome::RefusedUnchanged {
                slot: Observation {
                    slot: NonZeroU8::MAX,
                    observed: [255; 32],
                    assignments: STANDARD_NO_PAD.encode(vec![255; MAX_ROWS * ROW_BYTES]),
                },
            },
        };
        assert!(serde_json::to_vec(&response).unwrap().len() <= MAX_BODY);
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
