use razinux_platform::hid::{ControlDevice, Query, discover_naga_controls};
use razinux_protocol::naga_pro::Response;
use std::{
    env,
    ffi::OsStr,
    io::{self, Write},
    os::unix::ffi::OsStrExt,
    path::PathBuf,
    process::ExitCode,
};

fn discover() -> Result<Vec<ControlDevice>, ExitCode> {
    discover_naga_controls().map_err(|error| {
        eprintln!("Cannot enumerate HID control interfaces: {error}");
        ExitCode::FAILURE
    })
}

pub(crate) fn write_hid_inventory(
    writer: &mut impl Write,
    devices: &[razinux_core::inventory::HidEndpoint],
) -> io::Result<()> {
    if devices.is_empty() {
        writeln!(writer, "No Razer HID interfaces were enumerated.")?;
    }
    for device in devices {
        writeln!(
            writer,
            "{:04x}:{:04x} {:?} {:?} (bus {:?}; interface {}; discovered, feature support unverified)",
            device.vendor_id,
            device.product_id,
            OsStr::from_bytes(&device.path),
            device.product.as_deref().unwrap_or("Unnamed HID device"),
            device.transport,
            device.interface
        )?;
    }
    Ok(())
}

pub fn list() -> ExitCode {
    let devices = match razinux_service::isolated_worker::WorkerPool::new(1)
        .map_err(|e| e.to_string())
        .and_then(|pool| {
            crate::device_worker::capture_inventory(
                &pool,
                &std::sync::atomic::AtomicBool::new(false),
            )
        }) {
        Ok(devices) => devices,
        Err(error) => {
            eprintln!("Cannot enumerate Razer HID interfaces: {error}");
            return ExitCode::FAILURE;
        }
    };
    match write_hid_inventory(&mut io::stdout().lock(), &devices) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Cannot print HID inventory: {error}");
            ExitCode::FAILURE
        }
    }
}

pub fn status(path: Option<&OsStr>) -> ExitCode {
    let devices = match discover() {
        Ok(devices) => devices,
        Err(code) => return code,
    };
    let selected: Vec<_> = devices
        .iter()
        .filter(|device| path.is_none_or(|path| device.path().to_bytes() == path.as_bytes()))
        .collect();
    let candidate = match selected.as_slice() {
        [candidate] => *candidate,
        [] => {
            eprintln!("No matching Naga Pro USB control interface. Run razinux hid-devices.");
            return ExitCode::FAILURE;
        }
        _ => {
            eprintln!("Multiple Naga Pro control interfaces found; select one with --device PATH.");
            return ExitCode::from(2);
        }
    };
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(format!(
                "/run/user/{}",
                razinux_platform::hid::current_user_id()
            ))
        });
    let mut session = match crate::device_worker::Session::open(candidate, &runtime) {
        Ok(session) => session,
        Err(error) => {
            eprintln!(
                "Cannot open {:?}: {error:?}\nSee docs/device-access.md for Linux access setup.",
                candidate.path()
            );
            return ExitCode::FAILURE;
        }
    };
    println!(
        "1532:{:04x} {:?} (read-only diagnostics; hardware comparison pending)",
        candidate.product_id(),
        candidate.path()
    );
    for query in [
        Query::FirmwareVersion {},
        Query::DeviceMode {},
        Query::Dpi { class_id: 0 },
        Query::Polling {},
        Query::ProfilePolling { profile_id: 1 },
    ] {
        match session.query(query) {
            Ok(Response::DeviceMode { mode, parameter }) => {
                println!("Device mode: {mode}, parameter: {parameter}")
            }
            Ok(Response::Polling { rate }) => {
                println!("Global polling response: {} Hz", rate.hertz())
            }
            Ok(Response::Firmware { major, minor }) => {
                println!("Firmware response: {major}.{minor}")
            }
            Ok(Response::Dpi { class_id, x, y, z }) => {
                println!("DPI class {class_id}: X={x}, Y={y}, Z={z}")
            }
            Ok(Response::ProfilePolling { profile_id, rate }) => {
                println!("Polling profile {profile_id}: {} Hz", rate.hertz())
            }
            Err(error) => {
                eprintln!("Query {query:?} failed: {error:?}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::inventory::{HidEndpoint, HidTransport};
    #[test]
    fn generic_inventory_prints_unknown_models_and_escapes_device_controlled_text() {
        let devices = vec![HidEndpoint {
            path: b"/dev/hidraw5".to_vec(),
            vendor_id: 0x1532,
            product_id: 0xffff,
            interface: 7,
            transport: HidTransport::Bluetooth,
            product: Some("Device\x1b[31m\nName".into()),
        }];
        let mut output = vec![];
        write_hid_inventory(&mut output, &devices).unwrap();
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("1532:ffff"));
        assert!(output.contains("Bluetooth"));
        assert!(output.contains("interface 7"));
        assert!(output.contains("unverified"));
        assert!(!output.contains('\x1b'));
        assert_eq!(output.lines().count(), 1);
    }
}
