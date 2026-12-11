//! Cached native metadata, without inventing physical identity or settings.
//! All IPC runs on the owned background thread; workspace IO owns service startup.
use crate::workspace_connection::{ExistingConnectionError, HELPER_STARTUP_WAIT, ServiceConfig};
use razinux_core::{backend::*, device::*, inventory::*, settings::*};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
#[derive(Clone)]
struct Observation {
    view: InventoryView,
    connected: bool,
    received: Instant,
}
impl Observation {
    fn pending() -> Self {
        let mut status = InventoryStatus::disabled();
        status.phase = InventoryPhase::Pending;
        Self {
            view: InventoryView {
                status,
                endpoints: vec![],
            },
            connected: false,
            received: Instant::now(),
        }
    }
    fn age(&mut self) {
        if let Some(age) = self.view.status.observed_ago_ms.as_mut() {
            *age = age
                .saturating_add(self.received.elapsed().as_millis().min(u64::MAX as u128) as u64);
        }
        self.received = Instant::now();
    }
    fn fail(&mut self, message: String) {
        self.age();
        self.connected = false;
        self.view.status.phase = InventoryPhase::Unavailable;
        self.view.status.refreshing = false;
        self.view.status.error = Some(if message.is_empty() {
            "Native inventory unavailable".into()
        } else {
            message.chars().take(1024).collect()
        });
    }
    fn accept(&mut self, view: InventoryView) {
        self.age();
        // A replacement service may not have completed a scan yet. Preserve
        // the desktop's old observation, visibly stale, until it has one.
        if view.status.observed_ago_ms.is_none()
            && self.view.status.observed_ago_ms.is_some()
            && view.status.phase != InventoryPhase::Disabled
        {
            self.view.status.phase = InventoryPhase::Unavailable;
            self.view.status.error = Some(view.status.error.unwrap_or_else(|| {
                "Waiting for a successful observation from the replacement source".into()
            }));
            self.view.status.refreshing = view.status.refreshing;
            self.connected = true;
        } else {
            *self = Self {
                view,
                connected: true,
                received: Instant::now(),
            };
        }
    }
}
pub struct NativeBackend {
    current: Observation,
    latest: Arc<Mutex<Option<Observation>>>,
    refresh: Option<SyncSender<()>>,
    cancel: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}
