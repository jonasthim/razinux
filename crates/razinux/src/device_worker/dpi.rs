//! Single read of the observed Naga class-1 bank. Evidence and limits are in
//! docs/research/naga-read-state.md, including the independent 0090 capture.
use super::{
    client::{command, exchange_until},
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{
        HidAssociation, HidTransport, NAGA_PRO_RECEIVER_PID, UsbConnection, UsbGeneration,
    },
    ipc::{DpiObservation, NagaReceiverObservation, NagaReceiverRead},
};
use razinux_platform::hid::{
    ControlDevice, DiagnosticError, DiagnosticSession, UsbParentObservation,
    discover_naga_controls, discover_viper_mini_controls,
};
use razinux_protocol::naga_pro::{PollingRate, Query, Response, VIPER_MINI_PRODUCT_ID};
use razinux_service::isolated_worker::{ProcessWorker, WorkerPool};
use serde::{Deserialize, Serialize};
use std::{
    os::unix::ffi::OsStrExt,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

/// Created by the resident from a resolved handle. Public clients supply no paths.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Target {
    generation: UsbGeneration,
    product_id: u16,
    node: Vec<u8>,
}
impl Target {
    fn from_connection(connection: &UsbConnection) -> Result<Self, String> {
        if !connection.supports_naga_dpi_read() {
            return Err("Missing or ambiguous Naga control interface".into());
        }
        Self::bind(connection)
    }

    fn bind(connection: &UsbConnection) -> Result<Self, String> {
        let parent = &connection.parent;
        let control = connection
            .endpoints
            .iter()
            .find(|e| e.interface == 0)
            .ok_or("Missing mouse control interface")?;
        if control.transport != HidTransport::Usb
            || control.vendor_id != parent.vendor_id
            || control.product_id != parent.product_id
            || !matches!(&control.association, HidAssociation::Usb {handle, parent: owner} if *handle == connection.handle && owner == parent)
        {
            return Err("Ambiguous or inconsistent mouse control interface".into());
        }
        Ok(Self {
            generation: parent.generation.clone(),
            product_id: parent.product_id,
            node: control.path.clone(),
        })
    }

    fn matches_parent(&self, parent: &UsbParentObservation) -> bool {
        parent.vendor_id == 0x1532
            && parent.product_id == self.product_id
            && parent.sysfs_path.as_os_str().as_bytes() == self.generation.sysfs_path
            && parent.device == self.generation.device
            && parent.inode == self.generation.inode
            && parent.changed == self.generation.changed
            && parent.changed_ns == self.generation.changed_ns
    }

    fn verify(&self, candidate: &ControlDevice) -> Result<UsbParentObservation, String> {
        let parent = candidate.usb_parent().map_err(|e| e.to_string())?;
        if !self.matches_parent(&parent) {
            return Err("Selected USB connection generation changed".into());
        }
        Ok(parent)
    }

    fn find_control(&self) -> Result<ControlDevice, String> {
        let candidate = if self.product_id == VIPER_MINI_PRODUCT_ID {
            discover_viper_mini_controls()
        } else {
            discover_naga_controls()
        }
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|c| c.product_id() == self.product_id && c.path().to_bytes() == self.node)
        .ok_or("Selected mouse control interface has disappeared")?;
        Ok(candidate)
    }

    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    pub(super) fn keyboard_lab_token(
        connection: &UsbConnection,
    ) -> Result<razinux_platform::hid::ControlToken, String> {
        if !connection.is_keyboard_slot_lab_connection() {
            return Err("Selected USB connection does not support the keyboard slot lab".into());
        }
        let target = Self::from_connection(connection)?;
        let candidate = target.find_control()?;
        target.verify(&candidate)?;
        Ok(candidate.token())
    }

    fn open(
        &self,
        runtime: &Path,
    ) -> Result<(ControlDevice, UsbParentObservation, DiagnosticSession), String> {
        let candidate = self.find_control()?;
        let parent = self.verify(&candidate)?;
        let session =
            DiagnosticSession::open(&candidate, runtime).map_err(|error| match error {
                DiagnosticError::Io(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    "Another operation is using this mouse. Try again when it finishes.".to_owned()
                }
                DiagnosticError::Io(e) => format!("Cannot open the selected mouse: {e}"),
                DiagnosticError::Hid(e) => format!("Cannot open the selected mouse: {e}"),
                other => format!("Cannot open the selected mouse: {other:?}"),
            })?;
        Ok((candidate, parent, session))
    }

    pub(super) fn read(&self, runtime: &Path) -> Result<DpiObservation, String> {
        let (candidate, _parent, mut session) = self.open(runtime)?;
        let mut query = |query| {
            self.verify(&candidate)?;
            session
                .query(query)
                .map_err(|e| format!("DPI observation failed: {e:?}"))
        };
        let observation = if self.product_id == VIPER_MINI_PRODUCT_ID {
            observe_viper_mini(&mut query)?
        } else {
            observe(self.product_id, &mut query)?
        };
        #[cfg(feature = "naga-dpi-wired")]
        let observation = DpiObservation {
            wired_dpi_ready: self.product_id == razinux_core::inventory::NAGA_PRO_WIRED_PID
                && razinux_core::ipc::DpiApplyDraft::supports_wired_dpi_baseline(&observation.bank)
                && session.wired_active_dpi_ready(&_parent),
            ..observation
        };
        self.verify(&candidate)?;
        Ok(observation)
    }
}

