//! Peer-owned DPI jobs. The provider owns a bounded, cancellable hardware worker.
#[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
pub(super) mod apply;
mod battery;
mod buttons;
mod connection;
mod effects;
mod identity;
#[cfg(feature = "keyboard-onboard-key-write-lab")]
mod keyboard_slot;
mod lighting;
#[cfg(feature = "naga-lighting-write-lab")]
mod lighting_apply;
#[cfg(feature = "naga-lighting-write-lab")]
mod lighting_preview;
mod onboard;
#[cfg(feature = "naga-onboard-profile-write-lab")]
mod onboard_apply;
#[cfg(any(
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab"
))]
mod polling_apply;
mod power;
#[cfg(feature = "naga-power-write-lab")]
mod power_apply;
mod receiver_link;
mod sensor;
#[cfg(feature = "naga-side-button-editor")]
mod side_button_apply;
#[cfg(feature = "viper-button-write-lab")]
mod viper_button_apply;
#[cfg(feature = "viper-button-read-lab")]
mod viper_buttons;
#[cfg(feature = "naga-wired-wheel-lighting-trial")]
mod wheel_lighting_trial;
use super::{Client, FRAME_TIMEOUT};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{InventoryPhase, UsbConnection, UsbConnectionId},
    ipc::{
        DpiObservation, ErrorCode, NagaIdentityKey, NagaReceiverObservation, RequestBody,
        ResponseBody,
    },
};
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

type ResultData = Result<DpiObservation, String>;
pub(super) type Provider = Arc<dyn Fn(&UsbConnection, &AtomicBool) -> ResultData + Send + Sync>;
const RESULT_LIFETIME: Duration = Duration::from_secs(15);

#[derive(Clone, Default)]
pub(super) struct Access {
    pub reader: Option<Provider>,
    pub buttons: Option<buttons::Provider>,
    #[cfg(feature = "viper-button-read-lab")]
    pub viper_buttons: Option<viper_buttons::Provider>,
    #[cfg(feature = "viper-button-write-lab")]
    pub viper_button_applier: Option<viper_button_apply::Provider>,
    pub sideplate: Option<WiredProvider<u8>>,
    pub lighting: Option<lighting::Provider>,
    pub effects: Option<effects::Provider>,
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    pub wheel_lighting_trial: Option<wheel_lighting_trial::Provider>,
    pub sensor: Option<sensor::Provider>,
    pub power: Option<power::Provider>,
    pub receiver_link: Option<receiver_link::Provider>,
    pub connection: Option<connection::Provider>,
    pub identity: Option<WiredProvider<NagaIdentityKey>>,
    pub battery: Option<battery::Provider>,
    pub onboard: Option<onboard::Provider>,
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    pub keyboard_slots: Option<keyboard_slot::Provider>,
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    pub onboard_applier: Option<onboard_apply::Provider>,
    #[cfg(feature = "naga-lighting-write-lab")]
    pub lighting_applier: Option<lighting_apply::Provider>,
    #[cfg(feature = "naga-lighting-write-lab")]
    pub lighting_previewer: Option<lighting_preview::Provider>,
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    pub applier: Option<apply::Provider>,
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    pub polling_applier: Option<polling_apply::Provider>,
    #[cfg(feature = "naga-side-button-editor")]
    pub side_button_applier: Option<side_button_apply::Provider>,
    #[cfg(feature = "naga-power-write-lab")]
    pub power_applier: Option<power_apply::Provider>,
}

