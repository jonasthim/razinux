//! An explicit read on the current wired Naga connection.
use crate::workspace_connection::{ServiceConfig, check_cancel};
use razinux_core::{ProfileId, inventory::UsbConnectionId};
use razinux_service::session::Client;
use std::io;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

type Reading<T> = Result<T, String>;
type Poll<T, Target> = fn(&mut Client, Target, ProfileId) -> io::Result<Option<T>>;

struct Job<T> {
    cancel: Arc<AtomicBool>,
    worker: JoinHandle<Reading<T>>,
}

pub(crate) struct ConnectionRead<T, Target: Copy + Eq = UsbConnectionId> {
    selected: Option<Target>,
    job: Option<Job<T>>,
    result: Option<Reading<T>>,
}

impl<T, Target: Copy + Eq> Default for ConnectionRead<T, Target> {
    fn default() -> Self {
        Self {
            selected: None,
            job: None,
            result: None,
        }
    }
}

impl<T, Target: Copy + Eq> ConnectionRead<T, Target> {
    pub fn pending(&self) -> bool {
        self.job.is_some()
    }

    #[cfg(feature = "naga-lighting-write-lab")]
    pub fn pending_for(&self, handle: Target) -> bool {
        self.selected == Some(handle) && self.pending()
    }

    pub fn result(&self, handle: Target) -> Option<Result<&T, &str>> {
        (self.selected == Some(handle))
            .then_some(self.result.as_ref())
            .flatten()
            .map(|result| result.as_ref().map_err(String::as_str))
    }

    pub fn clear(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Release);
        }
        self.selected = None;
        self.result = None;
    }

    pub fn start(
        &mut self,
        handle: Target,
        config: &ServiceConfig,
        label: &'static str,
        start: fn(&mut Client, Target) -> io::Result<ProfileId>,
        poll: Poll<T, Target>,
    ) where
        T: Send + 'static,
        Target: Send + 'static,
    {
        self.start_with(handle, config, label, move |client, cancelled| {
            let job = start(client, handle).map_err(|error| error.to_string())?;
            let deadline = Instant::now() + Duration::from_secs(15);
            while Instant::now() < deadline {
                check_cancel(Some(cancelled))?;
                if let Some(data) = poll(client, handle, job).map_err(|error| error.to_string())? {
                    return Ok(data);
                }
                thread::sleep(Duration::from_millis(100));
            }
            Err(format!("The {label} read timed out"))
        });
    }

    pub fn start_with(
        &mut self,
        handle: Target,
        config: &ServiceConfig,
        label: &'static str,
        read: impl FnOnce(&mut Client, &AtomicBool) -> Reading<T> + Send + 'static,
    ) where
        T: Send + 'static,
    {
        if self.pending() {
            return;
        }
        self.selected = Some(handle);
        self.result = None;
        let cancel = Arc::new(AtomicBool::new(false));
        let cancelled = cancel.clone();
        let config = config.clone();
        match thread::Builder::new()
            .name(format!("razinux-{label}-read"))
            .spawn(move || {
                let mut client = config.connect_existing_cancellable(&cancelled)?;
                check_cancel(Some(&cancelled))?;
                read(&mut client, &cancelled)
            }) {
            Ok(worker) => self.job = Some(Job { cancel, worker }),
            Err(error) => self.result = Some(Err(error.to_string())),
        }
    }

    #[cfg(any(
        feature = "naga-lighting-write-lab",
        feature = "naga-power-write-lab",
        feature = "viper-button-write-lab",
    ))]
    pub fn update_current(&mut self, handle: Target, update: impl FnOnce(&mut T)) {
        if self.selected == Some(handle)
            && let Some(Ok(value)) = &mut self.result
        {
            update(value);
        }
    }

    pub fn take_result(&mut self, handle: Target) -> Option<Reading<T>> {
        (self.selected == Some(handle))
            .then(|| self.result.take())
            .flatten()
    }

    pub fn poll(&mut self, current: Option<Target>) {
        if self.selected != current {
            self.clear();
        }
        if self
            .job
            .as_ref()
            .is_some_and(|job| job.worker.is_finished())
        {
            let job = self.job.take().expect("checked above");
            let result = job
                .worker
                .join()
                .unwrap_or_else(|_| Err("The device reader stopped".into()));
            if self.selected.is_some() && !job.cancel.load(Ordering::Acquire) {
                self.result = Some(result);
            }
        }
    }
}

impl<T, Target: Copy + Eq> Drop for ConnectionRead<T, Target> {
    fn drop(&mut self) {
        self.clear();
    }
}
