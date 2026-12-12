use super::workspace::Store;
use razinux_core::{ipc::ForegroundProfile, workspace::Workspace};
use std::{
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const SAMPLE_INTERVAL: Duration = Duration::from_millis(250);

pub enum Sample {
    Waiting,
    Unavailable,
    Focused(Option<String>),
}

#[derive(Clone)]
pub(super) struct Access {
    workspace: Arc<Store>,
    latest: Arc<Mutex<(u64, ForegroundProfile)>>,
}

impl Access {
    pub fn observe(&self) -> ForegroundProfile {
        let (revision, observation) = *self
            .latest
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if revision == self.workspace.revision() {
            observation
        } else {
            ForegroundProfile::Waiting
        }
    }

    fn publish(&self, revision: u64, observation: ForegroundProfile) {
        *self
            .latest
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = (revision, observation);
    }
}

pub(super) struct Monitor {
    access: Access,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Monitor {
    pub fn start(
        workspace: Arc<Store>,
        read: impl FnMut(bool) -> Sample + Send + 'static,
    ) -> io::Result<Self> {
        let latest = Arc::new(Mutex::new((
            workspace.revision(),
            ForegroundProfile::Waiting,
        )));
        let access = Access { workspace, latest };
        let stop = Arc::new(AtomicBool::new(false));
        let worker_access = access.clone();
        let worker_stop = stop.clone();
        let worker = thread::Builder::new()
            .name("razinux-focused-profile".into())
            .spawn(move || observe(&worker_access, &worker_stop, read))?;
        Ok(Self {
            access,
            stop,
            worker: Some(worker),
        })
    }

    pub fn access(&self) -> Access {
        self.access.clone()
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

fn observe(access: &Access, stop: &AtomicBool, mut read: impl FnMut(bool) -> Sample) {
    let mut revision = None;
    let mut workspace = Workspace::default();
    let mut resolved = None;
    while !stop.load(Ordering::Acquire) {
        match access.workspace.foreground_workspace(revision) {
            Ok(Some((current, saved))) => {
                revision = Some(current);
                workspace = saved;
                resolved = None;
            }
            Ok(None) => {}
            Err(_) => {
                revision = None;
                workspace = Workspace::default();
                resolved = None;
                read(false);
                access.publish(access.workspace.revision(), ForegroundProfile::Unavailable);
            }
        }
        if let Some(current) = revision {
            let observation = if !workspace.app_switching {
                read(false);
                ForegroundProfile::Disabled
            } else if !workspace.rules.iter().any(|rule| rule.enabled) {
                read(false);
                ForegroundProfile::NoEnabledRules
            } else {
                match read(true) {
                    Sample::Waiting => ForegroundProfile::Waiting,
                    Sample::Unavailable => ForegroundProfile::Unavailable,
                    Sample::Focused(class) => {
                        if let Some((previous, selection)) = &resolved
                            && *previous == class
                        {
                            *selection
                        } else {
                            let selection = match workspace.profile_for_foreground(class.as_deref())
                            {
                                Ok(profile) => ForegroundProfile::Resolved { profile },
                                Err(_) => ForegroundProfile::Unavailable,
                            };
                            resolved = Some((class, selection));
                            selection
                        }
                    }
                }
            };
            access.publish(current, observation);
        }
        thread::park_timeout(SAMPLE_INTERVAL);
    }
    read(false);
}