#[cfg(any(
    feature = "naga-dpi-write-lab",
    feature = "viper-dpi-write-lab",
    feature = "naga-dpi-wired"
))]
mod apply;
#[cfg(any(
    feature = "naga-dpi-write-lab",
    feature = "viper-dpi-write-lab",
    feature = "naga-dpi-wired"
))]
pub(crate) use apply::apply_mouse_dpi;
mod battery;
mod buttons;
#[cfg(feature = "viper-button-write-lab")]
mod viper_button_apply;
#[cfg(feature = "viper-button-write-lab")]
pub(crate) use viper_button_apply::apply_viper_button;
#[cfg(feature = "viper-button-read-lab")]
mod viper_buttons;
#[cfg(feature = "viper-button-read-lab")]
pub(crate) use viper_buttons::read_viper_buttons;
mod connection;
#[cfg(feature = "naga-wired-wheel-lighting-trial")]
mod wheel_lighting_trial;
#[cfg(feature = "naga-wired-wheel-lighting-trial")]
pub(crate) use wheel_lighting_trial::run_wheel_lighting_trial;
mod effects;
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
mod sensor;
#[cfg(any(
    feature = "naga-side-button-write-lab",
    feature = "naga-side-button-wired-trial"
))]
mod side_button_apply;
pub(crate) use battery::{observe_battery, read_naga_battery};
pub(crate) use buttons::{observe_button_assignments, read_naga_buttons, read_naga_sideplate};
pub(crate) use connection::{read_naga_connections, read_naga_identity};
pub(crate) use effects::{observe_effects, read_naga_effects};
pub(crate) use lighting::{observe_lighting, read_mouse_lighting};
#[cfg(feature = "naga-lighting-write-lab")]
pub(crate) use lighting_apply::apply_mouse_lighting;
#[cfg(feature = "naga-lighting-write-lab")]
pub(crate) use lighting_preview::preview_naga_lighting;
pub(crate) use onboard::{observe_extended_firmware, observe_onboard, read_naga_onboard};
#[cfg(feature = "naga-onboard-profile-write-lab")]
pub(crate) use onboard_apply::apply_naga_onboard;
#[cfg(any(
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab"
))]
pub(crate) use polling_apply::apply_mouse_polling;
pub(crate) use power::{observe_power, read_naga_power};
#[cfg(feature = "naga-power-write-lab")]
pub(crate) use power_apply::apply_naga_power;
pub(crate) use sensor::{observe_sensor, read_naga_sensor};
#[cfg(any(
    feature = "naga-side-button-write-lab",
    feature = "naga-side-button-wired-trial"
))]
pub(crate) use side_button_apply::apply_naga_side_button;

fn observe(
    product_id: u16,
    mut query: impl FnMut(Query) -> Result<Response, String>,
) -> Result<DpiObservation, String> {
    let receiver = product_id == NAGA_PRO_RECEIVER_PID;
    if receiver {
        require_active_receiver(&mut query)?;
    }
    let firmware = match query(Query::FirmwareVersion {})? {
        Response::Firmware { major: 2, minor: 1 } => [2, 1],
        _ => return Err("DPI observation requires measured firmware 2.1".into()),
    };
    let mode = Response::DeviceMode {
        mode: 0,
        parameter: 0,
    };
    if query(Query::DeviceMode {})? != mode {
        return Err("DPI observation requires measured device mode 0, parameter 0".into());
    }
    let bank = match query(Query::NormalStages {})? {
        Response::NormalStages { bank } if bank.is_structurally_valid() => bank,
        _ => return Err("Invalid normal DPI stage response".into()),
    };
    let profile_one_polling_rate = observe_profile_one_polling(&mut query);
    if receiver {
        require_active_receiver(&mut query).map_err(|error| {
            format!("Could not confirm receiver link after performance read: {error}")
        })?;
    }
    if query(Query::DeviceMode {})? != mode {
        return Err("Device mode changed during DPI observation".into());
    }
    Ok(DpiObservation {
        firmware,
        mode: [0, 0],
        bank,
        profile_one_polling_rate,
        #[cfg(feature = "naga-dpi-wired")]
        wired_dpi_ready: false,
        device_polling_rate: None,
    })
}

fn require_active_receiver(
    query: &mut impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    match query(Query::ReceiverLink {})? {
        Response::ReceiverLink { raw: 1 } => Ok(()),
        Response::ReceiverLink { raw: 0 } => Err("The receiver has no active mouse link".into()),
        Response::ReceiverLink { raw } => {
            Err(format!("Unrecognised receiver link status (raw {raw})"))
        }
        _ => Err("Unexpected receiver link response".into()),
    }
}

