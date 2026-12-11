//! One explicit read on the selected Gear card. The RPC socket belongs to the worker.
use crate::workspace_connection::{ServiceConfig, check_cancel};
use razinux_core::{inventory::UsbConnectionId, ipc::DpiObservation};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

type Reading = Result<Readout, String>;

struct Readout {
    observation: DpiObservation,
    #[cfg(feature = "naga-dpi-write-lab")]
    range: Option<razinux_core::device::Range>,
}

#[cfg(feature = "naga-dpi-write-lab")]
mod apply;

struct Job {
    handle: UsbConnectionId,
    cancel: Arc<AtomicBool>,
    worker: JoinHandle<Reading>,
}

#[derive(Default)]
pub(crate) struct DpiRead {
    selected: Option<UsbConnectionId>,
    job: Option<Job>,
    result: Option<Reading>,
    #[cfg(feature = "naga-dpi-write-lab")]
    editor: apply::Editor,
}

impl DpiRead {
    pub fn pending(&self) -> bool {
        #[cfg(feature = "naga-dpi-write-lab")]
        if self.applying() {
            return true;
        }
        self.reading()
    }

    pub fn reading(&self) -> bool {
        self.job.is_some()
    }

    pub fn selected(&self) -> Option<UsbConnectionId> {
        self.selected
    }

    pub fn result(&self) -> Option<Result<&DpiObservation, &String>> {
        self.result
            .as_ref()
            .map(|value| value.as_ref().map(|data| &data.observation))
    }

    pub fn clear(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Release);
        }
        self.selected = None;
        self.result = None;
        #[cfg(feature = "naga-dpi-write-lab")]
        self.discard_edit();
    }

    pub fn start(&mut self, handle: UsbConnectionId, config: &ServiceConfig) {
        if self.pending() {
            return;
        }
        self.clear();
        self.selected = Some(handle);
        let cancel = Arc::new(AtomicBool::new(false));
        let cancelled = cancel.clone();
        let config = config.clone();
        match thread::Builder::new()
            .name("razinux-dpi-read".into())
            .spawn(move || {
                let mut client = config.connect_existing_cancellable(&cancelled)?;
                check_cancel(Some(&cancelled))?;
                let job = client.start_dpi_read(handle).map_err(|e| e.to_string())?;
                let deadline = Instant::now() + Duration::from_secs(15);
                loop {
                    check_cancel(Some(&cancelled))?;
                    if Instant::now() >= deadline {
                        return Err("The sensitivity read timed out".into());
                    }
                    if let Some(reading) = client
                        .poll_dpi_read(handle, job)
                        .map_err(|e| e.to_string())?
                    {
                        return Ok(Readout {
                            #[cfg(feature = "naga-dpi-write-lab")]
                            range: client.dpi_apply_range(handle).ok().flatten(),
                            observation: reading,
                        });
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            }) {
            Ok(worker) => {
                self.job = Some(Job {
                    handle,
                    cancel,
                    worker,
                })
            }
            Err(error) => self.result = Some(Err(error.to_string())),
        }
    }

    pub fn poll(&mut self, current: impl FnOnce(UsbConnectionId) -> bool) {
        if self.selected.is_some_and(|handle| !current(handle)) {
            self.clear();
        }
        if self
            .job
            .as_ref()
            .is_some_and(|job| job.worker.is_finished())
        {
            let job = self.job.take().expect("checked above");
            let handle = job.handle;
            let discard = job.cancel.load(Ordering::Acquire);
            let result = job
                .worker
                .join()
                .unwrap_or_else(|_| Err("The sensitivity reader stopped".into()));
            if self.selected == Some(handle) && !discard {
                self.result = Some(result);
            }
        }
    }
}

impl Drop for DpiRead {
    fn drop(&mut self) {
        self.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_reply_is_discarded_after_its_usb_connection_disappears() {
        let handle = UsbConnectionId::new_v4();
        let other = UsbConnectionId::new_v4();
        let (finish, wait) = std::sync::mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let mut read = DpiRead {
            selected: Some(handle),
            result: None,
            job: Some(Job {
                handle,
                cancel: cancel.clone(),
                worker: thread::spawn(move || {
                    wait.recv().unwrap();
                    Err("Old connection error".into())
                }),
            }),
            #[cfg(feature = "naga-dpi-write-lab")]
            editor: Default::default(),
        };
        read.poll(|id| id == other);
        assert!(cancel.load(Ordering::Acquire));
        assert_eq!(read.selected(), None);
        finish.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while read.pending() {
            read.poll(|_| true);
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
        assert!(read.result().is_none());
    }
}