impl NativeBackend {
    pub fn unavailable(message: String) -> Self {
        let mut current = Observation::pending();
        current.fail(message);
        Self {
            current,
            latest: Arc::new(Mutex::new(None)),
            refresh: None,
            cancel: Arc::new(AtomicBool::new(false)),
            thread: None,
        }
    }
    pub fn connect(config: ServiceConfig) -> Result<Self, String> {
        let (refresh, commands) = mpsc::sync_channel(1);
        let latest = Arc::new(Mutex::new(None));
        let updates = latest.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancelled = cancel.clone();
        let thread = thread::Builder::new()
            .name("razinux-inventory-rpc".into())
            .spawn(move || {
                let mut current = Observation::pending();
                let mut rescan = false;
                let startup_deadline = Instant::now() + HELPER_STARTUP_WAIT;
                loop {
                    if cancelled.load(Ordering::Acquire) {
                        break;
                    }
                    let mut verified = false;
                    let result = (|| {
                        let mut client = match config.observe_existing_cancellable(&cancelled) {
                            Ok(client) => client,
                            Err(ExistingConnectionError::Waiting(_))
                                if !current.connected
                                    && current.view.status.phase == InventoryPhase::Pending
                                    && Instant::now() < startup_deadline =>
                            {
                                return Ok(None);
                            }
                            Err(error) => return Err(error.message()),
                        };
                        verified = true;
                        crate::workspace_connection::check_cancel(Some(&cancelled))?;
                        if rescan {
                            client
                                .refresh_inventory()
                                .map_err(|e| format!("Inventory refresh was not confirmed: {e}"))?;
                        }
                        crate::workspace_connection::check_cancel(Some(&cancelled))?;
                        client
                            .load_inventory_cancellable(&cancelled)
                            .map(Some)
                            .map_err(|e| format!("Inventory observation failed: {e}"))
                    })();
                    match result {
                        Ok(Some(view)) => current.accept(view),
                        Ok(None) => {}
                        Err(error) => {
                            current.fail(error);
                            current.connected = verified;
                        }
                    }
                    if cancelled.load(Ordering::Acquire) {
                        break;
                    }
                    let observation = current.clone();
                    let previous = updates
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .replace(observation);
                    drop(previous);
                    match commands.recv_timeout(Duration::from_secs(1)) {
                        Ok(()) => rescan = true,
                        Err(mpsc::RecvTimeoutError::Timeout) => rescan = false,
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            current: Observation::pending(),
            latest,
            refresh: Some(refresh),
            cancel,
            thread: Some(thread),
        })
    }
}
impl DeviceBackend for NativeBackend {
    fn poll(&mut self) {
        if let Some(observation) = self.latest.lock().unwrap_or_else(|e| e.into_inner()).take() {
            self.current = observation;
        }
        self.current.age();
        if self.thread.as_ref().is_some_and(|t| t.is_finished())
            && !self.cancel.load(Ordering::Acquire)
        {
            self.current
                .fail("Native inventory client stopped; reopen the window to reconnect".into());
        }
    }
    fn inventory(&self) -> Option<&InventoryView> {
        Some(&self.current.view)
    }
    fn catalogue(&self) -> razinux_core::catalogue::Catalogue {
        razinux_core::catalogue::Catalogue::native().clone()
    }
    fn rescan(&mut self) -> Result<RescanOutcome, BackendError> {
        if self.current.view.status.phase == InventoryPhase::Disabled {
            return Err(BackendError::Disconnected);
        }
        let sender = self.refresh.as_ref().ok_or(BackendError::Disconnected)?;
        match sender.try_send(()) {
            Ok(()) => Ok(RescanOutcome::Queued),
            Err(mpsc::TrySendError::Full(_)) => Ok(RescanOutcome::Queued),
            Err(mpsc::TrySendError::Disconnected(_)) => Err(BackendError::Disconnected),
        }
    }
    fn setup_checks(&mut self) -> Result<SetupReport, BackendError> {
        self.poll();
        Ok(SetupReport{demonstration:false,checks:vec![
            SetupCheck{kind:SetupKind::SessionService,state:if self.current.connected{CheckState::Done}else{CheckState::Needed},detail:if self.current.connected{"Connected to the resident workspace service".into()}else{self.current.view.status.error.clone().unwrap_or_else(||"Connecting to the resident service".into())},command:None},
            SetupCheck{kind:SetupKind::UsbPolicy,state:CheckState::NotYet,detail:"The installer owns device access. Metadata discovery does not verify control-interface permissions.".into(),command:None},
            SetupCheck{kind:SetupKind::InputAccess,state:CheckState::NotYet,detail:"Global input capture and playback are not connected yet.".into(),command:None},
        ]})
    }
    fn devices(&self) -> Vec<Device> {
        vec![]
    }
    fn read(&self, _: DeviceId) -> Result<DeviceSettings, BackendError> {
        Err(BackendError::NotFound)
    }
    fn apply(&mut self, _: DeviceId, _: &DeviceSettings) -> Result<ApplyReport, BackendError> {
        Err(BackendError::NotFound)
    }
    fn preview_lighting(&mut self, _: DeviceId, _: &LightingSettings) -> Result<(), BackendError> {
        Err(BackendError::PreviewUnavailable)
    }
    fn restore_lighting(&mut self, _: DeviceId) -> Result<(), BackendError> {
        Err(BackendError::PreviewUnavailable)
    }
}
impl Drop for NativeBackend {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        self.refresh = None; // wakes an idle receiver; no refresh is replayed.
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
#[cfg(test)]
mod tests;