fn observe_profile_one_polling(
    query: &mut impl FnMut(Query) -> Result<Response, String>,
) -> Option<PollingRate> {
    let active = Response::ActiveProfile { profile_id: 1 };
    if query(Query::ActiveProfile {}).ok()? != active {
        return None;
    }
    let Response::ProfilePolling {
        profile_id: 1,
        rate,
    } = query(Query::ProfilePolling { profile_id: 1 }).ok()?
    else {
        return None;
    };
    (query(Query::ActiveProfile {}).ok()? == active).then_some(rate)
}

pub(crate) fn observe_viper_mini(
    mut query: impl FnMut(Query) -> Result<Response, String>,
) -> Result<DpiObservation, String> {
    if query(Query::FirmwareVersion {})? != (Response::Firmware { major: 1, minor: 3 }) {
        return Err("Viper Mini observation requires measured firmware 1.3".into());
    }
    let mode = Response::DeviceMode {
        mode: 0,
        parameter: 0,
    };
    if query(Query::DeviceMode {})? != mode {
        return Err("Viper Mini observation requires mode 0/0".into());
    }
    let Response::Polling { rate } = query(Query::Polling {})? else {
        return Err("Invalid device-wide polling response".into());
    };
    let bank = match query(Query::NormalStages {})? {
        Response::NormalStages { bank } if bank.is_structurally_valid() => bank,
        _ => return Err("Invalid normal DPI stage response".into()),
    };
    if query(Query::DeviceMode {})? != mode {
        return Err("Device mode changed during the Viper Mini observation".into());
    }
    Ok(DpiObservation {
        firmware: [1, 3],
        mode: [0, 0],
        bank,
        profile_one_polling_rate: None,
        #[cfg(feature = "naga-dpi-wired")]
        wired_dpi_ready: false,
        device_polling_rate: Some(rate),
    })
}

pub(crate) fn read_mouse_dpi(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<DpiObservation, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_mouse_dpi_read() {
        return Err("Missing or ambiguous mouse control interface".into());
    }
    let target = Target::bind(connection)?;
    if cancel.load(Ordering::Acquire) {
        return Err("DPI observation cancelled".into());
    }
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadDpi {
            target,
            runtime: runtime.into(),
        },
        deadline,
        cancel,
    )?;
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("DPI observation cancelled or expired".into());
    }
    match reply {
        Reply::Dpi { observation } if observation.is_valid_for(connection) => {
            worker
                .finish_one_shot(deadline, cancel)
                .map_err(|error| error.to_string())?;
            Ok(observation)
        }
        _ => Err("Invalid DPI observation from worker".into()),
    }
}

impl Target {
    pub(super) fn read_receiver_link(
        &self,
        runtime: &Path,
        read: NagaReceiverRead,
    ) -> Result<NagaReceiverObservation, String> {
        if self.product_id != NAGA_PRO_RECEIVER_PID {
            return Err("Link reads require the Naga Pro wireless dongle".into());
        }
        let (candidate, _, mut session) = self.open(runtime)?;
        let mut query = |request| {
            self.verify(&candidate)?;
            session.query(request).map_err(|error| format!("{error:?}"))
        };
        let observation = match read {
            NagaReceiverRead::Link => {
                let Response::ReceiverLink { raw } = query(Query::ReceiverLink {})? else {
                    return Err("Unexpected receiver link response".into());
                };
                NagaReceiverObservation {
                    link: raw,
                    firmware: None,
                }
            }
            NagaReceiverRead::Firmware => NagaReceiverObservation {
                link: 0,
                firmware: Some(crate::diagnostics::observe_receiver_firmware(query)?),
            },
        };
        self.verify(&candidate)?;
        Ok(observation)
    }
}

pub(crate) fn read_naga_receiver_link(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    read: NagaReceiverRead,
    cancel: &AtomicBool,
) -> Result<NagaReceiverObservation, String> {
    if !connection.supports_naga_receiver_link_read() || cancel.load(Ordering::Acquire) {
        return Err("Receiver link read is unavailable for this connection".into());
    }
    let target = Target::from_connection(connection)?;
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadReceiverLink {
            target,
            runtime: runtime.into(),
            read,
        },
        deadline,
        cancel,
    )?;
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("Receiver link observation cancelled or expired".into());
    }
    match reply {
        Reply::ReceiverLink { observation } if read.matches(observation) => Ok(observation),
        _ => Err("Invalid receiver link readback".into()),
    }
}

fn start_worker(
    pool: &WorkerPool,
    connection: &UsbConnection,
    deadline: Instant,
    cancel: &AtomicBool,
) -> Result<ProcessWorker, String> {
    let mut worker = pool
        .spawn(&format!("mouse-control:{}", connection.handle), command()?)
        .map_err(|error| error.to_string())?;
    match exchange_until(
        &mut worker,
        &Operation::Hello {},
        deadline.min(Instant::now() + Duration::from_secs(2)),
        cancel,
    )? {
        Reply::Hello {
            parent_pid,
            termination_guard: true,
        } if parent_pid == std::process::id() => Ok(worker),
        _ => Err("Device worker parent guard not confirmed".into()),
    }
}

#[cfg(test)]
mod tests;
