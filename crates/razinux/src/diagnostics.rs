use razinux_platform::hid::{
    ControlDevice, Query, discover_naga_controls, discover_viper_mini_controls,
};
use razinux_protocol::naga_pro::{
    ButtonBankRow, NagaButton, RECEIVER_PRODUCT_ID, Response, VIPER_MINI_PRODUCT_ID,
    WIRED_PRODUCT_ID, battery_percent, effects, lighting::brightness_percent,
};
use std::{
    ffi::OsStr,
    io::{self, Write},
    os::unix::ffi::OsStrExt,
    path::PathBuf,
    process::ExitCode,
};

mod onboard_watch;
pub(crate) use onboard_watch::command as onboard_watch_command;

fn discover(readout: DeviceReadout) -> Result<Vec<ControlDevice>, ExitCode> {
    let devices = match readout {
        DeviceReadout::ViperMini | DeviceReadout::ViperMiniLighting => {
            discover_viper_mini_controls()
        }
        _ => discover_naga_controls(),
    };
    devices.map_err(|error| {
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeviceReadout {
    Status,
    Firmware,
    Identity,
    Wheel,
    ButtonAssignments,
    ButtonBanks,
    Lighting,
    BrightnessSelectors,
    HostLighting,
    Effects,
    Onboard,
    OnboardWatch(std::time::Duration),
    Battery,
    Power,
    Sensor,
    Receiver,
    ReceiverFirmware,
    ViperMini,
    ViperMiniLighting,
}

impl DeviceReadout {
    fn target(self) -> (Option<u16>, &'static str) {
        match self {
            Self::Status
            | Self::Battery
            | Self::Power
            | Self::Wheel
            | Self::ButtonAssignments
            | Self::Lighting
            | Self::Effects
            | Self::Onboard => (None, "Naga Pro"),
            Self::Receiver | Self::ReceiverFirmware => {
                (Some(RECEIVER_PRODUCT_ID), "Naga Pro receiver (1532:0090)")
            }
            Self::ViperMini | Self::ViperMiniLighting => {
                (Some(VIPER_MINI_PRODUCT_ID), "Viper Mini (1532:008a)")
            }
            _ => (Some(WIRED_PRODUCT_ID), "wired Naga Pro (1532:008f)"),
        }
    }
}

pub fn status(path: Option<&OsStr>, readout: DeviceReadout) -> ExitCode {
    let devices = match discover(readout) {
        Ok(devices) => devices,
        Err(code) => return code,
    };
    let (mut product, target_name) = readout.target();
    if matches!(
        readout,
        DeviceReadout::Battery
            | DeviceReadout::Power
            | DeviceReadout::Wheel
            | DeviceReadout::ButtonAssignments
            | DeviceReadout::Lighting
            | DeviceReadout::Effects
            | DeviceReadout::Onboard
    ) && path.is_none()
        && devices
            .iter()
            .any(|device| device.product_id() == WIRED_PRODUCT_ID)
    {
        product = Some(WIRED_PRODUCT_ID);
    }
    let selected: Vec<_> = devices
        .iter()
        .filter(|device| path.is_none_or(|path| device.path().to_bytes() == path.as_bytes()))
        .filter(|device| product.is_none_or(|pid| device.product_id() == pid))
        .collect();
    let candidate = match selected.as_slice() {
        [candidate] => *candidate,
        [] => {
            eprintln!("No matching {target_name} USB control interface. Run razinux hid-devices.");
            return ExitCode::FAILURE;
        }
        _ => {
            eprintln!(
                "Multiple {target_name} control interfaces found; select one with --device PATH."
            );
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
    if !matches!(readout, DeviceReadout::OnboardWatch(_)) {
        println!(
            "1532:{:04x} {:?} (read-only diagnostics)",
            candidate.product_id(),
            candidate.path()
        );
    }
    let mut output = io::stdout().lock();
    let mut query = |query| session.query(query);
    let result = match readout {
        DeviceReadout::Status => report_status(&mut output, query),
        DeviceReadout::Firmware => report_firmware(&mut output, query),
        DeviceReadout::Identity => crate::naga_connections::wired_identity(query).and_then(|key| {
            writeln!(output, "Wired Naga Pro identity key {key}").map_err(|error| error.to_string())
        }),
        DeviceReadout::Wheel => report_assignments(
            &mut output,
            candidate.product_id(),
            Some(NagaButton::WheelClick),
            query,
        ),
        DeviceReadout::ButtonAssignments => {
            report_assignments(&mut output, candidate.product_id(), None, query)
        }
        DeviceReadout::ButtonBanks => report_button_banks(&mut output, query),
        DeviceReadout::Lighting | DeviceReadout::ViperMiniLighting => {
            report_lighting(&mut output, candidate.product_id(), query)
        }
        DeviceReadout::BrightnessSelectors => report_brightness_selectors(&mut output, query),
        DeviceReadout::HostLighting => report_host_lighting(&mut output, query),
        DeviceReadout::Effects => report_effects(&mut output, candidate.product_id(), query),
        DeviceReadout::Onboard => report_onboard(&mut output, candidate.product_id(), query),
        DeviceReadout::OnboardWatch(duration) => onboard_watch::observe(
            &mut output,
            &candidate.path().to_string_lossy(),
            duration,
            query,
        ),
        DeviceReadout::Battery => report_battery(&mut output, candidate.product_id(), query),
        DeviceReadout::Power => report_power(&mut output, candidate.product_id(), query),
        DeviceReadout::ViperMini => report_viper_mini(&mut output, query),
        DeviceReadout::Sensor => report_sensor(&mut output, candidate.product_id(), query),
        DeviceReadout::Receiver => query(Query::ReceiverLink {}).and_then(|value| {
            write_status_response(&mut output, &value)
                .map_err(|error| format!("Cannot print receiver link observation: {error}"))
        }),
        DeviceReadout::ReceiverFirmware => report_receiver_firmware(&mut output, query),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn report_assignments(
    writer: &mut impl Write,
    product_id: u16,
    only: Option<NagaButton>,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let subject = if only == Some(NagaButton::WheelClick) {
        "Wheel"
    } else {
        "Button"
    };
    let observation =
        crate::device_worker::observe_button_assignments(product_id, only, query_device)?;
    if only.is_none() && !observation.is_valid_for(product_id) {
        return Err("Button readback was incomplete or changed during the observation".into());
    }
    writeln!(
        writer,
        "{subject} assignment observations · slot 1 · firmware 2.1 · mode 0/0 · sideplate {}",
        observation.sideplate_status
    )
    .map_err(|error| error.to_string())?;
    for sample in observation.samples {
        let button = sample.button;
        if only.is_none() {
            write!(writer, "{} (ID {}) · ", button.label(), button.selector())
                .map_err(|error| error.to_string())?;
        }
        write_status_response(
            writer,
            &Response::SlotOneButtonAssignment {
                button,
                requested_layer: sample.requested_layer,
                report: sample.report,
            },
        )
        .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn report_button_banks(
    writer: &mut impl Write,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let [normal, alternate] = crate::device_worker::observe_button_banks(query_device)?;
    let count = normal.len();
    let differing = normal
        .iter()
        .zip(&alternate)
        .filter(|(a, b)| a != b)
        .count();
    let print = (|| {
        writeln!(
            writer,
            "Button bank observations · slot 1 · firmware 2.1.0.0 · mode 0/0 · sideplate 4"
        )?;
        writeln!(
            writer,
            "{count} rows per bank · {differing} different assignments"
        )?;
        for (normal, alternate) in normal.iter().zip(&alternate) {
            writeln!(
                writer,
                "Selector {} · Normal function {}, size {}, data {:?} · Hypershift function {}, size {}, data {:?}",
                normal.selector,
                normal.function_id,
                normal.data_size,
                normal.data,
                alternate.function_id,
                alternate.data_size,
                alternate.data,
            )?;
        }
        write_profile_button(writer, &normal, &alternate)?;
        write_stored_wheel_assignments(writer, &normal, &alternate)
    })();
    print.map_err(|error| error.to_string())
}

fn write_profile_button(
    writer: &mut impl Write,
    normal: &[ButtonBankRow],
    alternate: &[ButtonBankRow],
) -> io::Result<()> {
    let Some([base, second]) = ButtonBankRow::profile_button_pair(normal, alternate) else {
        return Ok(());
    };
    let action = |row: &ButtonBankRow| {
        row.stored_profile_switch()
            .map_or_else(|| "Unmapped".to_owned(), |action| action.to_string())
    };
    writeln!(
        writer,
        "Profile switch (ID {}) · Normal {} · Hypershift {}",
        base.selector,
        action(base),
        action(second),
    )
}

fn write_stored_wheel_assignments(
    writer: &mut impl Write,
    normal: &[ButtonBankRow],
    alternate: &[ButtonBankRow],
) -> io::Result<()> {
    let rows = normal
        .iter()
        .zip(alternate)
        .filter_map(|(normal, alternate)| {
            let label = normal.wheel_input_label()?;
            Some((label, normal, alternate))
        });
    let mut rows = rows.peekable();
    if rows.peek().is_some() {
        writeln!(writer, "Stored wheel assignments")?;
    }
    let assignment = |row: &ButtonBankRow| {
        row.stored_scroll()
            .map_or_else(|| "Unmapped".to_owned(), |scroll| scroll.to_string())
    };
    for (label, normal, alternate) in rows {
        writeln!(
            writer,
            "{label} (ID {}) · Normal {} · Hypershift {}",
            normal.selector,
            assignment(normal),
            assignment(alternate),
        )?;
    }
    Ok(())
}

fn report_lighting(
    writer: &mut impl Write,
    product_id: u16,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let samples = crate::device_worker::observe_lighting(product_id, query_device)?.samples;
    let context = if product_id == VIPER_MINI_PRODUCT_ID {
        "firmware 1.3 · mode 0/0"
    } else {
        "firmware 2.1 · mode 0/0"
    };
    let print = (|| {
        writeln!(writer, "Stored lighting brightness · slot 1 · {context}")?;
        if samples.is_empty() {
            writeln!(writer, "No lighting regions returned.")?;
        }
        for sample in samples {
            let region = sample.region;
            writeln!(
                writer,
                "{} (region {}): {}%, raw {}; descriptor update={}, type={}, X={}, Y={}",
                region.label().unwrap_or("Unknown region"),
                region.id,
                brightness_percent(sample.raw),
                sample.raw,
                region.update_rate,
                region.data_type,
                region.array_x,
                region.array_y
            )?;
        }
        Ok::<(), io::Error>(())
    })();
    print.map_err(|error| error.to_string())
}

fn report_brightness_selectors(
    writer: &mut impl Write,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let samples =
        razinux_platform::naga_slot_one::observe("Brightness selector", query_device, |device| {
            let firmware = Response::ExtendedFirmware {
                major: 2,
                minor: 1,
                internal: 0,
                reserved: 0,
            };
            if device(Query::ExtendedFirmwareVersion {})? != firmware {
                return Err("Brightness selector reads require measured firmware 2.1.0.0".into());
            }
            let samples =
                razinux_protocol::naga_pro::lighting::read_brightness_selectors(&mut *device)
                    .map_err(|error| error.to_string())?;
            if device(Query::ExtendedFirmwareVersion {})? != firmware {
                return Err(
                    "Firmware observation changed during brightness selector readback".into(),
                );
            }
            Ok(samples)
        })?;
    let print = (|| {
        writeln!(
            writer,
            "Lighting brightness · live selector and slot 1 · firmware 2.1.0.0"
        )?;
        if samples.is_empty() {
            writeln!(writer, "No lighting regions returned.")?;
        }
        for sample in samples {
            writeln!(
                writer,
                "{} (region {}): live {}%, raw {}; slot 1 {}%, raw {}",
                sample.region.label().unwrap_or("Unknown region"),
                sample.region.id,
                brightness_percent(sample.live),
                sample.live,
                brightness_percent(sample.slot_one),
                sample.slot_one,
            )?;
        }
        Ok::<(), io::Error>(())
    })();
    print.map_err(|error| error.to_string())
}

fn report_host_lighting(
    writer: &mut impl Write,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let raw = razinux_platform::naga_slot_one::observe("Host lighting", query_device, |device| {
        let firmware = Response::ExtendedFirmware {
            major: 2,
            minor: 1,
            internal: 0,
            reserved: 0,
        };
        if device(Query::ExtendedFirmwareVersion {})? != firmware {
            return Err("Host lighting reads require measured firmware 2.1.0.0".into());
        }
        let Response::ForceChromaControl { raw } = device(Query::ForceChromaControl {})? else {
            return Err("Unexpected host lighting response".into());
        };
        if device(Query::ForceChromaControl {})? != (Response::ForceChromaControl { raw }) {
            return Err("Host lighting override changed during observation".into());
        }
        if device(Query::ExtendedFirmwareVersion {})? != firmware {
            return Err("Firmware observation changed during host lighting readback".into());
        }
        Ok(raw)
    })?;
    write_status_response(writer, &Response::ForceChromaControl { raw })
        .map_err(|error| error.to_string())
}

fn report_effects(
    writer: &mut impl Write,
    product_id: u16,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let observation = crate::device_worker::observe_effects(product_id, query_device)?;
    let print = (|| {
        writeln!(writer, "Effect query responses with onboard slot 1 active:")?;
        for sample in observation.samples {
            let region = sample.region.id;
            write_effect_list(writer, region, &sample.available_ids)?;
            write_effect_report(
                writer,
                region,
                effects::ProfileSelector::Zero,
                &sample.selector_zero,
            )?;
            write_effect_report(
                writer,
                region,
                effects::ProfileSelector::One,
                &sample.selector_one,
            )?;
        }
        Ok::<(), io::Error>(())
    })();
    print.map_err(|error| error.to_string())
}

fn write_effect_list(
    writer: &mut impl Write,
    region: std::num::NonZeroU8,
    ids: &[u8],
) -> io::Result<()> {
    writeln!(writer, "Region {region} available effect IDs: {ids:?}")
}

fn write_effect_report(
    writer: &mut impl Write,
    region: std::num::NonZeroU8,
    profile: effects::ProfileSelector,
    report: &effects::EffectReport,
) -> io::Result<()> {
    writeln!(
        writer,
        "Region {region}, requested selector {}, returned profile {}, effect {}, flags {}, rate {}, colour count {}, trailing bytes {:?}",
        profile.byte(),
        report.returned_profile,
        report.effect_id,
        report.flags,
        report.rate,
        report.colour_count,
        report.trailing_bytes,
    )
}

/// Keep device locks common to CLI diagnostics and all private session sockets.
pub(crate) fn device_lock_directory() -> PathBuf {
    razinux_platform::session_lock::device_runtime_directory()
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

fn report_firmware(
    writer: &mut impl Write,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let extended = crate::device_worker::observe_extended_firmware(query_device)?;
    write_status_response(writer, &extended).map_err(|error| error.to_string())
}

fn report_receiver_firmware(
    writer: &mut impl Write,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let version = observe_receiver_firmware(query_device)?;
    write_status_response(writer, &Response::ReceiverExtendedFirmware { version })
        .map_err(|error| error.to_string())
}

pub(crate) fn observe_receiver_firmware(
    mut query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<[u8; 4], String> {
    let idle = Response::ReceiverLink { raw: 0 };
    if query_device(Query::ReceiverLink {})? != idle {
        return Err("The receiver firmware diagnostic requires an inactive mouse link".into());
    }
    let basic = query_device(Query::ReceiverFirmwareVersion {})?;
    let extended = query_device(Query::ReceiverExtendedFirmwareVersion {})?;
    let Response::ReceiverExtendedFirmware { version } = extended else {
        return Err("Unexpected extended receiver firmware reply".into());
    };
    if query_device(Query::ReceiverLink {})? != idle {
        return Err("The receiver link changed during the firmware read".into());
    }
    if basic
        != (Response::ReceiverFirmware {
            version: [version[0], version[1]],
        })
    {
        return Err("The two receiver firmware versions disagree".into());
    }
    Ok(version)
}

fn report_onboard(
    writer: &mut impl Write,
    product_id: u16,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let observation = crate::device_worker::observe_onboard(product_id, query_device)?;
    for value in [
        Response::ActiveProfile {
            profile_id: observation.active_id,
        },
        Response::ProfileCount {
            count: observation.count,
        },
        Response::ProfileList {
            value: observation.profiles,
        },
    ] {
        write_status_response(writer, &value)
            .map_err(|error| format!("Cannot print onboard profile observation: {error}"))?;
    }
    if let Some(maximum) = observation.capacity {
        write_status_response(writer, &Response::ProfileCapacity { maximum })
    } else {
        writeln!(writer, "Maximum onboard profiles: unavailable")
    }
    .map_err(|error| format!("Cannot print onboard profile capacity: {error}"))?;
    Ok(())
}

fn report_viper_mini(
    writer: &mut impl Write,
    query: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let reading = crate::device_worker::observe_viper_mini(query)?;
    let [major, minor] = reading.firmware;
    let [mode, parameter] = reading.mode;
    for value in [
        Response::Firmware { major, minor },
        Response::DeviceMode { mode, parameter },
    ] {
        write_status_response(writer, &value).map_err(|error| error.to_string())?;
    }
    if let Some(rate) = reading.device_polling_rate {
        write_status_response(writer, &Response::Polling { rate })
            .map_err(|error| error.to_string())?;
    }
    write_status_response(writer, &Response::NormalStages { bank: reading.bank })
        .map_err(|error| error.to_string())
}

fn report_battery(
    writer: &mut impl Write,
    product_id: u16,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let battery = crate::device_worker::observe_battery(product_id, query_device)?;
    let level = Response::BatteryLevel {
        raw: battery.level_raw,
    };
    let charging = Response::ChargingStatus {
        raw: battery.charging_raw,
    };
    for value in [level, charging] {
        write_status_response(writer, &value)
            .map_err(|error| format!("Cannot print battery observation: {error}"))?;
    }
    Ok(())
}

fn report_power(
    writer: &mut impl Write,
    product_id: u16,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let power = crate::device_worker::observe_power(product_id, query_device)?;
    let timeout = Response::IdleSleepTimeout {
        seconds: power.idle_timeout_seconds,
    };
    let threshold = Response::CriticalBatteryThreshold {
        raw: power.critical_threshold_raw,
    };
    for value in [timeout, threshold] {
        write_status_response(writer, &value)
            .map_err(|error| format!("Cannot print power settings observations: {error}"))?;
    }
    Ok(())
}

fn report_sensor(
    writer: &mut impl Write,
    product_id: u16,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let observation = crate::device_worker::observe_sensor(product_id, query_device)?;
    for response in [
        Response::ProximitySensorList {
            reported_total: 1,
            sensor_id: observation.sensor_id,
        },
        Response::ProximitySensorState {
            raw: observation.state_raw,
        },
        Response::ProximitySensorConfiguration {
            parameters: observation.parameters,
        },
    ] {
        write_status_response(writer, &response)
            .map_err(|error| format!("Cannot print sensor observations: {error}"))?;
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
        Response::ExtendedFirmware {
            major,
            minor,
            internal,
            reserved,
        } => writeln!(
            writer,
            "Extended firmware response: {major}.{minor}.{internal}.{reserved}"
        ),
        Response::ReceiverFirmware {
            version: [major, minor],
        } => writeln!(writer, "Dongle firmware response: {major}.{minor}"),
        Response::ReceiverExtendedFirmware {
            version: [major, minor, internal, reserved],
        } => writeln!(
            writer,
            "Dongle firmware response: {major}.{minor}.{internal}.{reserved}"
        ),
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
        Response::ProfileCapacity { maximum } => {
            writeln!(writer, "Maximum onboard profiles: {maximum}")
        }
        Response::BatteryLevel { raw } => {
            writeln!(
                writer,
                "Battery level: {}% (raw {raw})",
                battery_percent(*raw)
            )
        }
        Response::ChargingStatus { raw: 0 } => {
            writeln!(writer, "Charging status: Not charging (raw 0)")
        }
        Response::ChargingStatus { raw: 1 } => {
            writeln!(writer, "Charging status: Charging (raw 1)")
        }
        Response::ChargingStatus { raw } => writeln!(writer, "Charging status: raw {raw}"),
        Response::ReceiverLink { raw } => {
            let state = match raw {
                0 => "inactive",
                1 => "active",
                _ => "unknown",
            };
            writeln!(writer, "Receiver link: {state} (raw {raw})")
        }
        Response::IdleSleepTimeout { seconds } => {
            writeln!(writer, "On-battery idle timeout: {seconds} s")
        }
        Response::CriticalBatteryThreshold { raw } => {
            writeln!(
                writer,
                "Critical battery threshold: {}% (raw {raw})",
                battery_percent(*raw)
            )
        }
        Response::ProximitySensorList {
            reported_total,
            sensor_id,
        } => {
            writeln!(
                writer,
                "Proximity sensor list: reported total {reported_total}, ID {sensor_id}"
            )
        }
        Response::ProximitySensorState { raw } => {
            writeln!(writer, "Proximity sensor state (raw): {raw}")
        }
        Response::ProximitySensorConfiguration { parameters } => {
            writeln!(
                writer,
                "Proximity sensor configuration (raw): {parameters:02x?}"
            )
        }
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
        Response::ForceChromaControl { raw } => match raw {
            0 => writeln!(writer, "Host lighting override · Off"),
            1 => writeln!(writer, "Host lighting override · On"),
            raw => writeln!(writer, "Host lighting override · Unrecognised value {raw}"),
        },
        Response::LightingRegions { regions } => writeln!(writer, "Lighting regions: {regions:?}"),
        Response::LightingEffectList { region, ids } => write_effect_list(writer, *region, ids),
        Response::LightingEffect {
            region,
            requested_profile,
            report,
        } => write_effect_report(writer, *region, *requested_profile, report),
        Response::LiveBrightness { region, raw } => writeln!(
            writer,
            "Live brightness, region {region}: {}%, raw {raw}",
            brightness_percent(*raw)
        ),
        Response::SlotOneBrightness { region, raw } => writeln!(
            writer,
            "Brightness slot 1, region {region}: {}%, raw {raw}",
            brightness_percent(*raw)
        ),
        Response::SlotOneButtonAssignment {
            requested_layer,
            report,
            ..
        } => writeln!(
            writer,
            "Requested {requested_layer:?} ({}), reported mode {}, function {}, size {}, raw data {:?}",
            requested_layer.selector(),
            report.reported_mode,
            report.function_id,
            report.data_size,
            report.data
        ),
        Response::SlotOneButtonBankPage { layer, page, rows } => {
            writeln!(writer, "{layer:?} button bank page {page:?}: {rows:?}")
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn labels_the_profile_button_action_for_each_bank() {
        use razinux_protocol::naga_pro::ButtonBankRow;

        let captured = ButtonBankRow {
            selector: 14,
            function_id: 7,
            data_size: 1,
            data: [4, 0, 0, 0, 0],
        };
        let changed = ButtonBankRow {
            data_size: 2,
            data: [3, 2, 0, 0, 0],
            ..captured.clone()
        };
        let unsupported = ButtonBankRow {
            data: [4, 0, 1, 0, 0],
            ..captured.clone()
        };
        let mut output = Vec::new();
        super::write_profile_button(&mut output, std::slice::from_ref(&captured), &[changed])
            .unwrap();
        super::write_profile_button(&mut output, &[unsupported], &[captured]).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            concat!(
                "Profile switch (ID 14) · Normal Cycle profiles forwards · Hypershift Stored profile ID 2\n",
                "Profile switch (ID 14) · Normal Unmapped · Hypershift Cycle profiles forwards\n",
            )
        );
    }

    #[test]
    fn labels_stored_wheel_inputs_separately_from_their_outputs() {
        use razinux_protocol::naga_pro::ButtonBankRow;

        let rows = [
            ButtonBankRow {
                selector: 52,
                function_id: 14,
                data_size: 3,
                data: [9, 0, 20, 0, 0],
            },
            ButtonBankRow {
                selector: 53,
                function_id: 14,
                data_size: 3,
                data: [10, 0, 20, 0, 0],
            },
            ButtonBankRow {
                selector: 9,
                function_id: 1,
                data_size: 1,
                data: [9, 0, 0, 0, 0],
            },
            ButtonBankRow {
                selector: 10,
                function_id: 1,
                data_size: 1,
                data: [10, 0, 0, 0, 0],
            },
            ButtonBankRow {
                selector: 1,
                function_id: 1,
                data_size: 1,
                data: [1, 0, 0, 0, 0],
            },
        ];
        let mut alternate = rows.clone();
        alternate[0].data = [10, 1, 44, 0, 0];
        alternate[1].data = [10, 0, 0, 0, 0];
        alternate[2].data[4] = 1;
        alternate[3].data_size = 6;
        let mut output = Vec::new();
        super::write_stored_wheel_assignments(&mut output, &rows, &alternate).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            concat!(
                "Stored wheel assignments\n",
                "Wheel tilt left (ID 52) · Normal Scroll up (20 ms repeat) · Hypershift Scroll down (300 ms repeat)\n",
                "Wheel tilt right (ID 53) · Normal Scroll down (20 ms repeat) · Hypershift Unmapped\n",
                "Wheel scroll up (ID 9) · Normal Scroll up · Hypershift Unmapped\n",
                "Wheel scroll down (ID 10) · Normal Scroll down · Hypershift Unmapped\n",
            )
        );
    }

    use super::*;
    use razinux_core::inventory::{HidEndpoint, HidTransport};

    #[test]
    fn receiver_firmware_requires_the_same_inactive_link_and_matching_versions() {
        let idle = (Query::ReceiverLink {}, Response::ReceiverLink { raw: 0 });
        let active = (Query::ReceiverLink {}, Response::ReceiverLink { raw: 1 });
        let version = (
            Query::ReceiverFirmwareVersion {},
            Response::ReceiverFirmware { version: [2, 1] },
        );
        let extended = (
            Query::ReceiverExtendedFirmwareVersion {},
            Response::ReceiverExtendedFirmware {
                version: [2, 1, 0, 0],
            },
        );
        let run = |fixture: &[(Query, Response)]| {
            let mut steps = fixture.iter();
            let mut output = Vec::new();
            let result = report_receiver_firmware(&mut output, |query| {
                let (expected, answer) = steps.next().unwrap();
                assert_eq!(*expected, query);
                Ok(answer.clone())
            });
            assert!(steps.next().is_none());
            (result, output)
        };
        let (result, output) = run(&[
            idle.clone(),
            version.clone(),
            extended.clone(),
            idle.clone(),
        ]);
        result.unwrap();
        assert_eq!(output, b"Dongle firmware response: 2.1.0.0\n");
        let wrong_version = (
            Query::ReceiverFirmwareVersion {},
            Response::ReceiverFirmware { version: [2, 3] },
        );
        for fixture in [
            vec![active.clone()],
            vec![idle.clone(), version, extended.clone(), active],
            vec![idle.clone(), wrong_version, extended, idle],
        ] {
            let (result, output) = run(&fixture);
            assert!(result.is_err());
            assert!(output.is_empty());
        }
    }

    #[test]
    fn extended_firmware_is_printed_only_after_stable_version_and_mode_reads() {
        let firmware = Response::Firmware { major: 2, minor: 1 };
        let mode = Response::DeviceMode {
            mode: 0,
            parameter: 0,
        };
        let baseline = [
            (Query::FirmwareVersion {}, firmware.clone()),
            (Query::DeviceMode {}, mode.clone()),
            (
                Query::ExtendedFirmwareVersion {},
                Response::ExtendedFirmware {
                    major: 2,
                    minor: 1,
                    internal: 0,
                    reserved: 0,
                },
            ),
            (Query::FirmwareVersion {}, firmware),
            (Query::DeviceMode {}, mode),
        ];
        let mut output = Vec::new();
        let mut run = |readouts: [(Query, Response); 5]| {
            output.clear();
            let mut replies = readouts.into_iter();
            let result = report_firmware(&mut output, |query| {
                let (expected, reply) = replies.next().unwrap();
                assert_eq!(query, expected);
                Ok(reply)
            });
            assert!(replies.next().is_none());
            (result, output.clone())
        };
        let (result, report) = run(baseline.clone());
        result.unwrap();
        assert_eq!(report, b"Extended firmware response: 2.1.0.0\n");

        let mut replaced = baseline.clone();
        replaced[3].1 = Response::Firmware { major: 2, minor: 3 };
        let (result, report) = run(replaced);
        assert!(result.is_err());
        assert!(report.is_empty());

        let mut changed_mode = baseline;
        changed_mode[4].1 = Response::DeviceMode {
            mode: 1,
            parameter: 0,
        };
        let (result, report) = run(changed_mode);
        assert!(result.is_err());
        assert!(report.is_empty());
    }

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
    fn onboard_readout_requires_the_original_context_before_displaying_capacity() {
        use razinux_protocol::naga_pro::ProfileListObservation;
        let firmware = Response::Firmware { major: 2, minor: 1 };
        let mode = Response::DeviceMode {
            mode: 0,
            parameter: 0,
        };
        let active = Response::ActiveProfile { profile_id: 1 };
        let readouts = [
            (Query::FirmwareVersion {}, firmware),
            (Query::DeviceMode {}, mode.clone()),
            (Query::ActiveProfile {}, active.clone()),
            (Query::ProfileCount {}, Response::ProfileCount { count: 1 }),
            (
                Query::ProfileList {},
                Response::ProfileList {
                    value: ProfileListObservation {
                        reported_total: 5,
                        returned: vec![1],
                    },
                },
            ),
            (
                Query::ProfileCapacity {},
                Response::ProfileCapacity { maximum: 5 },
            ),
            (Query::ActiveProfile {}, active),
            (Query::DeviceMode {}, mode),
        ];
        let mut output = Vec::new();
        let mut fixture = readouts.clone().into_iter();
        report_onboard(&mut output, WIRED_PRODUCT_ID, |query| {
            let (expected, answer) = fixture.next().unwrap();
            assert_eq!(query, expected);
            Ok(answer)
        })
        .unwrap();
        assert!(fixture.next().is_none());
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("Maximum onboard profiles: 5"));
        assert!(text.contains("Profile-count response: 1"));
        assert!(text.contains("reported total 5, IDs [1] (incomplete)"));

        for at in [0, 1, 2, 6, 7] {
            let mut output = Vec::new();
            let mut fixture = readouts[..=at].iter().enumerate();
            assert!(
                report_onboard(&mut output, WIRED_PRODUCT_ID, |query| {
                    let (index, (expected, answer)) = fixture.next().unwrap();
                    assert_eq!(query, *expected);
                    Ok(if index == at {
                        Response::ActiveProfile { profile_id: 2 }
                    } else {
                        answer.clone()
                    })
                })
                .is_err()
            );
            assert!(fixture.next().is_none());
            assert!(output.is_empty());
        }
    }
    #[test]
    fn battery_readout_discards_samples_if_the_final_mode_changes() {
        let mode = Response::DeviceMode {
            mode: 0,
            parameter: 0,
        };
        let replies = [
            (
                Query::FirmwareVersion {},
                Response::Firmware { major: 2, minor: 1 },
            ),
            (Query::DeviceMode {}, mode.clone()),
            (
                Query::ChargingStatus {},
                Response::ChargingStatus { raw: 1 },
            ),
            (Query::BatteryLevel {}, Response::BatteryLevel { raw: 255 }),
            (Query::DeviceMode {}, mode),
        ];
        let mut output = Vec::new();
        let mut responses = replies.into_iter();
        report_battery(&mut output, WIRED_PRODUCT_ID, |query| {
            let (expected, answer) = responses.next().unwrap();
            assert_eq!(query, expected);
            Ok(answer)
        })
        .unwrap();
        assert!(responses.next().is_none());
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "Battery level: 100% (raw 255)\nCharging status: Charging (raw 1)\n",
        );

        let mut output = Vec::new();
        let mut responses = [
            Response::Firmware { major: 2, minor: 1 },
            Response::DeviceMode {
                mode: 0,
                parameter: 0,
            },
            Response::ChargingStatus { raw: 1 },
            Response::BatteryLevel { raw: 255 },
            Response::DeviceMode {
                mode: 3,
                parameter: 0,
            },
        ]
        .into_iter();
        let error = report_battery(&mut output, WIRED_PRODUCT_ID, |_| {
            Ok(responses.next().unwrap())
        })
        .unwrap_err();
        assert_eq!(error, "Device mode changed during the battery readout");
        assert!(responses.next().is_none());
        assert!(output.is_empty());
    }

    #[derive(serde::Deserialize)]
    struct CapturedExchange {
        request: String,
        reply: String,
    }

    fn assert_captured_reply(
        query: Query,
        encoder: &mut razinux_protocol::frame25::Protocol25Encoder,
        sample: &CapturedExchange,
    ) -> Response {
        use razinux_protocol::{frame25::decode_reply, naga_pro::Command};

        fn frame(hex: &str) -> [u8; 90] {
            assert_eq!(hex.len(), 180);
            std::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
        }
        let command = Command::from(query);
        let request = command.encode(encoder).unwrap();
        assert_eq!(request, frame(&sample.request), "{query:?}");
        let reply = frame(&sample.reply);
        command
            .decode(decode_reply(&reply, &request).unwrap())
            .unwrap()
    }

    fn captured_encoder() -> razinux_protocol::frame25::Protocol25Encoder {
        use razinux_protocol::naga_pro::Command;
        let mut encoder = razinux_protocol::frame25::Protocol25Encoder::default();
        for _ in 0..3 {
            Command::FirmwareVersion.encode(&mut encoder).unwrap();
        }
        encoder
    }

    #[test]
    fn receiver_reads_the_top_and_twelve_side_buttons_on_the_measured_plate() {
        let captured: Vec<CapturedExchange> = serde_json::from_str(include_str!(
            "fixtures/naga-receiver-twelve-plate-assignment.json"
        ))
        .unwrap();
        let mut replies = captured.iter();
        let mut encoder = captured_encoder();
        let mut output = Vec::new();
        report_assignments(&mut output, RECEIVER_PRODUCT_ID, None, |query| {
            assert!(query.supports_usb_product(RECEIVER_PRODUCT_ID));
            Ok(assert_captured_reply(
                query,
                &mut encoder,
                replies.next().unwrap(),
            ))
        })
        .unwrap();
        assert!(replies.next().is_none());
        let output = String::from_utf8(output).unwrap();
        assert_eq!(output.matches("Side button 12").count(), 3);
        assert!(output.contains("Primary click"));
        assert!(output.contains("sideplate 3"));
    }

    #[test]
    fn receiver_lighting_reads_observed_zones_and_discards_results_after_link_loss() {
        let captured: Vec<CapturedExchange> = serde_json::from_str(include_str!(
            "fixtures/naga-receiver-twelve-plate-lighting.json"
        ))
        .unwrap();
        for lose_link in [false, true] {
            let mut replies = captured.iter();
            let mut encoder = captured_encoder();
            let mut output = Vec::new();
            let mut link_checks = 0;
            let result = report_lighting(&mut output, RECEIVER_PRODUCT_ID, |query| {
                assert!(query.supports_usb_product(RECEIVER_PRODUCT_ID));
                let observed = assert_captured_reply(query, &mut encoder, replies.next().unwrap());
                if query == (Query::ReceiverLink {}) {
                    link_checks += 1;
                    if lose_link && link_checks == 2 {
                        return Ok(Response::ReceiverLink { raw: 0 });
                    }
                }
                Ok(observed)
            });
            assert_eq!(link_checks, 2);
            if lose_link {
                assert!(result.unwrap_err().contains("Receiver link changed"));
                assert!(output.is_empty());
            } else {
                result.unwrap();
                assert!(replies.next().is_none());
                let output = String::from_utf8(output).unwrap();
                assert!(output.contains("Scroll wheel (region 1): 75%, raw 191"));
                assert!(output.contains("Logo (region 4): 75%, raw 191"));
                assert!(output.contains("Backlight (region 5): 0%, raw 0"));
            }
        }
    }

    #[test]
    fn receiver_lighting_stops_before_querying_an_inactive_mouse() {
        let mut output = Vec::new();
        let mut calls = Vec::new();
        let error = report_lighting(&mut output, RECEIVER_PRODUCT_ID, |query| {
            calls.push(query);
            Ok(Response::ReceiverLink { raw: 0 })
        })
        .unwrap_err();
        assert_eq!(calls, [Query::ReceiverLink {}]);
        assert!(error.contains("active mouse link"));
        assert!(output.is_empty());
    }

    #[test]
    fn wired_twelve_plate_lighting_read_requires_a_stable_sideplate() {
        let capture: Vec<CapturedExchange> = serde_json::from_str(include_str!(
            "fixtures/naga-wired-twelve-plate-lighting.json"
        ))
        .unwrap();
        for change_plate in [false, true] {
            let mut replies = capture.iter().enumerate();
            let mut encoder = captured_encoder();
            let mut output = Vec::new();
            let result = report_lighting(&mut output, WIRED_PRODUCT_ID, |query| {
                let (index, sample) = replies.next().expect("query in the physical capture");
                let decoded = assert_captured_reply(query, &mut encoder, sample);
                if change_plate && index == capture.len() - 1 {
                    assert_eq!(query, Query::Sideplate {});
                    assert_eq!(decoded, Response::Sideplate { status: 3 });
                    return Ok(Response::Sideplate { status: 4 });
                }
                Ok(decoded)
            });
            assert!(replies.next().is_none(), "{result:?}");
            if change_plate {
                assert!(result.unwrap_err().contains("scope changed"));
                assert!(output.is_empty());
            } else {
                result.unwrap();
                let text = String::from_utf8(output).unwrap();
                assert!(text.contains("slot 1 · firmware 2.1 · mode 0/0"));
                assert!(text.contains("Scroll wheel (region 1): 75%, raw 191"));
                assert!(text.contains("Logo (region 4): 75%, raw 191"));
                assert!(text.contains("Backlight (region 5): 0%, raw 0"));
                assert!(!text.contains("sideplate 4"));
            }
        }
    }

    #[test]
    fn viper_lighting_reports_its_measured_context_and_brightness() {
        use razinux_protocol::naga_pro::lighting::Region;
        let region = Region {
            id: std::num::NonZeroU8::new(4).unwrap(),
            update_rate: 25,
            data_type: 3,
            array_x: 1,
            array_y: 1,
        };
        let mode = Response::DeviceMode {
            mode: 0,
            parameter: 0,
        };
        let regions = Response::LightingRegions {
            regions: vec![region],
        };
        let mut replies = [
            (
                Query::FirmwareVersion {},
                Response::Firmware { major: 1, minor: 3 },
            ),
            (Query::DeviceMode {}, mode.clone()),
            (Query::LightingRegions {}, regions.clone()),
            (
                Query::SlotOneBrightness { region: region.id },
                Response::SlotOneBrightness {
                    region: region.id,
                    raw: 191,
                },
            ),
            (Query::LightingRegions {}, regions),
            (Query::DeviceMode {}, mode),
        ]
        .into_iter();
        let mut output = Vec::new();
        report_lighting(&mut output, VIPER_MINI_PRODUCT_ID, |query| {
            let (expected, answer) = replies.next().unwrap();
            assert_eq!(query, expected);
            Ok(answer)
        })
        .unwrap();
        assert!(replies.next().is_none());
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("slot 1 · firmware 1.3 · mode 0/0"));
        assert!(text.contains("Logo (region 4): 75%, raw 191"));
        assert!(!text.contains("sideplate"));
    }

    #[test]
    fn wired_brightness_selectors_report_separate_values_only_after_context_checks() {
        use razinux_protocol::naga_pro::lighting::{Region, WIRED_SLOT_ONE_CONTEXT};
        let wheel = Region {
            id: std::num::NonZeroU8::MIN,
            update_rate: 25,
            data_type: 3,
            array_x: 2,
            array_y: 2,
        };
        let firmware = Response::ExtendedFirmware {
            major: 2,
            minor: 1,
            internal: 0,
            reserved: 0,
        };
        let regions = Response::LightingRegions {
            regions: vec![wheel],
        };
        for last_sideplate in [4, 3] {
            // Live-only 63 and slot 1 byte 191 come from the newer firmware
            // replay. The physical wheel descriptor and scope are unchanged.
            let mut replies = vec![(
                Query::FirmwareVersion {},
                Response::Firmware { major: 2, minor: 1 },
            )];
            replies.extend(WIRED_SLOT_ONE_CONTEXT);
            replies.extend([
                (Query::ExtendedFirmwareVersion {}, firmware.clone()),
                (Query::LightingRegions {}, regions.clone()),
                (
                    Query::LiveBrightness { region: wheel.id },
                    Response::LiveBrightness {
                        region: wheel.id,
                        raw: 63,
                    },
                ),
                (
                    Query::SlotOneBrightness { region: wheel.id },
                    Response::SlotOneBrightness {
                        region: wheel.id,
                        raw: 191,
                    },
                ),
                (Query::LightingRegions {}, regions.clone()),
                (Query::ExtendedFirmwareVersion {}, firmware.clone()),
            ]);
            let [mode, profile, (sideplate, _)] = WIRED_SLOT_ONE_CONTEXT;
            replies.extend([
                mode,
                profile,
                (
                    sideplate,
                    Response::Sideplate {
                        status: last_sideplate,
                    },
                ),
            ]);
            let mut replies = replies.into_iter();
            let mut output = Vec::new();
            let result = super::report_brightness_selectors(&mut output, |query| {
                let (expected, answer) = replies.next().unwrap();
                assert_eq!(query, expected);
                Ok(answer)
            });
            assert!(replies.next().is_none());
            if last_sideplate == 4 {
                result.unwrap();
                assert!(
                    String::from_utf8(output)
                        .unwrap()
                        .contains("Scroll wheel (region 1): live 25%, raw 63; slot 1 75%, raw 191")
                );
            } else {
                assert!(result.unwrap_err().contains("scope changed"));
                assert!(output.is_empty());
            }
        }
    }

    #[test]
    fn wired_host_lighting_reports_only_a_stable_context_and_flag() {
        use razinux_protocol::naga_pro::lighting::WIRED_SLOT_ONE_CONTEXT;
        let firmware = Response::ExtendedFirmware {
            major: 2,
            minor: 1,
            internal: 0,
            reserved: 0,
        };
        for (first, last, expected) in [
            (1, 1, Some("On")),
            (0, 0, Some("Off")),
            (7, 7, Some("Unrecognised value 7")),
            (1, 0, None),
        ] {
            let mut replies = vec![(
                Query::FirmwareVersion {},
                Response::Firmware { major: 2, minor: 1 },
            )];
            replies.extend(WIRED_SLOT_ONE_CONTEXT);
            replies.extend([
                (Query::ExtendedFirmwareVersion {}, firmware.clone()),
                (
                    Query::ForceChromaControl {},
                    Response::ForceChromaControl { raw: first },
                ),
                (
                    Query::ForceChromaControl {},
                    Response::ForceChromaControl { raw: last },
                ),
            ]);
            if expected.is_some() {
                replies.push((Query::ExtendedFirmwareVersion {}, firmware.clone()));
                replies.extend(WIRED_SLOT_ONE_CONTEXT);
            }
            let mut replies = replies.into_iter();
            let mut output = Vec::new();
            let result = super::report_host_lighting(&mut output, |query| {
                let (expected, answer) = replies.next().unwrap();
                assert_eq!(query, expected);
                Ok(answer)
            });
            assert!(replies.next().is_none());
            if let Some(expected) = expected {
                result.unwrap();
                assert_eq!(
                    String::from_utf8(output).unwrap(),
                    format!("Host lighting override · {expected}\n")
                );
            } else {
                assert!(result.unwrap_err().contains("changed during observation"));
                assert!(output.is_empty());
            }
        }
    }

    #[test]
    fn receiver_battery_requires_an_active_link_before_and_after_the_sample() {
        let mode = Response::DeviceMode {
            mode: 0,
            parameter: 0,
        };
        let firmware = Response::Firmware { major: 2, minor: 1 };
        for (first, last, error) in [
            (1, 1, None),
            (0, 0, Some("The receiver has no active mouse link")),
            (2, 0, Some("Unrecognised receiver link status (raw 2)")),
            (
                1,
                0,
                Some("Receiver link changed during the battery readout"),
            ),
        ] {
            let mut replies = vec![(
                Query::ReceiverLink {},
                Response::ReceiverLink { raw: first },
            )];
            if first == 1 {
                replies.extend([
                    (Query::FirmwareVersion {}, firmware.clone()),
                    (Query::DeviceMode {}, mode.clone()),
                    (
                        Query::ChargingStatus {},
                        Response::ChargingStatus { raw: 0 },
                    ),
                    (Query::BatteryLevel {}, Response::BatteryLevel { raw: 255 }),
                    (Query::ReceiverLink {}, Response::ReceiverLink { raw: last }),
                ]);
                if last == 1 {
                    replies.push((Query::DeviceMode {}, mode.clone()));
                }
            }
            let mut replies = replies.into_iter();
            let mut output = Vec::new();
            let result = report_battery(&mut output, RECEIVER_PRODUCT_ID, |query| {
                let (expected, answer) = replies.next().unwrap();
                assert_eq!(query, expected);
                Ok(answer)
            });
            assert!(replies.next().is_none());
            if let Some(error) = error {
                assert_eq!(result.unwrap_err(), error);
                assert!(output.is_empty());
            } else {
                result.unwrap();
                assert_eq!(
                    String::from_utf8(output).unwrap(),
                    "Battery level: 100% (raw 255)\nCharging status: Not charging (raw 0)\n",
                );
            }
        }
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

    #[test]
    fn receiver_button_readout_stops_when_the_link_is_initially_inactive() {
        let mut output = Vec::new();
        let mut calls = Vec::new();
        let error = report_assignments(&mut output, RECEIVER_PRODUCT_ID, None, |actual| {
            calls.push(actual);
            Ok(Response::ReceiverLink { raw: 0 })
        })
        .unwrap_err();
        assert_eq!(calls, [Query::ReceiverLink {}]);
        assert!(error.contains("active mouse link"));
        assert!(output.is_empty());
    }

    #[test]
    fn wheel_readout_keeps_requested_and_reported_layers_separate_and_checks_the_final_scope() {
        use razinux_protocol::naga_pro::{AssignmentLayer, ButtonAssignmentReport};

        let scope = [
            (
                Query::DeviceMode {},
                Response::DeviceMode {
                    mode: 0,
                    parameter: 0,
                },
            ),
            (
                Query::ActiveProfile {},
                Response::ActiveProfile { profile_id: 1 },
            ),
            (Query::Sideplate {}, Response::Sideplate { status: 4 }),
        ];
        let report = ButtonAssignmentReport {
            reported_mode: 1,
            function_id: 1,
            data_size: 1,
            data: [3, 0, 0, 0, 0],
        };
        let mut replies = vec![(
            Query::FirmwareVersion {},
            Response::Firmware { major: 2, minor: 1 },
        )];
        replies.extend_from_slice(&scope);
        replies.extend(
            [
                AssignmentLayer::Normal,
                AssignmentLayer::Hypershift,
                AssignmentLayer::Normal,
            ]
            .map(|layer| {
                (
                    Query::SlotOneButtonAssignment {
                        button: NagaButton::WheelClick,
                        layer,
                    },
                    Response::SlotOneButtonAssignment {
                        button: NagaButton::WheelClick,
                        requested_layer: layer,
                        report: report.clone(),
                    },
                )
            }),
        );
        replies.extend_from_slice(&scope);

        let cases = [
            (WIRED_PRODUCT_ID, 4, 1, None),
            (WIRED_PRODUCT_ID, 5, 1, Some("scope changed")),
            (RECEIVER_PRODUCT_ID, 4, 1, None),
            (RECEIVER_PRODUCT_ID, 4, 0, Some("Receiver link changed")),
        ];
        for (product, final_sideplate, final_link, error_text) in cases {
            let mut replies = replies.clone();
            replies.last_mut().unwrap().1 = Response::Sideplate {
                status: final_sideplate,
            };
            if product == RECEIVER_PRODUCT_ID {
                replies.insert(
                    0,
                    (Query::ReceiverLink {}, Response::ReceiverLink { raw: 1 }),
                );
                let insert_at = replies.len() - scope.len();
                let final_scope = replies.split_off(insert_at);
                replies.push((
                    Query::ReceiverLink {},
                    Response::ReceiverLink { raw: final_link },
                ));
                if final_link == 1 {
                    replies.extend(final_scope);
                }
            }
            let mut replies = replies.into_iter();
            let mut output = Vec::new();
            let result = report_assignments(
                &mut output,
                product,
                Some(NagaButton::WheelClick),
                |actual| {
                    let (expected, answer) = replies.next().expect("unplanned getter");
                    assert_eq!(actual, expected);
                    Ok(answer)
                },
            );
            assert!(replies.next().is_none());
            if let Some(expected) = error_text {
                assert!(result.unwrap_err().contains(expected));
                assert!(output.is_empty());
            } else {
                result.unwrap();
                let output = String::from_utf8(output).unwrap();
                assert_eq!(
                    output
                        .matches("Requested Normal (0), reported mode 1")
                        .count(),
                    2
                );
                assert!(output.contains("Requested Hypershift (1), reported mode 1"));
            }
        }
    }
}