#[derive(Default)]
pub(super) struct Session {
    job: Option<Job<ResultData>>,
    buttons: Option<Job<buttons::ResultData>>,
    #[cfg(feature = "viper-button-read-lab")]
    viper_buttons: Option<Job<viper_buttons::ResultData>>,
    #[cfg(feature = "viper-button-write-lab")]
    viper_button_apply_job: Option<Job<razinux_core::ipc::ViperButtonApplyOutcome>>,
    sideplate: Option<Job<Result<u8, String>>>,
    lighting: Option<Job<lighting::ResultData>>,
    effects: Option<Job<effects::ResultData>>,
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    wheel_lighting_trial: Option<Job<razinux_core::ipc::wheel_lighting_trial::Outcome>>,
    sensor: Option<Job<sensor::ResultData>>,
    power: Option<Job<power::ResultData>>,
    receiver_link: Option<Job<Result<NagaReceiverObservation, String>>>,
    connection: Option<Job<connection::ResultData>>,
    identity: Option<Job<Result<NagaIdentityKey, String>>>,
    battery: Option<Job<battery::ResultData>>,
    onboard: Option<Job<onboard::ResultData>>,
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    keyboard_slot_job: Option<keyboard_slot::Pending>,
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    onboard_apply_job: Option<Job<razinux_core::ipc::OnboardApplyOutcome>>,
    #[cfg(feature = "naga-lighting-write-lab")]
    lighting_apply_job: Option<Job<razinux_core::ipc::LightingApplyOutcome>>,
    #[cfg(feature = "naga-lighting-write-lab")]
    lighting_preview_job: Option<Job<razinux_core::ipc::LightingPreviewOutcome>>,
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    apply_job: Option<Job<apply::ResultData>>,
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    polling_apply_job: Option<Job<razinux_core::ipc::PollingApplyOutcome>>,
    #[cfg(feature = "naga-side-button-editor")]
    side_button_apply_job: Option<Job<razinux_core::ipc::SideButtonApplyOutcome>>,
    #[cfg(feature = "naga-power-write-lab")]
    power_apply_job: Option<Job<razinux_core::ipc::PowerApplyOutcome>>,
}

struct Job<T> {
    id: ProfileId,
    target: UsbConnection,
    second_target: Option<UsbConnection>,
    inventory_revision: u64,
    expires: Instant,
    // A cooperative stop can still return a receipt. Invalidation latches a
    // lost target so later inventory snapshots cannot revive that receipt.
    invalidated: bool,
    cancel: Arc<AtomicBool>,
    worker: Option<JoinHandle<T>>,
}

impl<T: Send + 'static> Job<T> {
    fn launch(
        name: &str,
        target: UsbConnection,
        inventory_revision: u64,
        run: impl FnOnce(&UsbConnection, &AtomicBool) -> T + Send + 'static,
    ) -> io::Result<Self> {
        Self::launch_for(name, target, inventory_revision, RESULT_LIFETIME, run)
    }

    fn launch_for(
        name: &str,
        target: UsbConnection,
        inventory_revision: u64,
        lifetime: Duration,
        run: impl FnOnce(&UsbConnection, &AtomicBool) -> T + Send + 'static,
    ) -> io::Result<Self> {
        let expires = Instant::now() + lifetime;
        let selected = target.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let stopping = cancel.clone();
        let worker = thread::Builder::new()
            .name(name.into())
            .spawn(move || run(&selected, &stopping))?;
        Ok(Self {
            id: ProfileId::new_v4(),
            target,
            second_target: None,
            inventory_revision,
            expires,
            invalidated: false,
            cancel,
            worker: Some(worker),
        })
    }

    fn is_finished(&self) -> bool {
        self.worker
            .as_ref()
            .expect("active device read job")
            .is_finished()
    }

    fn cancel_if_expired(&self, now: Instant) -> bool {
        let expired = now >= self.expires;
        if expired {
            self.cancel.store(true, Ordering::Release);
        }
        expired
    }

    fn blocks_new(&self) -> bool {
        let expired = self.cancel_if_expired(Instant::now());
        !(expired || self.invalidated) || !self.is_finished()
    }

    fn target_is_current(&mut self, inventory: &Reader) -> bool {
        let snapshot = inventory.freeze();
        let revision = snapshot.status.revision;
        if snapshot.status.phase != InventoryPhase::Ready {
            return false;
        }
        if revision != self.inventory_revision {
            let Ok(connections) = snapshot.connections() else {
                return false;
            };
            let is_current = |target: &UsbConnection| connections.contains(target);
            if !(is_current(&self.target) && self.second_target.as_ref().is_none_or(is_current)) {
                return false;
            }
        }
        self.inventory_revision = revision;
        true
    }

    fn finish(mut self) -> thread::Result<T> {
        self.worker.take().expect("active device read job").join()
    }

    fn read_finished(&mut self, inventory: &Reader) -> Result<bool, ErrorCode> {
        if self.cancel_if_expired(Instant::now()) {
            return Err(ErrorCode::Expired);
        }
        let finished = self.is_finished();
        if self.invalidated || !self.target_is_current(inventory) {
            self.invalidated = true;
            self.cancel.store(true, Ordering::Release);
            return Err(ErrorCode::Unavailable);
        }
        Ok(finished)
    }
}

impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

type WiredProvider<T> = Arc<dyn Fn(&UsbConnection, &AtomicBool) -> Result<T, String> + Send + Sync>;

struct ReadFailure(ErrorCode, String);

impl ReadFailure {
    fn response(self) -> ResponseBody {
        error(self.0, self.1)
    }
}

fn read_failure(code: ErrorCode, message: impl Into<String>) -> ReadFailure {
    ReadFailure(code, message.into())
}

fn start_wired_read<T: Send + 'static>(
    slot: &mut Option<Job<Result<T, String>>>,
    connection: UsbConnectionId,
    inventory: &Reader,
    provider: Option<&WiredProvider<T>>,
    supports_read: impl FnOnce(&UsbConnection) -> bool,
) -> Result<ProfileId, ReadFailure> {
    if slot.as_ref().is_some_and(Job::blocks_new) {
        return Err(read_failure(
            ErrorCode::Busy,
            "A read is already active on this connection",
        ));
    }
    *slot = None;
    let provider = provider.cloned().ok_or_else(|| {
        read_failure(
            ErrorCode::Unavailable,
            "The read is unavailable in this resident",
        )
    })?;
    let snapshot = inventory.freeze();
    let revision = snapshot.status.revision;
    let target = snapshot
        .resolve_connection(connection)
        .ok()
        .filter(supports_read)
        .ok_or_else(|| {
            read_failure(
                ErrorCode::Unavailable,
                "The selected USB connection does not support this read",
            )
        })?;
    let job = Job::launch(
        "razinux-naga-read",
        target,
        revision,
        move |target, stop| provider(target, stop),
    )
    .map_err(|failure| read_failure(ErrorCode::Unavailable, failure.to_string()))?;
    let id = job.id;
    *slot = Some(job);
    Ok(id)
}

fn poll_wired_read<T: Send + 'static>(
    slot: &mut Option<Job<Result<T, String>>>,
    connection: UsbConnectionId,
    id: ProfileId,
    inventory: &Reader,
    validate: impl FnOnce(&T) -> bool,
) -> Result<Option<T>, ReadFailure> {
    let job = slot
        .as_mut()
        .ok_or_else(|| read_failure(ErrorCode::InvalidRequest, "No active read"))?;
    if job.target.handle != connection || job.id != id {
        return Err(read_failure(
            ErrorCode::InvalidRequest,
            "Read identity does not match",
        ));
    }
    let finished = job.read_finished(inventory).map_err(|code| {
        let message = if code == ErrorCode::Expired {
            "The read expired"
        } else {
            "USB connection changed during the read"
        };
        read_failure(code, message)
    })?;
    if !finished {
        return Ok(None);
    }
    match slot.take().expect("active wired read").finish() {
        Ok(Ok(data)) if validate(&data) => Ok(Some(data)),
        Ok(Err(failure)) => Err(read_failure(
            ErrorCode::Unavailable,
            failure.chars().take(512).collect::<String>(),
        )),
        _ => Err(read_failure(
            ErrorCode::Unavailable,
            "Incomplete or invalid observation",
        )),
    }
}

