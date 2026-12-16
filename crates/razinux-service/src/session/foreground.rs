use super::workspace::Store;
use razinux_core::{
    ipc::{ForegroundProfile, ForegroundWheelBrowsing, WheelBrowsingEntry},
    workspace::{NagaV2BrowserEvent, SavedProfile, Workspace},
};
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

#[derive(PartialEq, Eq)]
pub enum Sample {
    Waiting,
    Unavailable,
    Focused(Option<String>),
}

struct Observation {
    revision: u64,
    generation: Option<u64>,
    selection: ForegroundProfile,
    wheel_browsing: ForegroundWheelBrowsing,
}

#[derive(Clone)]
pub(super) struct Access {
    workspace: Arc<Store>,
    latest: Arc<Mutex<Observation>>,
}

impl Access {
    pub fn observe_profile(&self, expected: Option<u64>) -> ForegroundProfile {
        self.inspect(
            expected,
            ForegroundProfile::Waiting,
            ForegroundProfile::WorkspaceChanged,
            |observation| observation.selection,
        )
    }

    pub fn observe_wheel_browsing(&self, expected: Option<u64>) -> ForegroundWheelBrowsing {
        self.inspect(
            expected,
            ForegroundWheelBrowsing::Waiting,
            ForegroundWheelBrowsing::WorkspaceChanged,
            |observation| observation.wheel_browsing.clone(),
        )
    }

    fn inspect<T>(
        &self,
        expected: Option<u64>,
        waiting: T,
        changed: T,
        select: impl FnOnce(&Observation) -> T,
    ) -> T {
        let observation = self
            .latest
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if observation.revision != self.workspace.revision() {
            return waiting;
        }
        if let (Some(expected), Some(saved)) = (expected, observation.generation)
            && expected != saved
        {
            return changed;
        }
        select(&observation)
    }

    fn publish(&self, observation: Observation) {
        *self
            .latest
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = observation;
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
        let latest = Arc::new(Mutex::new(Observation {
            revision: workspace.revision(),
            generation: None,
            selection: ForegroundProfile::Waiting,
            wheel_browsing: ForegroundWheelBrowsing::Waiting,
        }));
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
    let mut generation = None;
    let mut workspace = Workspace::default();
    let mut last_sample = None;
    while !stop.load(Ordering::Acquire) {
        match access.workspace.foreground_workspace(revision) {
            Ok(Some((current, saved))) => {
                revision = Some(current);
                generation = Some(saved.as_ref().map_or(0, |snapshot| snapshot.generation));
                workspace = saved.map(|snapshot| snapshot.workspace).unwrap_or_default();
                last_sample = None;
            }
            Ok(None) => {}
            Err(_) => {
                revision = None;
                workspace = Workspace::default();
                last_sample = None;
                read(false);
                access.publish(Observation {
                    revision: access.workspace.revision(),
                    generation: None,
                    selection: ForegroundProfile::Unavailable,
                    wheel_browsing: ForegroundWheelBrowsing::Unavailable,
                });
            }
        }
        if let Some(current) = revision {
            let has_rules = workspace.rules.iter().any(|rule| rule.enabled);
            let wheel_profile = workspace
                .active_profile
                .and_then(|id| workspace.profiles.iter().find(|profile| profile.id == id));
            let watch_wheel = wheel_profile.is_some_and(|profile| {
                profile.imported_mice.values().any(|mouse| {
                    mouse.naga_v2_wheel.as_ref().is_some_and(|wheel| {
                        wheel.browser_detection && !wheel.browsing_window_classes.is_empty()
                    })
                })
            });
            let sample = if workspace.app_switching && has_rules || watch_wheel {
                read(true)
            } else {
                read(false);
                Sample::Focused(None)
            };
            if last_sample.as_ref() != Some(&sample) {
                let selection = if !workspace.app_switching {
                    ForegroundProfile::Disabled
                } else if !has_rules {
                    ForegroundProfile::NoEnabledRules
                } else {
                    match &sample {
                        Sample::Waiting => ForegroundProfile::Waiting,
                        Sample::Unavailable => ForegroundProfile::Unavailable,
                        Sample::Focused(class) => {
                            match workspace.profile_for_foreground(class.as_deref()) {
                                Ok(profile) => ForegroundProfile::Resolved { profile },
                                Err(_) => ForegroundProfile::Unavailable,
                            }
                        }
                    }
                };
                let wheel_browsing = wheel_profile
                    .map_or(ForegroundWheelBrowsing::Inactive, |profile| {
                        resolve_wheels(profile, &sample, watch_wheel)
                    });
                access.publish(Observation {
                    revision: current,
                    generation,
                    selection,
                    wheel_browsing,
                });
                last_sample = Some(sample);
            }
        }
        thread::park_timeout(SAMPLE_INTERVAL);
    }
    read(false);
}

fn resolve_wheels(
    profile: &SavedProfile,
    sample: &Sample,
    watch_wheel: bool,
) -> ForegroundWheelBrowsing {
    let class = match sample {
        Sample::Focused(class) => class.as_deref(),
        Sample::Waiting if watch_wheel => return ForegroundWheelBrowsing::Waiting,
        Sample::Unavailable if watch_wheel => return ForegroundWheelBrowsing::Unavailable,
        // Empty Linux lists resolve off without asking the desktop for its focus.
        Sample::Waiting | Sample::Unavailable => None,
    };
    let event = NagaV2BrowserEvent::ForegroundWindowClass(class);
    let entries: Vec<_> = profile
        .imported_mice
        .iter()
        .filter_map(|(&entry, mouse)| {
            let browsing = mouse.naga_v2_wheel.as_ref()?.browser_mode_target(event)?;
            Some(WheelBrowsingEntry { entry, browsing })
        })
        .collect();
    if entries.is_empty() {
        ForegroundWheelBrowsing::Inactive
    } else {
        ForegroundWheelBrowsing::Resolved {
            profile: profile.id,
            entries,
        }
    }
}
