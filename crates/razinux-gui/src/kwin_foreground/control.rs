use super::{Foreground, KwinForeground};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const SAMPLE_INTERVAL: Duration = Duration::from_millis(250);
const RETRY_DELAY: Duration = Duration::from_secs(2);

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

async fn observe(stop: &AtomicBool, status: &Mutex<Status>) {
    while !stop.load(Ordering::Acquire) {
        if let Ok(provider) = KwinForeground::start().await {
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

async fn wait(stop: &AtomicBool, mut duration: Duration) {
    while !stop.load(Ordering::Acquire) && !duration.is_zero() {
        let step = duration.min(Duration::from_millis(50));
        async_io::Timer::after(step).await;
        duration -= step;
    }
}
