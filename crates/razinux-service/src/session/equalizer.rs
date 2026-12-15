use super::{Client, FRAME_TIMEOUT, workspace::error};
use razinux_core::{
    ProfileId,
    inventory::UsbParent,
    ipc::{
        EqualizerRoutePhase as Phase, EqualizerRouteRequest, EqualizerRouteStatus, ErrorCode,
        RequestBody, ResponseBody,
    },
};
use std::{
    io,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

type Provider = dyn Fn(EqualizerRouteRequest, Option<UsbParent>, &AtomicBool, &dyn Fn()) -> io::Result<()>
    + Send
    + Sync
    + 'static;

#[derive(Clone, Default)]
pub(super) struct Access {
    provider: Option<Arc<Provider>>,
    current: Arc<Mutex<Option<Route>>>,
}

impl Access {
    pub fn with_provider(
        provider: impl Fn(
            EqualizerRouteRequest,
            Option<UsbParent>,
            &AtomicBool,
            &dyn Fn(),
        ) -> io::Result<()>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self {
            provider: Some(Arc::new(provider)),
            ..Self::default()
        }
    }

    pub fn active(&self) -> bool {
        lock(&self.current).as_ref().is_some_and(Route::active)
    }

    pub fn start(&self, request: EqualizerRouteRequest, consent: bool) -> ResponseBody {
        if !request.is_valid() || !consent {
            return error(
                ErrorCode::InvalidRequest,
                "Provide valid EQ inputs and explicit consent",
            );
        }
        self.start_validated(request, None)
    }

    fn start_validated(
        &self,
        request: EqualizerRouteRequest,
        usb: Option<UsbParent>,
    ) -> ResponseBody {
        let Some(provider) = &self.provider else {
            return unavailable();
        };
        let mut current = lock(&self.current);
        if current.as_ref().is_some_and(Route::active) {
            return error(
                ErrorCode::Busy,
                "Stop the current equaliser before starting another",
            );
        }
        let starting = EqualizerRouteStatus {
            job: ProfileId::new_v4(),
            graph_cookie: request.graph_cookie,
            target_serial: request.target_serial,
            phase: Phase::Starting,
        };
        match Route::start(request, usb, starting.clone(), provider.clone()) {
            Ok(route) => {
                *current = Some(route);
                ResponseBody::EqualizerRouteStarted { status: starting }
            }
            Err(failure) => error(ErrorCode::Unavailable, failure),
        }
    }

    pub fn start_for_usb(
        &self,
        audio: &super::audio_inventory::Access,
        device: &UsbParent,
        request: EqualizerRouteRequest,
        consent: bool,
    ) -> ResponseBody {
        if !request.is_valid() || !consent {
            return error(
                ErrorCode::InvalidRequest,
                "Provide valid EQ inputs and explicit consent",
            );
        }
        if self.provider.is_none() {
            return unavailable();
        }
        match audio.check_equalizer_target(device, request.graph_cookie, request.target_serial) {
            Ok(()) => self.start_validated(request, Some(device.clone())),
            Err((code, message)) => error(code, message),
        }
    }

    pub fn observe(&self) -> ResponseBody {
        if self.provider.is_none() {
            return unavailable();
        }
        ResponseBody::EqualizerRouteObserved {
            status: lock(&self.current).as_ref().map(Route::status),
        }
    }

    pub fn stop(&self, job: ProfileId) -> ResponseBody {
        if self.provider.is_none() {
            return unavailable();
        }
        let current = lock(&self.current);
        match current.as_ref().filter(|route| route.id == job) {
            Some(route) => ResponseBody::EqualizerRouteStopAccepted {
                status: route.stop(),
            },
            None => error(ErrorCode::InvalidRequest, "The equaliser route changed"),
        }
    }
}

fn unavailable() -> ResponseBody {
    error(ErrorCode::Unavailable, "Resident equaliser is unavailable")
}

struct Route {
    id: ProfileId,
    status: Arc<Mutex<EqualizerRouteStatus>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Route {
    fn start(
        request: EqualizerRouteRequest,
        usb: Option<UsbParent>,
        initial: EqualizerRouteStatus,
        provider: Arc<Provider>,
    ) -> io::Result<Self> {
        let id = initial.job;
        let status = Arc::new(Mutex::new(initial));
        let stop = Arc::new(AtomicBool::new(false));
        let shared = status.clone();
        let cancelled = stop.clone();
        let worker = thread::Builder::new()
            .name("razinux-equalizer-route".into())
            .spawn(move || {
                let ready = || {
                    let mut status = lock(&shared);
                    if status.phase == Phase::Starting && !cancelled.load(Ordering::Acquire) {
                        status.phase = Phase::FilterLoaded;
                    }
                };
                let result = provider(request, usb, &cancelled, &ready);
                lock(&shared).phase = match result {
                    Ok(()) => Phase::Stopped,
                    Err(error) => {
                        let message: String = error
                            .to_string()
                            .chars()
                            .map(|c| if c.is_control() { ' ' } else { c })
                            .take(512)
                            .collect();
                        Phase::Failed {
                            message: if message.trim().is_empty() {
                                "The equaliser route failed".into()
                            } else {
                                message
                            },
                        }
                    }
                };
            })?;
        Ok(Self {
            id,
            status,
            stop,
            worker: Some(worker),
        })
    }

    fn active(&self) -> bool {
        !self.worker_finished()
            && matches!(
                lock(&self.status).phase,
                Phase::Starting | Phase::FilterLoaded | Phase::Stopping
            )
    }

    fn worker_finished(&self) -> bool {
        self.worker.as_ref().is_none_or(JoinHandle::is_finished)
    }

    fn status(&self) -> EqualizerRouteStatus {
        let finished = self.worker_finished();
        let mut status = lock(&self.status).clone();
        if finished
            && matches!(
                status.phase,
                Phase::Starting | Phase::FilterLoaded | Phase::Stopping
            )
        {
            status.phase = Phase::Failed {
                message: "The equaliser worker stopped unexpectedly".into(),
            };
        }
        status
    }

    fn stop(&self) -> EqualizerRouteStatus {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = &self.worker {
            worker.thread().unpark();
        }
        {
            let mut status = lock(&self.status);
            if matches!(status.phase, Phase::Starting | Phase::FilterLoaded) {
                status.phase = Phase::Stopping;
            }
        }
        self.status()
    }
}

impl Drop for Route {
    fn drop(&mut self) {
        self.stop();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|error| error.into_inner())
}

impl Client {
    pub fn start_equalizer(
        &mut self,
        request: EqualizerRouteRequest,
        consent: bool,
    ) -> io::Result<EqualizerRouteStatus> {
        let target = (request.target_serial, request.graph_cookie);
        self.start_equalizer_request(
            RequestBody::EqualizerRouteStart { request, consent },
            target,
            FRAME_TIMEOUT,
        )
    }

    pub fn start_usb_equalizer(
        &mut self,
        device: UsbParent,
        request: EqualizerRouteRequest,
        consent: bool,
    ) -> io::Result<EqualizerRouteStatus> {
        let target = (request.target_serial, request.graph_cookie);
        self.start_equalizer_request(
            RequestBody::UsbEqualizerRouteStart {
                device,
                request,
                consent,
            },
            target,
            super::audio_inventory::OBSERVE_TIMEOUT,
        )
    }

    fn start_equalizer_request(
        &mut self,
        body: RequestBody,
        target: (u64, u32),
        budget: std::time::Duration,
    ) -> io::Result<EqualizerRouteStatus> {
        match self.request_with_budget(body, budget)? {
            ResponseBody::EqualizerRouteStarted { status }
                if status.is_valid()
                    && status.phase == Phase::Starting
                    && (status.target_serial, status.graph_cookie) == target =>
            {
                Ok(status)
            }
            _ => self.reject("Invalid equaliser start response"),
        }
    }

    pub fn observe_equalizer(&mut self) -> io::Result<Option<EqualizerRouteStatus>> {
        match self.request_with_budget(RequestBody::EqualizerRouteObserve, FRAME_TIMEOUT)? {
            ResponseBody::EqualizerRouteObserved { status }
                if status.as_ref().is_none_or(EqualizerRouteStatus::is_valid) =>
            {
                Ok(status)
            }
            _ => self.reject("Invalid equaliser status response"),
        }
    }

    pub fn stop_equalizer(&mut self, job: ProfileId) -> io::Result<EqualizerRouteStatus> {
        match self.request_with_budget(RequestBody::EqualizerRouteStop { job }, FRAME_TIMEOUT)? {
            ResponseBody::EqualizerRouteStopAccepted { status }
                if status.job == job
                    && status.is_valid()
                    && matches!(
                        status.phase,
                        Phase::Stopping | Phase::Stopped | Phase::Failed { .. }
                    ) =>
            {
                Ok(status)
            }
            _ => self.reject("Invalid equaliser stop response"),
        }
    }
}
