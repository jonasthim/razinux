use razinux_platform::hid::{ControlDevice, DiagnosticSession, Query, discover_naga_controls};
use razinux_protocol::naga_pro::Response;
use std::{env, ffi::OsStr, os::unix::ffi::OsStrExt, path::PathBuf, process::ExitCode};

fn discover() -> Result<Vec<ControlDevice>, ExitCode> {
    discover_naga_controls().map_err(|error| {
        eprintln!("Cannot enumerate HID control interfaces: {error}");
        ExitCode::FAILURE
    })
}

pub fn list() -> ExitCode {
    let devices = match discover() {
        Ok(devices) => devices,
        Err(code) => return code,
    };
    if devices.is_empty() {
        println!("No complete Naga Pro USB control interfaces were readable.");
    }
    for device in devices {
        println!(
            "1532:{:04x} {:?} (control interface 0; discovered, unverified)",
            device.product_id(),
            device.path()
        );
    }
    ExitCode::SUCCESS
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
    let mut session = match DiagnosticSession::open(candidate, &runtime) {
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
        Query::FirmwareVersion,
        Query::DeviceMode,
        Query::Dpi { class_id: 0 },
        Query::Polling,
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
