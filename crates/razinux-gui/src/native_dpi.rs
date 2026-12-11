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
    #[cfg(feature = "naga-polling-write-lab")]
    polling_rates: Option<[razinux_core::ipc::PollingRate; 3]>,
}

#[cfg(feature = "naga-dpi-write-lab")]
mod apply;
#[cfg(feature = "naga-polling-write-lab")]
mod polling;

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
    #[cfg(feature = "naga-polling-write-lab")]
    polling: polling::Editor,
}

impl DpiRead {
    pub fn pending(&self) -> bool {
        #[cfg(feature = "naga-dpi-write-lab")]
        if self.applying() {
            return true;
        }
        #[cfg(feature = "naga-polling-write-lab")]
        if self.polling_applying() {
            return true;
        }
        self.reading()
    }

    #[cfg(feature = "naga-power-write-lab")]
    pub(crate) fn draft_active(&self) -> bool {
        #[cfg(feature = "naga-dpi-write-lab")]
        if self.edit_value().is_some() {
            return true;
        }
        #[cfg(feature = "naga-polling-write-lab")]
        if self.polling_edit().is_some() {
            return true;
        }
        false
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
        #[cfg(feature = "naga-polling-write-lab")]
        self.polling.clear();
    }

    pub fn start(&mut self, handle: UsbConnectionId, config: &ServiceConfig) {
        if self.pending() {
            return;
        }
        #[cfg(feature = "naga-polling-write-lab")]
        if self.selected == Some(handle) && self.polling_edit().is_some() {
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
                            #[cfg(feature = "naga-polling-write-lab")]
                            polling_rates: client.polling_apply_rates(handle).ok().flatten(),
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
    #[cfg(feature = "naga-polling-write-lab")]
    #[test]
    fn polling_selection_requires_the_current_read_and_capability() {
        use razinux_core::ipc::{
            DpiStage, DpiStageBank,
            PollingRate::{Hz125, Hz500, Hz1000},
        };
        let current = UsbConnectionId::new_v4();
        let mut read = DpiRead {
            selected: Some(current),
            job: None,
            result: Some(Ok(Readout {
                observation: DpiObservation {
                    firmware: [2, 1],
                    mode: [0, 0],
                    bank: DpiStageBank {
                        class_id: 1,
                        active_stage: 1,
                        stages: vec![DpiStage {
                            id: 1,
                            x: 400,
                            y: 400,
                            z: 0,
                        }],
                        padding_bytes: 70,
                    },
                    profile_one_polling_rate: Some(Hz500),
                    device_polling_rate: None,
                },
                #[cfg(feature = "naga-dpi-write-lab")]
                range: None,
                polling_rates: Some([Hz125, Hz500, Hz1000]),
            })),
            #[cfg(feature = "naga-dpi-write-lab")]
            editor: Default::default(),
            polling: Default::default(),
        };
        assert_eq!(
            read.polling_options(),
            Some(([Hz125, Hz500, Hz1000], Hz500))
        );
        read.set_polling_edit(Hz1000);
        assert_eq!(read.polling_edit(), Some(Hz1000));
        assert!(!read.pending());
        assert_eq!(
            read.result().unwrap().unwrap().profile_one_polling_rate,
            Some(Hz500)
        );
        read.set_polling_edit(Hz500);
        assert!(read.polling_edit().is_none());
        read.set_polling_edit(Hz125);
        read.leave_polling_page();
        assert!(read.polling_edit().is_none());
        assert!(read.polling_options().is_some());

        read.result
            .as_mut()
            .unwrap()
            .as_mut()
            .unwrap()
            .polling_rates = None;
        read.set_polling_edit(Hz1000);
        assert!(read.polling_edit().is_none());
        assert!(read.polling_options().is_none());

        let data = read.result.as_mut().unwrap().as_mut().unwrap();
        data.polling_rates = Some([Hz125, Hz500, Hz1000]);
        data.observation.profile_one_polling_rate = None;
        assert!(read.polling_options().is_none());
        read.poll(|_| false);
        assert!(read.selected().is_none());
        assert!(read.polling_options().is_none());
    }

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
            #[cfg(feature = "naga-polling-write-lab")]
            polling: Default::default(),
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
