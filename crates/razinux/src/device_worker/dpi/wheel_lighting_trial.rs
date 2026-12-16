use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::UsbConnection,
    ipc::wheel_lighting_trial::{Outcome, Request, WiredWheelEffectTrial},
};
use razinux_protocol::naga_pro::wired_edit::ApplyError;
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

impl Target {
    pub(in crate::device_worker) fn wheel_lighting_trial(
        &self,
        runtime: &Path,
        request: &Request,
    ) -> Outcome {
        let (candidate, parent, mut session) = match self.open(runtime) {
            Ok(open) => open,
            Err(error) => return before_write(error),
        };
        match request {
            Request::Read {} => {
                let snapshot = match session.read_wired_wheel_light_trial(&parent) {
                    Ok(snapshot) => snapshot,
                    Err(error) => return before_write(format!("{error:?}")),
                };
                if let Err(error) = self.verify(&candidate) {
                    return before_write(error);
                }
                if WiredWheelEffectTrial::current(&snapshot).is_err() {
                    return before_write(
                        "The observed wheel lighting state is outside the trial scope",
                    );
                }
                Outcome::Observed { snapshot }
            }
            Request::Apply { baseline, effect } => {
                let Ok(plan) = WiredWheelEffectTrial::new(baseline, *effect) else {
                    return before_write(
                        "The requested change is outside the wheel lighting trial scope",
                    );
                };
                match session.apply_wired_wheel_light_trial(&parent, &plan) {
                    Ok(snapshot) => match self.verify(&candidate) {
                        Ok(_) => Outcome::Verified { snapshot },
                        Err(error) => uncertain(request, error),
                    },
                    Err(ApplyError::BeforeWrite(error)) => before_write(format!("{error:?}")),
                    Err(ApplyError::BaselineChanged) => Outcome::BaselineChanged {},
                    Err(ApplyError::Unconfirmed(error)) => uncertain(request, format!("{error:?}")),
                }
            }
        }
    }
}

pub(crate) fn run_wheel_lighting_trial(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    request: &Request,
    cancel: &AtomicBool,
) -> Outcome {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.is_naga_wheel_lighting_trial_connection() || !request.is_valid() {
        return before_write("The wired wheel trial is unavailable for this request");
    }
    let target = match Target::bind(connection) {
        Ok(target) => target,
        Err(error) => return before_write(error),
    };
    let mut worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(error) => return before_write(error),
    };
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return before_write("Wheel lighting operation cancelled or expired before dispatch");
    }
    let result = exchange_until(
        &mut worker,
        &Operation::WheelLightingTrial {
            target,
            runtime: runtime.into(),
            request: request.clone(),
        },
        deadline,
        cancel,
    );
    match result {
        Ok(Reply::WheelLightingTrial { outcome }) if request.accepts(&outcome) => {
            if let Err(error) = worker.finish_one_shot(deadline, cancel) {
                return uncertain(request, error.to_string());
            }
            outcome
        }
        Ok(_) => uncertain(request, "Invalid wheel lighting worker result"),
        Err(error) => uncertain(request, error),
    }
}

fn before_write(message: impl AsRef<str>) -> Outcome {
    Outcome::BeforeWrite {
        message: message.as_ref().chars().take(256).collect(),
    }
}

fn uncertain(request: &Request, message: impl AsRef<str>) -> Outcome {
    match request {
        Request::Read {} => before_write(message),
        Request::Apply { .. } => Outcome::Unconfirmed {
            message: message.as_ref().chars().take(256).collect(),
        },
    }
}
