use razinux_platform::discovery::discover_razer_usb;
use std::{env, ffi::OsString, path::Path, process::ExitCode};
mod audio_sinks_cli;
mod blackshark_eq_cli;
mod device_worker;
mod diagnostics;
mod naga_connections;
mod naga_profile_cli;
mod pipewire_eq;
mod playback_cli;
mod recording_cli;
mod resident_equalizer;
mod resident_playback;
#[cfg(feature = "x11-text-paste-lab")]
mod resident_text;
mod session;
mod synapse4_cli;
#[cfg(feature = "x11-text-paste-lab")]
mod text_cli;

const USAGE: &str = "Usage: razinux devices [--sysfs-root PATH]\n       razinux hid-devices\n       razinux input-sources [--json]\n       razinux recording-sources [--runtime-dir PATH]\n       razinux record-input --source PATH --consent [--runtime-dir PATH] [--stop-after-ms N] [--stop-key CODE|none]\n       razinux play-macro --name NAME --consent [--runtime-dir PATH]\n       razinux inspect-synapse4 PATH [--huntsman-actuation]\n       razinux prepare-naga-sideplate-profile NAME\n       razinux prepare-synapse4-naga-v2-pro SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-hyperspeed-mouse SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-legacy-pro-mouse SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-naga SOURCE PROFILE_NUMBER [TEMPLATE DEVICE_ID] [--with-macros]\n       razinux prepare-synapse4-viper-mini SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-viper-v3-pro SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-basilisk-v3 SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-deathadder-v3-pro SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-deathadder-v3-hyperspeed SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-cobra-pro SOURCE PROFILE_NUMBER [--with-macros]\n       razinux prepare-synapse4-huntsman-v3-pro SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-blackwidow-v4 SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-digital-keyboard SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-headset SOURCE PROFILE_NUMBER\n       razinux prepare-synapse4-mousemat SOURCE PROFILE_NUMBER\n       razinux import-synapse4-macro SOURCE MACRO_NUMBER [--runtime-dir PATH]\n       razinux assign-naga-profile PROFILE_NAME [--device PATH] [--runtime-dir PATH]\n       razinux audio-sinks [--json]\n       razinux blackshark-eq --target-serial ID --target-cookie COOKIE --reference PATH --gains PATH --consent\n       razinux blackshark-eq import-reference SOURCE DESTINATION\n       razinux leviathan-stereo --target-serial ID --target-cookie COOKIE --dialogue-level off|0..100 [--reference PATH --gains PATH] [--device USB_SYSFS_PATH] --consent\n       razinux leviathan-stereo resident start|status|stop [OPTIONS]\n       razinux leviathan-stereo import-reference SOURCE DESTINATION\n       razinux naga-status [--device PATH]\n       razinux naga-firmware-status [--device PATH]\n       razinux naga-identity [--device PATH]\n       razinux naga-wheel-status [--device PATH]\n       razinux naga-buttons-status [--device PATH]\n       razinux naga-button-banks-status [--device PATH]\n       razinux naga-lighting-status [--device PATH]\n       razinux naga-brightness-selectors [--device PATH]\n       razinux naga-host-lighting-status [--device PATH]\n       razinux naga-effects-status [--device PATH]\n       razinux naga-onboard-status [--device PATH]\n       razinux naga-onboard-watch [--device PATH] [--duration-ms 200..30000]\n       razinux naga-battery-status [--device PATH]\n       razinux naga-power-status [--device PATH]\n       razinux naga-sensor-status [--device PATH]\n       razinux naga-receiver-status [--device PATH]\n       razinux naga-receiver-firmware-status [--device PATH]\n       razinux naga-connection-status [--wired DEVICE --receiver DEVICE]\n       razinux viper-mini-status [--device PATH]\n       razinux viper-mini-lighting-status [--device PATH]\n       razinux service run|status|stop|inventory|rescan|audio-sinks|focused-profile|focused-wheel-browsing [--runtime-dir PATH] [--state-dir PATH] [--devices off|native]\n       razinux --help\n       razinux --version\n\nrecord-input records global input: Linux keys/buttons and raw relative motion/wheel frames. Keep the source idle and release all keys/buttons before admission. No automatic save.";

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
    use diagnostics::DeviceReadout;
    match args.as_slice() {
        [command, parent] if command == "--internal-input-worker" => {
            razinux::input_worker::run(parent)
        }
        [command, parent] if command == "--internal-device-worker" => device_worker::run(parent),
        #[cfg(feature = "keyboard-onboard-key-write-lab")]
        [command, node] if command == "--internal-keyboard-slot-lab" => {
            device_worker::keyboard::command(node)
        }
        [command, parent] if command == "--internal-playback-worker" => {
            resident_playback::run(parent)
        }
        [command, cookie, arguments] if command == "--internal-eq-route" => {
            blackshark_eq_cli::worker(cookie, arguments, false)
        }
        [command, cookie, arguments] if command == "--internal-resident-eq-route" => {
            blackshark_eq_cli::worker(cookie, arguments, true)
        }
        [command, parent, options @ ..] if command == "--internal-prepare-resident-eq" => {
            blackshark_eq_cli::prepare_resident(parent, options)
        }
        [command, parent, options @ ..] if command == "--internal-prepare-resident-leviathan" => {
            blackshark_eq_cli::prepare_leviathan_resident(parent, options)
        }
        [command, rest @ ..] if command == "audio-sinks" => audio_sinks_cli::command(rest),
        [command, rest @ ..] if command == "blackshark-eq" => blackshark_eq_cli::command(rest),
        [command, rest @ ..] if command == "leviathan-stereo" => {
            blackshark_eq_cli::leviathan_command(rest)
        }
        [command, rest @ ..] if command == "play-macro" => playback_cli::command(rest),
        #[cfg(feature = "x11-text-paste-lab")]
        [command, parent] if command == "--internal-saved-text-worker" => {
            resident_text::run(parent)
        }
        #[cfg(feature = "x11-text-paste-lab")]
        [command, rest @ ..] if command == "play-naga-text" => text_cli::command(rest),
        [command, rest @ ..] if command == "inspect-synapse4" => synapse4_cli::command(rest),
        [command, rest @ ..] if command == "assign-naga-profile" => naga_profile_cli::command(rest),
        [command, rest @ ..] if command == "import-synapse4-macro" => {
            synapse4_cli::import_macro(rest)
        }
        [command, rest @ ..] if command == "prepare-naga-sideplate-profile" => {
            naga_profile_cli::prepare_sideplate_profile(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-viper-mini" => {
            synapse4_cli::prepare_viper_mini(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-basilisk-v3" => {
            synapse4_cli::prepare_basilisk_v3(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-digital-keyboard" => {
            synapse4_cli::prepare_keyboard_family(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-blackwidow-v4" => {
            synapse4_cli::prepare_blackwidow_v4(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-mousemat" => {
            synapse4_cli::prepare_mousemat(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-headset" => {
            synapse4_cli::prepare_headset(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-huntsman-v3-pro" => {
            synapse4_cli::prepare_huntsman_v3_pro(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-cobra-pro" => {
            synapse4_cli::prepare_cobra_pro(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-viper-v3-pro" => {
            synapse4_cli::prepare_viper_v3_pro(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-legacy-pro-mouse" => {
            synapse4_cli::prepare_legacy_pro_mouse(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-hyperspeed-mouse" => {
            synapse4_cli::prepare_hyperspeed_mouse(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-naga-v2-pro" => {
            synapse4_cli::prepare_naga_v2_pro(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-deathadder-v3-hyperspeed" => {
            synapse4_cli::prepare_deathadder_v3_hyperspeed(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-deathadder-v3-pro" => {
            synapse4_cli::prepare_deathadder_v3_pro(rest)
        }
        [command, rest @ ..] if command == "prepare-synapse4-naga" => {
            synapse4_cli::prepare_naga(rest)
        }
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
        [command] if command == "naga-status" => diagnostics::status(None, DeviceReadout::Status),
        [command] if command == "naga-firmware-status" => {
            diagnostics::status(None, DeviceReadout::Firmware)
        }
        [command, flag, path] if command == "naga-firmware-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Firmware)
        }
        [command] if command == "naga-identity" => {
            diagnostics::status(None, DeviceReadout::Identity)
        }
        [command, flag, path] if command == "naga-identity" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Identity)
        }
        [command, rest @ ..] if command == "naga-connection-status" => {
            naga_connections::command(rest)
        }
        [command, flag, path] if command == "naga-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Status)
        }
        [command] if command == "naga-wheel-status" => {
            diagnostics::status(None, DeviceReadout::Wheel)
        }
        [command, flag, path] if command == "naga-wheel-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Wheel)
        }
        [command] if command == "naga-buttons-status" => {
            diagnostics::status(None, DeviceReadout::ButtonAssignments)
        }
        [command] if command == "naga-button-banks-status" => {
            diagnostics::status(None, DeviceReadout::ButtonBanks)
        }
        [command, flag, path] if command == "naga-button-banks-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::ButtonBanks)
        }
        [command, flag, path] if command == "naga-buttons-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::ButtonAssignments)
        }
        [command] if command == "naga-lighting-status" => {
            diagnostics::status(None, DeviceReadout::Lighting)
        }
        [command, flag, path] if command == "naga-lighting-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Lighting)
        }
        [command] if command == "naga-brightness-selectors" => {
            diagnostics::status(None, DeviceReadout::BrightnessSelectors)
        }
        [command, flag, path] if command == "naga-brightness-selectors" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::BrightnessSelectors)
        }
        [command] if command == "naga-host-lighting-status" => {
            diagnostics::status(None, DeviceReadout::HostLighting)
        }
        [command, flag, path] if command == "naga-host-lighting-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::HostLighting)
        }
        [command] if command == "naga-effects-status" => {
            diagnostics::status(None, DeviceReadout::Effects)
        }
        [command, flag, path] if command == "naga-effects-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Effects)
        }
        [command] if command == "naga-onboard-status" => {
            diagnostics::status(None, DeviceReadout::Onboard)
        }
        [command, rest @ ..] if command == "naga-onboard-watch" => {
            diagnostics::onboard_watch_command(rest)
        }
        [command, flag, path] if command == "naga-onboard-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Onboard)
        }
        [command] if command == "naga-sensor-status" => {
            diagnostics::status(None, DeviceReadout::Sensor)
        }
        [command, flag, path] if command == "naga-sensor-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Sensor)
        }
        [command] if command == "naga-battery-status" => {
            diagnostics::status(None, DeviceReadout::Battery)
        }
        [command, flag, path] if command == "naga-battery-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Battery)
        }
        [command] if command == "naga-receiver-status" => {
            diagnostics::status(None, DeviceReadout::Receiver)
        }
        [command, flag, path] if command == "naga-receiver-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Receiver)
        }
        [command] if command == "naga-receiver-firmware-status" => {
            diagnostics::status(None, DeviceReadout::ReceiverFirmware)
        }
        [command, flag, path]
            if command == "naga-receiver-firmware-status" && flag == "--device" =>
        {
            diagnostics::status(Some(path), DeviceReadout::ReceiverFirmware)
        }
        [command] if command == "naga-power-status" => {
            diagnostics::status(None, DeviceReadout::Power)
        }
        [command, flag, path] if command == "naga-power-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::Power)
        }
        [command] if command == "viper-mini-status" => {
            diagnostics::status(None, DeviceReadout::ViperMini)
        }
        [command, flag, path] if command == "viper-mini-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::ViperMini)
        }
        [command] if command == "viper-mini-lighting-status" => {
            diagnostics::status(None, DeviceReadout::ViperMiniLighting)
        }
        [command, flag, path] if command == "viper-mini-lighting-status" && flag == "--device" => {
            diagnostics::status(Some(path), DeviceReadout::ViperMiniLighting)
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