#[cfg(any(
    feature = "naga-dpi-editor",
    feature = "viper-dpi-write-lab",
    feature = "naga-lighting-write-lab",
    feature = "naga-wired-wheel-lighting-trial",
    feature = "naga-onboard-profile-write-lab",
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab",
    feature = "naga-power-write-lab",
    feature = "naga-side-button-editor",
    feature = "viper-button-write-lab"
))]
fn active_write_job<T>(
    slot: &mut Option<Job<T>>,
    connection: UsbConnectionId,
    id: ProfileId,
) -> Result<&mut Job<T>, ReadFailure> {
    let job = slot
        .as_mut()
        .ok_or_else(|| read_failure(ErrorCode::InvalidRequest, "No active device write"))?;
    if job.target.handle != connection || job.id != id {
        return Err(read_failure(
            ErrorCode::InvalidRequest,
            "Device write identity does not match",
        ));
    }
    Ok(job)
}

#[cfg(any(
    feature = "naga-dpi-editor",
    feature = "viper-dpi-write-lab",
    feature = "naga-lighting-write-lab",
    feature = "naga-wired-wheel-lighting-trial",
    feature = "naga-onboard-profile-write-lab",
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab",
    feature = "naga-power-write-lab",
    feature = "naga-side-button-editor",
    feature = "viper-button-write-lab"
))]
fn poll_write_job<T: Send + 'static>(
    slot: &mut Option<Job<T>>,
    connection: UsbConnectionId,
    id: ProfileId,
    inventory: &Reader,
    unconfirmed: impl Fn(&str) -> T,
) -> Result<Option<T>, ReadFailure> {
    let outcome = match active_write_job(slot, connection, id)?.read_finished(inventory) {
        Ok(false) => None,
        Ok(true) => {
            let job = slot.take().expect("active device write");
            Some(
                job.finish()
                    .unwrap_or_else(|_| unconfirmed("Device worker stopped unexpectedly")),
            )
        }
        Err(ErrorCode::Expired) => Some(unconfirmed("Device write expired before confirmation")),
        Err(_) => Some(unconfirmed("USB connection changed during device write")),
    };
    Ok(outcome)
}

fn error(code: ErrorCode, message: impl Into<String>) -> ResponseBody {
    ResponseBody::Error {
        code,
        message: message.into(),
    }
}

impl Session {
    pub fn start(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        if let Some(job) = &self.job {
            if job.blocks_new() {
                return error(
                    ErrorCode::Busy,
                    "A DPI read is already active on this connection",
                );
            }
            self.job = None;
        }
        let Some(provider) = provider.cloned() else {
            return error(ErrorCode::Unavailable, "Native DPI reads are disabled");
        };
        let snapshot = inventory.freeze();
        let inventory_revision = snapshot.status.revision;
        let target = match snapshot.resolve_connection(connection) {
            Ok(target) if target.supports_mouse_dpi_read() => target,
            Ok(_) => {
                return error(
                    ErrorCode::Unavailable,
                    "DPI reads are unavailable for this USB connection",
                );
            }
            Err(e) => return error(ErrorCode::Unavailable, e.to_string()),
        };
        match Job::launch(
            "razinux-dpi-read",
            target,
            inventory_revision,
            move |target, stop| provider(target, stop),
        ) {
            Ok(job) => {
                let id = job.id;
                self.job = Some(job);
                ResponseBody::DpiReadStarted {
                    connection,
                    job: id,
                }
            }
            Err(e) => error(ErrorCode::Unavailable, e.to_string()),
        }
    }

