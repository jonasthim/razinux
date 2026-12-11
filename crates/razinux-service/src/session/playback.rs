//! A manual run is owned by one IPC peer and the exact saved workspace revision.
use super::workspace::{Store, error};
use razinux_core::{
    ProfileId,
    ipc::{ErrorCode, MacroPlaybackPhase, ResponseBody},
    workspace::{Macro, RunMode},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackOutcome {
    Completed,
    Cancelled,
}

pub struct PlaybackCancel {
    requested: Arc<AtomicBool>,
    shutdown: Arc<AtomicBool>,
    workspace: Arc<Store>,
    revision: u64,
}

impl PlaybackCancel {
    pub fn requested(&self) -> bool {
        self.requested.load(Ordering::Acquire)
            || self.shutdown.load(Ordering::Acquire)
            || self.workspace.revision() != self.revision
    }
}

type RunResult = Result<PlaybackOutcome, String>;
type Provider = dyn Fn(ProfileId, Macro, &PlaybackCancel) -> RunResult + Send + Sync;

#[derive(Clone, Default)]
pub(super) struct Access {
    provider: Option<Arc<Provider>>,
    busy: Arc<AtomicBool>,
}

impl Access {
    pub(super) fn new(
        provider: impl Fn(ProfileId, Macro, &PlaybackCancel) -> RunResult + Send + Sync + 'static,
    ) -> Self {
        Self {
            provider: Some(Arc::new(provider)),
            ..Self::default()
        }
    }

    fn claim(&self) -> Option<Permit> {
        self.busy
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()?;
        Some(Permit(self.busy.clone()))
    }
}

struct Permit(Arc<AtomicBool>);

impl Drop for Permit {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub(super) struct Session {
    access: Access,
    workspace: Option<Arc<Store>>,
    shutdown: Arc<AtomicBool>,
    job: Option<Job>,
}

struct Job {
    id: ProfileId,
    cancel: Arc<AtomicBool>,
    phase: MacroPlaybackPhase,
    worker: Option<JoinHandle<RunResult>>,
}

impl Job {
    fn observe(&mut self) {
        if self
            .worker
            .as_ref()
            .is_some_and(|worker| worker.is_finished())
        {
            let worker = self.worker.take().expect("finished playback worker");
            self.phase = match worker.join() {
                Ok(Ok(PlaybackOutcome::Completed)) => MacroPlaybackPhase::Completed,
                Ok(Ok(PlaybackOutcome::Cancelled)) => MacroPlaybackPhase::Cancelled,
                Ok(Err(message)) => MacroPlaybackPhase::Failed {
                    message: message.chars().take(1024).collect(),
                },
                Err(_) => MacroPlaybackPhase::Failed {
                    message: "The macro playback worker failed".into(),
                },
            };
        }
    }

    fn stop(&mut self) {
        if self.worker.is_some() {
            self.cancel.store(true, Ordering::Release);
            self.phase = MacroPlaybackPhase::Stopping;
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.stop();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Session {
    pub(super) fn new(
        access: Access,
        workspace: Option<Arc<Store>>,
        shutdown: Arc<AtomicBool>,
    ) -> Self {
        Self {
            access,
            workspace,
            shutdown,
            job: None,
        }
    }

    pub(super) fn live(&mut self) -> bool {
        self.job.as_mut().is_some_and(|job| {
            job.observe();
            job.worker.is_some()
        })
    }

    pub(super) fn start(
        &mut self,
        macro_id: ProfileId,
        generation: u64,
        consent: bool,
    ) -> ResponseBody {
        if !consent {
            return error(
                ErrorCode::InvalidRequest,
                "Macro playback requires explicit consent",
            );
        }
        if self.live() {
            return error(ErrorCode::Busy, "This connection already owns a macro run");
        }
        let (Some(provider), Some(workspace)) = (&self.access.provider, &self.workspace) else {
            return error(
                ErrorCode::Unavailable,
                "Macro playback is unavailable in this session",
            );
        };
        let Some(permit) = self.access.claim() else {
            return error(ErrorCode::Busy, "Another macro is already playing");
        };
        let (mut program, revision) = match workspace.playback_macro(macro_id, generation) {
            Ok(saved) => saved,
            Err(response) => return *response,
        };
        program.run = RunMode::Once;
        let cancel = PlaybackCancel {
            requested: Arc::new(AtomicBool::new(false)),
            shutdown: self.shutdown.clone(),
            workspace: workspace.clone(),
            revision,
        };
        let id = ProfileId::new_v4();
        let requested = cancel.requested.clone();
        let provider = provider.clone();
        let worker = match thread::Builder::new()
            .name("razinux-macro-playback".into())
            .spawn(move || {
                let _permit = permit;
                if cancel.requested() {
                    return Ok(PlaybackOutcome::Cancelled);
                }
                provider(id, program, &cancel)
            }) {
            Ok(worker) => worker,
            Err(e) => return error(ErrorCode::Unavailable, e),
        };
        self.job = Some(Job {
            id,
            cancel: requested,
            phase: MacroPlaybackPhase::Running,
            worker: Some(worker),
        });
        ResponseBody::MacroPlaybackStarted { job: id }
    }

    pub(super) fn status(&mut self, id: ProfileId, stop: bool) -> ResponseBody {
        let Some(job) = self.job.as_mut().filter(|job| job.id == id) else {
            return error(
                ErrorCode::InvalidRequest,
                "Macro run does not belong to this connection",
            );
        };
        job.observe();
        if stop {
            job.stop();
        }
        ResponseBody::MacroPlaybackStatus {
            job: id,
            phase: job.phase.clone(),
        }
    }
}
