use crate::{kwin_foreground::KwinForeground, x11_foreground};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

pub(crate) const SAMPLE_INTERVAL: Duration = Duration::from_millis(250);
pub(crate) const MAX_CLASS_LENGTH: usize = 512;
const RETRY_DELAY: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreground {
    pub sequence: u32,
    /// An absent class represents an observed window with no usable match, or no active window.
    pub window_class: Option<String>,
}

pub(crate) fn usable_class(class: &str) -> bool {
    !class.trim().is_empty()
        && class.chars().count() <= MAX_CLASS_LENGTH
        && !class.chars().any(char::is_control)
}

#[derive(Clone, Debug)]
pub(crate) enum Status {
    Starting,
    Observed(Foreground),
    Unavailable,
}

#[derive(Default)]
pub(crate) struct Control {
    worker: Option<Worker>,
    spawn_failed: bool,
}

struct Worker {
    stop: Arc<AtomicBool>,
    status: Arc<Mutex<Status>>,
    task: JoinHandle<()>,
}

impl Control {
    pub fn update(&mut self, enabled: bool) {
        if let Some(worker) = &self.worker {
            if !enabled {
                worker.stop.store(true, Ordering::Release);
            }
            if worker.task.is_finished() {
                self.finish();
            }
        }
        if !enabled {
            self.spawn_failed = false;
        } else if self.worker.is_none() && !self.spawn_failed {
            let stop = Arc::new(AtomicBool::new(false));
            let status = Arc::new(Mutex::new(Status::Starting));
            let worker_stop = stop.clone();
            let worker_status = status.clone();
            match thread::Builder::new()
                .name("razinux-foreground".into())
                .spawn(move || {
                    futures_lite::future::block_on(observe(&worker_stop, &worker_status))
                }) {
                Ok(task) => self.worker = Some(Worker { stop, status, task }),
                Err(_) => self.spawn_failed = true,
            }
        }
    }

    pub fn status(&self) -> Status {
        if self.spawn_failed {
            return Status::Unavailable;
        }
        self.worker.as_ref().map_or(Status::Starting, |worker| {
            if worker.stop.load(Ordering::Acquire) {
                Status::Starting
            } else {
                worker
                    .status
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .clone()
            }
        })
    }

    pub fn finish(&mut self) {
        if let Some(worker) = self.worker.take() {
            worker.stop.store(true, Ordering::Release);
            let _ = worker.task.join();
        }
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        self.finish();
    }
}

fn update(status: &Mutex<Status>, next: Status) {
    *status.lock().unwrap_or_else(|error| error.into_inner()) = next;
}

pub(crate) fn desktop_is_x11() -> bool {
    match std::env::var("XDG_SESSION_TYPE").as_deref() {
        Ok("x11") => true,
        Ok("wayland") => false,
        _ => {
            std::env::var_os("DISPLAY").is_some()
                && std::env::var_os("WAYLAND_DISPLAY").is_none()
                && std::env::var_os("WAYLAND_SOCKET").is_none()
        }
    }
}

async fn observe(stop: &AtomicBool, status: &Mutex<Status>) {
    let x11 = desktop_is_x11();
    while !stop.load(Ordering::Acquire) {
        if x11 {
            let mut sequence = 0u32;
            let _ = x11_foreground::observe(stop, |reading| match reading {
                x11_foreground::Reading::Active(window_class) => {
                    sequence = sequence.saturating_add(1);
                    update(
                        status,
                        Status::Observed(Foreground {
                            sequence,
                            window_class,
                        }),
                    );
                }
                x11_foreground::Reading::Changed => update(status, Status::Starting),
            })
            .await;
        } else if let Ok(provider) = KwinForeground::start().await {
            update(status, Status::Starting);
            while !stop.load(Ordering::Acquire) {
                match provider.snapshot().await {
                    Ok(Some(observation)) => update(status, Status::Observed(observation)),
                    Ok(None) => {}
                    Err(_) => {
                        update(status, Status::Unavailable);
                        break;
                    }
                }
                wait(stop, SAMPLE_INTERVAL).await;
            }
            let _ = provider.stop().await;
        }
        if !stop.load(Ordering::Acquire) {
            update(status, Status::Unavailable);
            wait(stop, RETRY_DELAY).await;
        }
    }
}

pub(crate) async fn wait(stop: &AtomicBool, mut duration: Duration) {
    while !stop.load(Ordering::Acquire) && !duration.is_zero() {
        let step = duration.min(Duration::from_millis(50));
        async_io::Timer::after(step).await;
        duration -= step;
    }
}
