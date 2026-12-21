//! Bounded performance reads for connected devices. The RPC socket belongs to the worker.
use crate::workspace_connection::{ServiceConfig, check_cancel};
use razinux_core::{
    inventory::UsbConnectionId,
    ipc::{DpiObservation, NagaIdentityKey},
};
use razinux_service::session::Client;
use std::{
    collections::HashMap,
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
    wired_identity: Option<NagaIdentityKey>,
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    scope: Option<razinux_core::ipc::DpiApplyScope>,
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    polling_rates: Option<[razinux_core::ipc::PollingRate; 3]>,
}

#[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
mod apply;
#[cfg(any(
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab"
))]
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
    gear_results: HashMap<UsbConnectionId, Result<DpiObservation, String>>,
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    editor: apply::Editor,
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    polling: polling::Editor,
}

impl DpiRead {
    pub fn pending(&self) -> bool {
        #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
        if self.applying() {
            return true;
        }
        #[cfg(any(
            feature = "naga-polling-write-lab",
            feature = "viper-polling-write-lab"
        ))]
        if self.polling_applying() {
            return true;
        }
        self.reading()
    }

    #[cfg(feature = "naga-power-write-lab")]
    pub(crate) fn draft_active(&self) -> bool {
        #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
        if self.sensitivity_draft_active() {
            return true;
        }
        #[cfg(any(
            feature = "naga-polling-write-lab",
            feature = "viper-polling-write-lab"
        ))]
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

    pub fn gear_result(&self, handle: UsbConnectionId) -> Option<Result<&DpiObservation, &String>> {
        self.gear_results.get(&handle).map(Result::as_ref)
    }

    pub fn clear_gear(&mut self) {
        self.gear_results.clear();
    }

    /// Read each eligible connection once, keeping the results separate from the active editor.
    pub fn update_gear(
        &mut self,
        candidates: &[UsbConnectionId],
        config: Option<&ServiceConfig>,
        can_start: bool,
    ) {
        self.gear_results
            .retain(|handle, _| candidates.contains(handle));
        self.poll(|handle| candidates.contains(&handle));
        if let Some(selected) = self.selected
            && !self.gear_results.contains_key(&selected)
            && let Some(result) = self.result()
        {
            let reading = result.cloned().map_err(Clone::clone);
            self.gear_results.insert(selected, reading);
        }
        if can_start
            && !self.pending()
            && let Some(config) = config
            && let Some(&next) = candidates
                .iter()
                .find(|handle| !self.gear_results.contains_key(*handle))
        {
            self.start(next, config, false);
        }
    }

    pub fn wired_identity(&self, handle: UsbConnectionId) -> Option<NagaIdentityKey> {
        (self.selected == Some(handle)).then_some(())?;
        self.result.as_ref()?.as_ref().ok()?.wired_identity
    }

    pub fn clear(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Release);
        }
        self.selected = None;
        self.result = None;
        #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
        self.discard_edit();
        #[cfg(any(
            feature = "naga-polling-write-lab",
            feature = "viper-polling-write-lab"
        ))]
        self.polling.clear();
    }

    pub fn start(
        &mut self,
        handle: UsbConnectionId,
        config: &ServiceConfig,
        verify_identity: bool,
    ) {
        if self.pending() {
            return;
        }
        #[cfg(any(
            feature = "naga-polling-write-lab",
            feature = "viper-polling-write-lab"
        ))]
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
                            #[cfg(any(
                                feature = "naga-dpi-editor",
                                feature = "viper-dpi-write-lab"
                            ))]
                            scope: client.dpi_apply_scope(handle).ok().flatten(),
                            #[cfg(any(
                                feature = "naga-polling-write-lab",
                                feature = "viper-polling-write-lab"
                            ))]
                            polling_rates: client.polling_apply_rates(handle).ok().flatten(),
                            wired_identity: verify_identity
                                .then(|| {
                                    read_wired_identity(&mut client, handle, deadline, &cancelled)
                                })
                                .flatten(),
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

fn read_wired_identity(
    client: &mut Client,
    handle: UsbConnectionId,
    deadline: Instant,
    cancel: &AtomicBool,
) -> Option<NagaIdentityKey> {
    let job = client.start_naga_identity_read(handle).ok()?;
    while Instant::now() < deadline {
        check_cancel(Some(cancel)).ok()?;
        if let Some(key) = client.poll_naga_identity_read(handle, job).ok()? {
            return Some(key);
        }
        thread::sleep(Duration::from_millis(100));
    }
    None
}

