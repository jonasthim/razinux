//! Single read of the observed Naga class-1 bank. Evidence and limits are in
//! docs/research/naga-read-state.md, including the independent 0090 capture.
use super::{
    client::{command, exchange_until},
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{HidAssociation, HidTransport, UsbConnection, UsbGeneration},
    ipc::DpiObservation,
};
use razinux_platform::hid::{
    ControlDevice, DiagnosticError, DiagnosticSession, UsbParentObservation, discover_naga_controls,
};
use razinux_protocol::naga_pro::{Query, Response};
use razinux_service::isolated_worker::WorkerPool;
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
        let parent = &connection.parent;
        if !connection.supports_naga_dpi_read() {
            return Err("Missing or ambiguous Naga control interface".into());
        }
        let control = connection
            .endpoints
            .iter()
            .find(|e| e.interface == 0)
            .ok_or("Missing Naga control interface")?;
        if control.transport != HidTransport::Usb
            || control.vendor_id != parent.vendor_id
            || control.product_id != parent.product_id
            || !matches!(&control.association, HidAssociation::Usb {handle, parent: owner} if *handle == connection.handle && owner == parent)
        {
            return Err("Ambiguous or inconsistent Naga control interface".into());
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

    fn verify(&self, candidate: &ControlDevice) -> Result<(), String> {
        let parent = candidate.usb_parent().map_err(|e| e.to_string())?;
        if !self.matches_parent(&parent) {
            return Err("Selected USB connection generation changed".into());
        }
        Ok(())
    }

    pub(super) fn read(&self, runtime: &Path) -> Result<DpiObservation, String> {
        let candidates = discover_naga_controls().map_err(|e| e.to_string())?;
        let candidate = candidates
            .iter()
            .find(|c| c.product_id() == self.product_id && c.path().to_bytes() == self.node)
            .ok_or("Selected Naga control interface has disappeared")?;
        self.verify(candidate)?;
        let mut session =
            DiagnosticSession::open(candidate, runtime).map_err(|error| match error {
                DiagnosticError::Io(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    "Another operation is using this mouse. Try again when it finishes.".to_owned()
                }
                DiagnosticError::Io(e) => format!("Cannot open the selected Naga: {e}"),
                DiagnosticError::Hid(e) => format!("Cannot open the selected Naga: {e}"),
                other => format!("Cannot open the selected Naga: {other:?}"),
            })?;
        let observation = observe(|query| {
            self.verify(candidate)?;
            session
                .query(query)
                .map_err(|e| format!("DPI observation failed: {e:?}"))
        })?;
        self.verify(candidate)?;
        Ok(observation)
    }
}

fn observe(
    mut query: impl FnMut(Query) -> Result<Response, String>,
) -> Result<DpiObservation, String> {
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
    if query(Query::DeviceMode {})? != mode {
        return Err("Device mode changed during DPI observation".into());
    }
    Ok(DpiObservation {
        firmware,
        mode: [0, 0],
        bank,
    })
}

pub(crate) fn read_naga_dpi(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<DpiObservation, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    let target = Target::from_connection(connection)?;
    if cancel.load(Ordering::Acquire) {
        return Err("DPI observation cancelled".into());
    }
    let mut worker = pool
        .spawn(&format!("dpi:{}", connection.handle), command()?)
        .map_err(|e| e.to_string())?;
    match exchange_until(
        &mut worker,
        &Operation::Hello {},
        deadline.min(Instant::now() + Duration::from_secs(2)),
        cancel,
    )? {
        Reply::Hello {
            parent_pid,
            termination_guard: true,
        } if parent_pid == std::process::id() => {}
        _ => return Err("DPI worker parent guard not confirmed".into()),
    }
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
        Reply::Dpi { observation } if observation.is_valid() => Ok(observation),
        _ => Err("Invalid DPI observation from worker".into()),
    }
}

#[cfg(test)]
mod tests;
