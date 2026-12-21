use super::{Client, FRAME_TIMEOUT, workspace::error};
use razinux_core::{
    ProfileId,
    inventory::UsbParent,
    ipc::{
        EqualizerRoutePhase as Phase, EqualizerRouteRequest, EqualizerRouteStatus, ErrorCode,
        LeviathanStereoRouteRequest, PlaybackRouteKind, RequestBody, ResponseBody,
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

type Provider<T> =
    dyn Fn(T, Option<UsbParent>, &AtomicBool, &dyn Fn()) -> io::Result<()> + Send + Sync + 'static;

#[derive(Clone, Default)]
pub(super) struct Access {
    provider: Option<Arc<Provider<EqualizerRouteRequest>>>,
    leviathan_provider: Option<Arc<Provider<LeviathanStereoRouteRequest>>>,
    current: Arc<Mutex<Option<Route>>>,
}

impl Access {
    pub fn with_provider(
        mut self,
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
        self.provider = Some(Arc::new(provider));
        self
    }

    pub fn with_leviathan_provider(
        mut self,
        provider: impl Fn(
            LeviathanStereoRouteRequest,
            Option<UsbParent>,
            &AtomicBool,
            &dyn Fn(),
        ) -> io::Result<()>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.leviathan_provider = Some(Arc::new(provider));
        self
    }

    fn available(&self) -> bool {
        self.provider.is_some() || self.leviathan_provider.is_some()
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
        self.start_validated(
            (request.graph_cookie, request.target_serial),
            PlaybackRouteKind::BlackSharkEqualizer,
            request,
            None,
            self.provider.as_ref(),
        )
    }

    fn start_validated<T: Send + 'static>(
        &self,
        target: (u32, u64),
        kind: PlaybackRouteKind,
        request: T,
        usb: Option<UsbParent>,
        provider: Option<&Arc<Provider<T>>>,
    ) -> ResponseBody {
        let Some(provider) = provider else {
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
            processor: kind,
            graph_cookie: target.0,
            target_serial: target.1,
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
            Ok(()) => self.start_validated(
                (request.graph_cookie, request.target_serial),
                PlaybackRouteKind::BlackSharkEqualizer,
                request,
                Some(device.clone()),
                self.provider.as_ref(),
            ),
            Err((code, message)) => error(code, message),
        }
    }

    pub fn start_leviathan(
        &self,
        request: LeviathanStereoRouteRequest,
        consent: bool,
    ) -> ResponseBody {
        if !request.is_valid() || !consent {
            return error(
                ErrorCode::InvalidRequest,
                "Provide valid Leviathan playback settings and explicit consent",
            );
        }
        self.start_validated(
            (request.graph_cookie, request.target_serial),
            request.processor(),
            request,
            None,
            self.leviathan_provider.as_ref(),
        )
    }

    pub fn start_leviathan_for_usb(
        &self,
        audio: &super::audio_inventory::Access,
        device: &UsbParent,
        request: LeviathanStereoRouteRequest,
        consent: bool,
    ) -> ResponseBody {
        if !request.is_valid() || !consent {
            return error(
                ErrorCode::InvalidRequest,
                "Provide valid Leviathan playback settings and explicit consent",
            );
        }
        if self.leviathan_provider.is_none() {
            return unavailable();
        }
        match audio.check_leviathan_target(device, request.graph_cookie, request.target_serial) {
            Ok(()) => self.start_validated(
                (request.graph_cookie, request.target_serial),
                request.processor(),
                request,
                Some(device.clone()),
                self.leviathan_provider.as_ref(),
            ),
            Err((code, message)) => error(code, message),
        }
    }

    pub fn observe(&self) -> ResponseBody {
        if !self.available() {
            return unavailable();
        }
        ResponseBody::EqualizerRouteObserved {
            status: lock(&self.current).as_ref().map(Route::status),
        }
    }

    pub fn stop(&self, job: ProfileId) -> ResponseBody {
        if !self.available() {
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
    error(
        ErrorCode::Unavailable,
        "Resident playback processor is unavailable",
    )
}

struct Route {
    id: ProfileId,
    status: Arc<Mutex<EqualizerRouteStatus>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Route {
    fn start<T: Send + 'static>(
        request: T,
        usb: Option<UsbParent>,
        initial: EqualizerRouteStatus,
        provider: Arc<Provider<T>>,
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
            PlaybackRouteKind::BlackSharkEqualizer,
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
            PlaybackRouteKind::BlackSharkEqualizer,
            super::audio_inventory::OBSERVE_TIMEOUT,
        )
    }

    pub fn start_leviathan_stereo(
        &mut self,
        request: LeviathanStereoRouteRequest,
        consent: bool,
    ) -> io::Result<EqualizerRouteStatus> {
        let target = (request.target_serial, request.graph_cookie);
        let kind = request.processor();
        self.start_equalizer_request(
            RequestBody::LeviathanStereoRouteStart { request, consent },
            target,
            kind,
            FRAME_TIMEOUT,
        )
    }

    pub fn start_usb_leviathan_stereo(
        &mut self,
        device: UsbParent,
        request: LeviathanStereoRouteRequest,
        consent: bool,
    ) -> io::Result<EqualizerRouteStatus> {
        let target = (request.target_serial, request.graph_cookie);
        let kind = request.processor();
        self.start_equalizer_request(
            RequestBody::UsbLeviathanStereoRouteStart {
                device,
                request,
                consent,
            },
            target,
            kind,
            super::audio_inventory::OBSERVE_TIMEOUT,
        )
    }

    fn start_equalizer_request(
        &mut self,
        body: RequestBody,
        target: (u64, u32),
        kind: PlaybackRouteKind,
        budget: std::time::Duration,
    ) -> io::Result<EqualizerRouteStatus> {
        match self.request_with_budget(body, budget)? {
            ResponseBody::EqualizerRouteStarted { status }
                if status.is_valid()
                    && status.phase == Phase::Starting
                    && status.processor == kind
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
