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

pub(crate) fn write_input_inventory(
    writer: &mut impl Write,
    inventory: &razinux_platform::input_sources::InputInventory,
    json: bool,
) -> io::Result<()> {
    if json {
        serde_json::to_writer(&mut *writer, inventory).map_err(io::Error::other)?;
        writeln!(writer)?;
    } else {
        writeln!(
            writer,
            "Linux input sources (metadata only; no event streams opened; read access untested):"
        )?;
        for source in &inventory.sources {
            let selection = &source.selection;
            let id = selection.identity;
            let node = selection.node;
            writeln!(
                writer,
                "{:?} {:?} (input ID {:04x}:{:04x}:{:04x}:{:04x}; node filesystem={}, inode={}, device={}; not stable physical identity)",
                OsStr::from_bytes(&selection.path),
                source.name.as_deref().map(OsStr::from_bytes),
                id.bus,
                id.vendor,
                id.product,
                id.version,
                node.filesystem,
                node.inode,
                node.device
            )?;
        }
        if inventory.sources.is_empty() {
            writeln!(writer, "No Linux input sources were observed.")?;
        }
        writeln!(
            writer,
            "Unavailable or changing entries: {}",
            inventory.unavailable_entries
        )?;
    }
    Ok(())
}

pub fn input_sources(json: bool) -> ExitCode {
    let result = (|| -> io::Result<()> {
        let executable = crate::worker_executable()?;
        let pool = razinux_service::isolated_worker::WorkerPool::new(1)?;
        let inventory = razinux::input_worker::capture_sources_collected(
            &executable,
            &pool,
            std::time::Duration::from_secs(10),
            &std::sync::atomic::AtomicBool::new(false),
        )?;
        write_input_inventory(&mut io::stdout().lock(), &inventory, json)?;
        Ok(())
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Cannot enumerate Linux input sources: {error}");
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
    let runtime = device_lock_directory();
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
    match report_status(&mut io::stdout().lock(), |query| session.query(query)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Keep device locks common to CLI diagnostics and all private session sockets.
pub(crate) fn device_lock_directory() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(format!(
                "/run/user/{}",
                razinux_platform::hid::current_user_id()
            ))
        })
}

/// The production getter sequence, shared by the CLI and inert pipe fixtures.
/// Stop after any uncertain getter or output failure; do not replay operations.
pub(crate) fn report_status(
    writer: &mut impl Write,
    mut query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    for query in [
        Query::FirmwareVersion {},
        Query::DeviceMode {},
        Query::Dpi { class_id: 0 },
        Query::Polling {},
        Query::ProfilePolling { profile_id: 1 },
        Query::Serial {},
        Query::Edition {},
        Query::Sideplate {},
        Query::ActiveProfile {},
        Query::ProfileCount {},
        Query::ProfileList {},
        Query::NormalStages {},
        Query::DeviceMode {}, // Observe the mode again; never change it to make a read work.
    ] {
        let value =
            query_device(query).map_err(|error| format!("Query {query:?} failed: {error}"))?;
        write_status_response(writer, &value)
            .map_err(|error| format!("Cannot print getter observation: {error}"))?;
    }
    Ok(())
}

/// Render observations, keeping raw onboard IDs and incomplete lists explicit.
/// Serial display is informational and is never used to bind a physical device.
pub(crate) fn write_status_response(writer: &mut impl Write, value: &Response) -> io::Result<()> {
    match value {
        Response::DeviceMode { mode, parameter } => {
            writeln!(writer, "Device mode: {mode}, parameter: {parameter}")
        }
        Response::Polling { rate } => {
            writeln!(writer, "Global polling response: {} Hz", rate.hertz())
        }
        Response::Firmware { major, minor } => {
            writeln!(writer, "Firmware response: {major}.{minor}")
        }
        Response::Dpi { class_id, x, y, z } => {
            writeln!(writer, "DPI class {class_id}: X={x}, Y={y}, Z={z}")
        }
        Response::ProfilePolling { profile_id, rate } => {
            writeln!(writer, "Polling profile {profile_id}: {} Hz", rate.hertz())
        }
        Response::Serial { value } => writeln!(
            writer,
            "Reported serial (display only): {:?}",
            value.display_ascii()
        ),
        Response::Edition {
            keyboard_layout,
            edition,
            firmware_id,
        } => writeln!(
            writer,
            "Edition response: layout={keyboard_layout}, edition={edition}, firmware ID={firmware_id}"
        ),
        Response::Sideplate { status } => writeln!(writer, "Sideplate status: {status}"),
        Response::ActiveProfile { profile_id } => {
            writeln!(writer, "Active onboard profile ID: {profile_id}")
        }
        Response::ProfileCount { count } => writeln!(writer, "Profile-count response: {count}"),
        Response::ProfileList { value } => writeln!(
            writer,
            "Profile list: reported total {}, IDs {:?} ({})",
            value.reported_total,
            value.ids(),
            if value.is_complete() {
                "all reported entries received"
            } else {
                "incomplete"
            }
        ),
        Response::NormalStages { bank } => {
            writeln!(
                writer,
                "DPI stage bank: class {}, active {}, count {}",
                bank.class_id,
                bank.active_stage,
                bank.stages.len()
            )?;
            for row in &bank.stages {
                writeln!(
                    writer,
                    "  ID {}: X={}, Y={}, Z={}",
                    row.id, row.x, row.y, row.z
                )?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::inventory::{HidEndpoint, HidTransport};
    #[test]
    fn input_source_output_escapes_control_bytes_and_json_preserves_raw_selection() {
        use razinux_platform::{input_capture::InputIdentity, input_sources::*};
        let value = InputInventory {
            sources: vec![InputSource {
                selection: InputSelection {
                    path: b"/input/\xff\x1b\n".to_vec(),
                    identity: InputIdentity {
                        bus: 6,
                        vendor: 0,
                        product: 0,
                        version: 1,
                    },
                    node: InputNodeStamp {
                        filesystem: 6,
                        inode: 137,
                        device: 3394,
                    },
                },
                name: Some(b"name\x1b[31m\n".to_vec()),
                phys: None,
                capabilities: RawInputCapabilities::default(),
            }],
            unavailable_entries: 1,
        };
        let mut output = vec![];
        write_input_inventory(&mut output, &value, false).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(!text.contains('\x1b'));
        assert_eq!(text.lines().count(), 3);
        let mut output = vec![];
        write_input_inventory(&mut output, &value, true).unwrap();
        let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(
            json["sources"][0]["selection"]["path"],
            serde_json::json!([47, 105, 110, 112, 117, 116, 47, 255, 27, 10])
        );
        assert_eq!(json["unavailable_entries"], 1);
    }
    #[test]
    fn generic_inventory_prints_unknown_models_and_escapes_device_controlled_text() {
        let devices = vec![HidEndpoint {
            association: razinux_core::inventory::HidAssociation::Unresolved,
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

    #[test]
    fn read_state_output_keeps_incomplete_profiles_and_reported_identity_explicit() {
        use razinux_protocol::naga_pro::{ProfileListObservation, ReportedSerial};
        let mut output = Vec::new();
        for value in [
            Response::ProfileCount { count: 1 },
            Response::ProfileList {
                value: ProfileListObservation {
                    reported_total: 5,
                    returned: vec![1],
                },
            },
            Response::Sideplate { status: 4 },
            Response::ActiveProfile { profile_id: 1 },
            Response::Serial {
                value: ReportedSerial { raw: [0; 22] },
            },
        ] {
            write_status_response(&mut output, &value).unwrap();
        }
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("Profile-count response: 1"));
        assert!(text.contains("reported total 5, IDs [1] (incomplete)"));
        assert!(text.contains("Sideplate status: 4"));
        assert!(text.contains("Active onboard profile ID: 1"));
        assert!(text.contains("Reported serial (display only): \"\""));
        assert!(!text.contains("NOSERIALNUMBER"));
    }
    #[test]
    fn production_diagnostic_loop_stops_at_first_getter_failure_without_replay() {
        let mut calls = Vec::new();
        let mut output = Vec::new();
        let result = report_status(&mut output, |query| {
            calls.push(query);
            if calls.len() == 1 {
                Ok(Response::Firmware { major: 2, minor: 1 })
            } else {
                Err("uncertain operation".into())
            }
        });
        assert_eq!(calls, vec![Query::FirmwareVersion {}, Query::DeviceMode {}]);
        assert!(result.unwrap_err().contains("uncertain operation"));
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "Firmware response: 2.1\n"
        );
    }

    #[test]
    fn production_diagnostic_loop_stops_before_next_getter_when_output_fails() {
        struct Broken;
        impl Write for Broken {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::from(io::ErrorKind::BrokenPipe))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut calls = Vec::new();
        assert!(
            report_status(&mut Broken, |query| {
                calls.push(query);
                Ok(Response::Firmware { major: 2, minor: 1 })
            })
            .is_err()
        );
        assert_eq!(calls, vec![Query::FirmwareVersion {}]);
    }
}
