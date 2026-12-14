//! A manual run is owned by one IPC peer and the exact saved workspace revision.
use super::workspace::{Store, error};
use razinux_core::{
    ProfileId,
    ipc::{ErrorCode, MacroPlaybackPhase, ResponseBody, SavedTextAssignment},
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

#[derive(Clone)]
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
type Provider<T> = dyn Fn(ProfileId, T, &PlaybackCancel) -> RunResult + Send + Sync;

#[derive(Clone, Default)]
pub(super) struct Access {
    macros: Option<Arc<Provider<Macro>>>,
    text: Option<Arc<Provider<String>>>,
    busy: Arc<AtomicBool>,
}

impl Access {
    pub(super) fn set_macros(
        &mut self,
        provider: impl Fn(ProfileId, Macro, &PlaybackCancel) -> RunResult + Send + Sync + 'static,
    ) {
        self.macros = Some(Arc::new(provider));
    }

    pub(super) fn set_text(
        &mut self,
        provider: impl Fn(ProfileId, String, &PlaybackCancel) -> RunResult + Send + Sync + 'static,
    ) {
        self.text = Some(Arc::new(provider));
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
                    message: "The playback worker failed".into(),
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
        self.start_job(self.access.macros.clone(), consent, |workspace| {
            let (mut program, revision) = workspace.playback_macro(macro_id, generation)?;
            program.run = RunMode::Once;
            Ok((program, revision))
        })
    }

    pub(super) fn start_text(
        &mut self,
        assignment: SavedTextAssignment,
        generation: u64,
        consent: bool,
    ) -> ResponseBody {
        self.start_job(self.access.text.clone(), consent, |workspace| {
            workspace.playback_text(assignment, generation)
        })
    }

    fn start_job<T: Send + 'static>(
        &mut self,
        provider: Option<Arc<Provider<T>>>,
        consent: bool,
        load: impl FnOnce(&Store) -> Result<(T, u64), Box<ResponseBody>>,
    ) -> ResponseBody {
        if !consent {
            return error(
                ErrorCode::InvalidRequest,
                "Playback requires explicit consent",
            );
        }
        if self.live() {
            return error(
                ErrorCode::Busy,
                "This connection already owns a playback job",
            );
        }
        let (Some(provider), Some(workspace)) = (provider, &self.workspace) else {
            return error(
                ErrorCode::Unavailable,
                "Playback is unavailable in this session",
            );
        };
        let Some(permit) = self.access.claim() else {
            return error(ErrorCode::Busy, "Another playback job is active");
        };
        let (program, revision) = match load(workspace) {
            Ok(saved) => saved,
            Err(response) => return *response,
        };
        let cancel = PlaybackCancel {
            requested: Arc::new(AtomicBool::new(false)),
            shutdown: self.shutdown.clone(),
            workspace: workspace.clone(),
            revision,
        };
        let id = ProfileId::new_v4();
        let requested = cancel.requested.clone();
        let worker = match thread::Builder::new()
            .name("razinux-playback".into())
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
                "Playback job does not belong to this connection",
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
