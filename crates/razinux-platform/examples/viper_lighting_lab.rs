use razinux_platform::hid::{DiagnosticSession, current_user_id, discover_viper_mini_controls};
use razinux_protocol::naga_pro::wired_lighting_edit::WiredBrightnessEdit;
use std::{env, fs::File, io::Read, os::unix::ffi::OsStrExt, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    match apply_and_restore() {
        Ok((applied, restored)) => {
            println!("Verified Logo raw brightness {applied} and restored {restored}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn apply_and_restore() -> Result<(u8, u8), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [node, descriptor, baseline, target] = args.as_slice() else {
        return Err(
            "Usage: viper_lighting_lab NODE REFERENCE-DESCRIPTOR.bin BASELINE-RAW TARGET-PERCENT"
                .into(),
        );
    };
    if current_user_id() == 0 {
        return Err("Run the USB lab example as an ordinary user.".into());
    }
    let baseline = baseline.to_str().ok_or("Expected a raw byte.")?.parse()?;
    let target = target.to_str().ok_or("Expected a percentage.")?.parse()?;
    let edit = WiredBrightnessEdit::new_viper_mini(baseline, target)
        .map_err(|error| format!("{error:?}"))?;

    let devices = discover_viper_mini_controls()?;
    let device = devices
        .iter()
        .find(|dev| dev.path().to_bytes() == node.as_bytes())
        .ok_or("The selected node is not a Viper Mini USB interface 0.")?;
    let mut reference = Vec::new();
    File::open(descriptor)?
        .take(hidapi::MAX_REPORT_DESCRIPTOR_SIZE as u64 + 1)
        .read_to_end(&mut reference)?;
    if reference.is_empty() || reference.len() > hidapi::MAX_REPORT_DESCRIPTOR_SIZE {
        return Err("Invalid reference descriptor length.".into());
    }
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or("XDG_RUNTIME_DIR is required for the device lock.")?;
    let parent = device.usb_parent()?;
    let mut session =
        DiagnosticSession::open(device, &runtime).map_err(|error| format!("{error:?}"))?;
    let applied = session
        .apply_viper_brightness_edit(&parent, &reference, &edit)
        .map_err(|error| format!("{error:?}"))?;
    let restore = edit
        .restoration(&applied)
        .map_err(|error| format!("{error:?}"))?;
    let restored = session
        .apply_viper_brightness_edit(&parent, &reference, &restore)
        .map_err(|error| format!("{error:?}"))?;
    Ok((applied.samples[0].raw, restored.samples[0].raw))
}
