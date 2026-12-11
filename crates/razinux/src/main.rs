use razinux_platform::discovery::discover_razer_usb;
use std::{env, ffi::OsString, path::Path, process::ExitCode};
mod device_worker;
mod diagnostics;
mod recording_cli;
mod session;

const USAGE: &str = "Usage: razinux devices [--sysfs-root PATH]\n       razinux hid-devices\n       razinux input-sources [--json]\n       razinux recording-sources [--runtime-dir PATH]\n       razinux record-input --source PATH --consent [--runtime-dir PATH] [--stop-after-ms N] [--stop-key CODE|none]\n       razinux naga-status [--device PATH]\n       razinux naga-wheel-status [--device PATH]\n       razinux naga-buttons-status [--device PATH]\n       razinux naga-lighting-status [--device PATH]\n       razinux naga-effects-status [--device PATH]\n       razinux naga-onboard-status [--device PATH]\n       razinux naga-battery-status [--device PATH]\n       razinux naga-power-status [--device PATH]\n       razinux naga-sensor-status [--device PATH]\n       razinux naga-receiver-status [--device PATH]\n       razinux service run|status|stop|inventory|rescan [--runtime-dir PATH] [--state-dir PATH] [--devices off|native]\n       razinux --help\n       razinux --version\n\nrecord-input records global input: Linux keys/buttons and raw relative motion/wheel frames. Keep the source idle and release all keys/buttons before admission. No automatic save.";

/// Keep worker processes on the same CLI image when a package upgrade replaces it.
fn worker_executable() -> std::io::Result<std::path::PathBuf> {
    #[cfg(target_os = "linux")]
    {
        Ok("/proc/self/exe".into())
    }
    #[cfg(not(target_os = "linux"))]
    {
        env::current_exe()
    }
}

fn devices(root: &Path) -> ExitCode {
    let devices = match discover_razer_usb(root) {
        Ok(devices) => devices,
        Err(error) => {
            eprintln!("Cannot enumerate USB devices: {error}");
            return ExitCode::FAILURE;
        }
    };
    if devices.is_empty() {
        println!("No complete Razer USB entries were readable.");
        return ExitCode::SUCCESS;
    }
    for device in devices {
        // Debug string formatting escapes device-controlled terminal characters.
        println!(
            "{:04x}:{:04x} {:?} (USB {:?}; discovered, unverified)",
            device.vendor_id,
            device.product_id,
            device.product.as_deref().unwrap_or("Unnamed USB device"),
            device.sysfs_name,
        );
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    use diagnostics::NagaReadout;
    match args.as_slice() {
        [command, parent] if command == "--internal-input-worker" => {
            razinux::input_worker::run(parent)
        }
        [command, parent] if command == "--internal-device-worker" => device_worker::run(parent),
        [command, rest @ ..] if command == "service" => session::command(rest),
        [command, rest @ ..] if command == "recording-sources" => {
            recording_cli::command(rest, false)
        }
        [command, rest @ ..] if command == "record-input" => recording_cli::command(rest, true),
        [command] if command == "hid-devices" => diagnostics::list(),
        [command] if command == "input-sources" => diagnostics::input_sources(false),
        [command, flag] if command == "input-sources" && flag == "--json" => {
            diagnostics::input_sources(true)
        }
        [command] if command == "naga-status" => diagnostics::status(None, NagaReadout::Status),
        [command, flag, path] if command == "naga-status" && flag == "--device" => {
            diagnostics::status(Some(path), NagaReadout::Status)
        }
        [command] if command == "naga-wheel-status" => {
            diagnostics::status(None, NagaReadout::Wheel)
        }
        [command, flag, path] if command == "naga-wheel-status" && flag == "--device" => {
            diagnostics::status(Some(path), NagaReadout::Wheel)
        }
        [command] if command == "naga-buttons-status" => {
            diagnostics::status(None, NagaReadout::TopButtons)
        }
        [command, flag, path] if command == "naga-buttons-status" && flag == "--device" => {
            diagnostics::status(Some(path), NagaReadout::TopButtons)
        }
        [command] if command == "naga-lighting-status" => {
            diagnostics::status(None, NagaReadout::Lighting)
        }
        [command, flag, path] if command == "naga-lighting-status" && flag == "--device" => {
            diagnostics::status(Some(path), NagaReadout::Lighting)
        }
        [command] if command == "naga-effects-status" => {
            diagnostics::status(None, NagaReadout::Effects)
        }
        [command, flag, path] if command == "naga-effects-status" && flag == "--device" => {
            diagnostics::status(Some(path), NagaReadout::Effects)
        }
        [command] if command == "naga-onboard-status" => {
            diagnostics::status(None, NagaReadout::Onboard)
        }
        [command, flag, path] if command == "naga-onboard-status" && flag == "--device" => {
            diagnostics::status(Some(path), NagaReadout::Onboard)
        }
        [command] if command == "naga-sensor-status" => {
            diagnostics::status(None, NagaReadout::Sensor)
        }
        [command, flag, path] if command == "naga-sensor-status" && flag == "--device" => {
            diagnostics::status(Some(path), NagaReadout::Sensor)
        }
        [command] if command == "naga-battery-status" => {
            diagnostics::status(None, NagaReadout::Battery)
        }
        [command, flag, path] if command == "naga-battery-status" && flag == "--device" => {
            diagnostics::status(Some(path), NagaReadout::Battery)
        }
        [command] if command == "naga-receiver-status" => {
            diagnostics::status(None, NagaReadout::Receiver)
        }
        [command, flag, path] if command == "naga-receiver-status" && flag == "--device" => {
            diagnostics::status(Some(path), NagaReadout::Receiver)
        }
        [command] if command == "naga-power-status" => {
            diagnostics::status(None, NagaReadout::Power)
        }
        [command, flag, path] if command == "naga-power-status" && flag == "--device" => {
            diagnostics::status(Some(path), NagaReadout::Power)
        }
        [command] if command == "devices" => devices(Path::new("/sys/bus/usb/devices")),
        [command, flag, root] if command == "devices" && flag == "--sysfs-root" => {
            devices(Path::new(root))
        }
        [] => {
            println!("Razinux: Rust reconstruction of Synapse 4 (in development).\n{USAGE}");
            ExitCode::SUCCESS
        }
        [flag] if flag == "--help" || flag == "help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        [flag] if flag == "--version" => {
            println!("razinux {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
