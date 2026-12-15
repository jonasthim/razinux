use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_one_shot_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::UsbConnection,
    ipc::{
        LightingPreviewBreathing, LightingPreviewEffect, LightingPreviewOutcome,
        LightingPreviewTidal, PreviewStep,
    },
    workspace::SavedTidalDirection,
};
use razinux_protocol::naga_pro::wired_lighting_preview::{BreathingColours, TidalDirection};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    num::NonZeroU8,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const PREVIEW_HOLD: Duration = Duration::from_millis(100);

impl Target {
    pub(in crate::device_worker) fn preview_wired_lighting(
        &self,
        runtime: &Path,
        effect: LightingPreviewEffect,
    ) -> LightingPreviewOutcome {
        let (_, parent, mut session) = match self.open(runtime) {
            Ok(open) => open,
            Err(message) => return before_write(message),
        };
        let cycle = NonZeroU8::MIN;
        let result = match effect {
            LightingPreviewEffect::Static { colour } => {
                session.preview_wired_static(&parent, colour, PREVIEW_HOLD)
            }
            LightingPreviewEffect::Breathing { colours } => {
                let colours = match colours {
                    LightingPreviewBreathing::Single { colour } => BreathingColours::Single(colour),
                    LightingPreviewBreathing::Dual { first, second } => {
                        BreathingColours::Dual(first, second)
                    }
                    LightingPreviewBreathing::Random {} => {
                        let Ok(epoch) = SystemTime::now().duration_since(UNIX_EPOCH) else {
                            return before_write("Could not read the Breathing creation time");
                        };
                        BreathingColours::random_at(epoch.as_secs())
                    }
                };
                session.preview_wired_breathing_cycle(&parent, colours)
            }
            LightingPreviewEffect::Spectrum {} => {
                session.preview_wired_spectrum_cycles(&parent, cycle)
            }
            LightingPreviewEffect::Tidal { colours, direction } => {
                let direction = match direction {
                    SavedTidalDirection::In => TidalDirection::Inward,
                    SavedTidalDirection::Out => TidalDirection::Outward,
                };
                match colours {
                    LightingPreviewTidal::Fixed { first, second } => session
                        .preview_wired_tidal_cycles(&parent, [first, second], direction, cycle),
                    LightingPreviewTidal::Random {} => {
                        session.preview_wired_random_tidal_cycles(&parent, direction, cycle)
                    }
                }
            }
        };
        match result {
            Ok(attempt) => LightingPreviewOutcome::Attempted {
                stream: step(attempt.stream),
                reset: step(attempt.reset),
                restored: step(attempt.restored),
            },
            Err(error) => before_write(format!("{error:?}")),
        }
    }
}

pub(crate) fn preview_naga_lighting(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    effect: LightingPreviewEffect,
    cancel: &AtomicBool,
) -> LightingPreviewOutcome {
    if !connection.is_naga_lighting_lab_connection() {
        return before_write("Lighting preview requires the simulated wired Naga Pro");
    }
    if cancel.load(Ordering::Acquire) {
        return before_write("Lighting preview cancelled before dispatch");
    }
    let target = match Target::from_connection(connection) {
        Ok(target) => target,
        Err(message) => return before_write(message),
    };
    let deadline = Instant::now() + effect.worker_budget();
    let worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(message) => return before_write(message),
    };
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return before_write("Lighting preview cancelled or expired before dispatch");
    }
    // The pair of worker and device locks stays owned through cleanup after
    // dispatch, even if the request socket closes or its result expires.
    let wait_through_cleanup = AtomicBool::new(false);
    match exchange_one_shot_until(
        worker,
        &Operation::PreviewWiredLighting {
            target,
            runtime: runtime.into(),
            effect,
        },
        deadline,
        &wait_through_cleanup,
    ) {
        Ok(Reply::LightingPreviewed { outcome }) if outcome.is_valid() => outcome,
        Ok(_) => unconfirmed("Invalid lighting preview reply from worker"),
        Err(message) => unconfirmed(message),
    }
}

fn step<E: std::fmt::Debug>(result: Result<(), E>) -> PreviewStep {
    match result {
        Ok(()) => PreviewStep::Completed {},
        Err(error) => PreviewStep::Failed {
            message: bounded(&format!("{error:?}")),
        },
    }
}

fn before_write(message: impl AsRef<str>) -> LightingPreviewOutcome {
    LightingPreviewOutcome::BeforeWrite {
        message: bounded(message.as_ref()),
    }
}

fn unconfirmed(message: impl AsRef<str>) -> LightingPreviewOutcome {
    LightingPreviewOutcome::Unconfirmed {
        message: bounded(message.as_ref()),
    }
}

fn bounded(message: &str) -> String {
    message.chars().take(256).collect()
}