    pub fn poll(
        &mut self,
        connection: UsbConnectionId,
        id: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        let Some(job) = &mut self.job else {
            return error(ErrorCode::InvalidRequest, "No active DPI read");
        };
        if job.id != id || job.target.handle != connection {
            return error(
                ErrorCode::InvalidRequest,
                "DPI read identity does not match",
            );
        }
        let finished = match job.read_finished(inventory) {
            Ok(finished) => finished,
            Err(ErrorCode::Expired) => return error(ErrorCode::Expired, "DPI read expired"),
            Err(code) => return error(code, "USB connection changed during the DPI read"),
        };
        if !finished {
            return ResponseBody::DpiReadStatus {
                connection,
                job: id,
                observation: None,
            };
        }
        let job = self.job.take().expect("active DPI read");
        let target = job.target.clone();
        match job.finish() {
            Ok(Ok(data)) if data.is_valid_for(&target) => ResponseBody::DpiReadStatus {
                connection,
                job: id,
                observation: Some(data),
            },
            Ok(Ok(_)) => error(ErrorCode::Unavailable, "Invalid DPI observation"),
            Ok(Err(message)) => error(
                ErrorCode::Unavailable,
                message.chars().take(512).collect::<String>(),
            ),
            Err(_) => error(
                ErrorCode::Unavailable,
                "DPI read worker stopped unexpectedly",
            ),
        }
    }
}

impl Client {
    /// Start and poll on the same socket. Each call waits for an IPC reply only.
    pub fn start_dpi_read(&mut self, connection: UsbConnectionId) -> io::Result<ProfileId> {
        match self.request_with_budget(RequestBody::DpiReadStart { connection }, FRAME_TIMEOUT)? {
            ResponseBody::DpiReadStarted {
                connection: target,
                job,
            } if target == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Unexpected DPI read acknowledgement"),
        }
    }

    pub fn poll_dpi_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<DpiObservation>> {
        match self
            .request_with_budget(RequestBody::DpiReadPoll { connection, job }, FRAME_TIMEOUT)?
        {
            ResponseBody::DpiReadStatus {
                connection: target,
                job: id,
                observation,
            } if target == connection
                && id == job
                && observation.as_ref().is_none_or(DpiObservation::is_valid) =>
            {
                Ok(observation)
            }
            _ => self.reject("Invalid DPI read response"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::inventory::{UsbGeneration, UsbParent};

    #[test]
    fn expired_read_returns_without_joining_and_holds_its_slot_until_exit() {
        let connection = UsbConnectionId::new_v4();
        let id = ProfileId::new_v4();
        // Expiry is independent of device type and takes precedence over lookup.
        let target = UsbConnection {
            handle: connection,
            parent: UsbParent {
                generation: UsbGeneration {
                    sysfs_path: Vec::new(),
                    device: 0,
                    inode: 0,
                    changed: 0,
                    changed_ns: 0,
                },
                vendor_id: 0,
                product_id: 0,
                product: None,
            },
            endpoints: vec![],
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let (release, gate) = std::sync::mpsc::channel();
        let worker = thread::spawn(move || {
            let _ = gate.recv_timeout(Duration::from_secs(2));
            Err("finished".into())
        });
        let mut session = Session {
            job: Some(Job {
                id,
                target,
                second_target: None,
                inventory_revision: 0,
                expires: Instant::now(),
                invalidated: false,
                cancel: cancel.clone(),
                worker: Some(worker),
            }),
            ..Session::default()
        };
        let inventory = Reader::disabled();
        assert!(matches!(
            session.poll(connection, id, &inventory),
            ResponseBody::Error {
                code: ErrorCode::Expired,
                ..
            }
        ));
        assert!(cancel.load(Ordering::Acquire));
        assert!(matches!(
            session.start(connection, &inventory, None),
            ResponseBody::Error {
                code: ErrorCode::Busy,
                ..
            }
        ));
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while !session.job.as_ref().unwrap().is_finished() {
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
        assert!(matches!(
            session.start(connection, &inventory, None),
            ResponseBody::Error {
                code: ErrorCode::Unavailable,
                ..
            }
        ));
        assert!(session.job.is_none());
    }
}
