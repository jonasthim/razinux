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
use razinux_protocol::naga_pro::wired_lighting_preview::{
    BreathingColours, FRAME_INTERVAL, PreviewError, TidalDirection, preview_breathing_cycle,
    preview_random_tidal_cycles, preview_spectrum_cycles, preview_static, preview_tidal_cycles,
};
use razinux_service::isolated_worker::WorkerPool;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use std::{
    io,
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
        let stdin = io::stdin();
        let cancelled = || {
            let mut input = [PollFd::new(&stdin, PollFlags::HUP)];
            poll(&mut input, Some(&Timespec::default()))
                .is_ok_and(|ready| ready > 0 && input[0].revents().contains(PollFlags::HUP))
        };
        let cycle = NonZeroU8::MIN;
        let result = match effect {
            LightingPreviewEffect::Static { colour } => session.preview_wired_lab(
                &parent,
                PREVIEW_HOLD,
                &cancelled,
                |encoder, transport| preview_static(encoder, transport, colour),
            ),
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
                session.preview_wired_lab(
                    &parent,
                    FRAME_INTERVAL,
                    &cancelled,
                    |encoder, transport| preview_breathing_cycle(encoder, transport, colours),
                )
            }
            LightingPreviewEffect::Spectrum {} => session.preview_wired_lab(
                &parent,
                FRAME_INTERVAL,
                &cancelled,
                |encoder, transport| preview_spectrum_cycles(encoder, transport, cycle),
            ),
            LightingPreviewEffect::Tidal { colours, direction } => {
                let direction = match direction {
                    SavedTidalDirection::In => TidalDirection::Inward,
                    SavedTidalDirection::Out => TidalDirection::Outward,
                };
                session.preview_wired_lab(
                    &parent,
                    FRAME_INTERVAL,
                    &cancelled,
                    |encoder, transport| match colours {
                        LightingPreviewTidal::Fixed { first, second } => preview_tidal_cycles(
                            encoder, transport, first, second, direction, cycle,
                        ),
                        LightingPreviewTidal::Random {} => {
                            preview_random_tidal_cycles(encoder, transport, direction, cycle)
                        }
                    },
                )
            }
        };
        match result {
            Ok(attempt) => LightingPreviewOutcome::Attempted {
                stream: match attempt.stream {
                    Err(PreviewError::Cancelled) => PreviewStep::Stopped {},
                    result => step(result),
                },
                reset: step(attempt.reset),
                restored: step(attempt.restored),
            },
            Err(PreviewError::Cancelled) => LightingPreviewOutcome::StoppedBeforeWrite {},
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
        return LightingPreviewOutcome::StoppedBeforeWrite {};
    }
    let target = match Target::from_connection(connection) {
        Ok(target) => target,
        Err(message) => return before_write(message),
    };
    let deadline = Instant::now() + effect.worker_budget();
    let worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(_) if cancel.load(Ordering::Acquire) => {
            return LightingPreviewOutcome::StoppedBeforeWrite {};
        }
        Err(message) => return before_write(message),
    };
    if cancel.load(Ordering::Acquire) {
        return LightingPreviewOutcome::StoppedBeforeWrite {};
    }
    if Instant::now() >= deadline {
        return before_write("Lighting preview expired before dispatch");
    }
    // Cancellation after dispatch closes the worker's input. The read and
    // the generation permit stay active until cleanup finishes.
    match exchange_one_shot_until(
        worker,
        &Operation::PreviewWiredLighting {
            target,
            runtime: runtime.into(),
            effect,
        },
        deadline,
        cancel,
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