impl Drop for DpiRead {
    fn drop(&mut self) {
        self.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    #[test]
    fn a_saved_bank_can_stage_new_rows_and_axes_without_overwriting_a_manual_draft() {
        use razinux_core::{
            ipc::{DpiApplyChange, DpiStage, DpiStageBank},
            settings::Sensitivity,
        };
        let observed = [400, 800, 1600, 3200, 6400];
        let handle = UsbConnectionId::new_v4();
        let other = UsbConnectionId::new_v4();
        let key = NagaIdentityKey([3; 32]);
        let mut read = DpiRead {
            gear_results: Default::default(),
            selected: Some(handle),
            job: None,
            result: Some(Ok(Readout {
                observation: DpiObservation {
                    firmware: [2, 1],
                    mode: [0, 0],
                    bank: DpiStageBank {
                        class_id: 1,
                        active_stage: 3,
                        stages: observed
                            .into_iter()
                            .zip(1..)
                            .map(|(dpi, id)| DpiStage {
                                id,
                                x: dpi,
                                y: dpi,
                                z: 0,
                            })
                            .collect(),
                        padding_bytes: 42,
                    },
                    profile_one_polling_rate: None,
                    #[cfg(feature = "naga-dpi-wired")]
                    wired_dpi_ready: false,
                    device_polling_rate: None,
                },
                scope: Some(razinux_core::ipc::DpiApplyScope::NagaUsbLab),
                wired_identity: Some(key),
                #[cfg(any(
                    feature = "naga-polling-write-lab",
                    feature = "viper-polling-write-lab"
                ))]
                polling_rates: None,
            })),
            editor: Default::default(),
            #[cfg(any(
                feature = "naga-polling-write-lab",
                feature = "viper-polling-write-lab"
            ))]
            polling: Default::default(),
        };
        let mut saved = Sensitivity {
            stages: observed.into_iter().map(|dpi| [dpi; 2]).collect(),
            active: 2,
            separate_xy: false,
        };
        assert_eq!(read.wired_identity(handle), Some(key));
        assert_eq!(read.wired_identity(other), None);
        assert_eq!(read.saved_sensitivity_edit(&saved), None);
        saved.stages = vec![[400, 450], [1700, 1750], [3100, 3150]];
        saved.active = 1;
        saved.separate_xy = true;
        let draft = DpiApplyChange::StageBank {
            active: saved.active,
            stages: saved.stages.clone(),
        };
        assert_eq!(read.saved_sensitivity_edit(&saved), Some(draft));
        read.set_edit(1700);
        assert_eq!(read.saved_sensitivity_edit(&saved), None);
        assert_eq!(read.edit_value(), Some(1700));
        read.discard_edit();

        read.stage_saved_sensitivity(&saved);
        let preview = read.saved_bank_preview().unwrap();
        assert_eq!(preview.active_stage, 2);
        assert_eq!(preview.stages[1].y, 1750);
        assert_eq!(preview.stages.len(), 3);
        assert!(!read.can_edit_sensitivity());
        read.discard_edit();
        saved.stages[1][0] = 1710;
        assert_eq!(read.saved_sensitivity_edit(&saved), None);
        read.poll(|_| false);
        assert_eq!(read.wired_identity(handle), None);
        assert_eq!(read.saved_sensitivity_edit(&saved), None);
    }

    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    #[test]
    fn polling_selection_requires_the_current_read_and_capability() {
        use razinux_core::ipc::{
            DpiStage, DpiStageBank,
            PollingRate::{Hz125, Hz500, Hz1000},
        };
        let current = UsbConnectionId::new_v4();
        let mut read = DpiRead {
            gear_results: Default::default(),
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
                    #[cfg(feature = "naga-dpi-wired")]
                    wired_dpi_ready: false,
                    device_polling_rate: None,
                },
                #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
                scope: None,
                polling_rates: Some([Hz125, Hz500, Hz1000]),
                wired_identity: None,
            })),
            #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
            editor: Default::default(),
            polling: Default::default(),
        };
        assert_eq!(
            read.polling_options(),
            Some(([Hz125, Hz500, Hz1000], Hz500))
        );
        assert_eq!(read.saved_polling_edit(1000), Some(Hz1000));
        assert_eq!(read.saved_polling_edit(500), None);
        assert_eq!(read.saved_polling_edit(2000), None);
        read.set_polling_edit(Hz1000);
        assert_eq!(read.polling_edit(), Some(Hz1000));
        assert_eq!(read.saved_polling_edit(125), None);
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
            gear_results: Default::default(),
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
            #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
            editor: Default::default(),
            #[cfg(any(
                feature = "naga-polling-write-lab",
                feature = "viper-polling-write-lab"
            ))]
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
