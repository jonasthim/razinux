use razinux_platform::hid::{DiagnosticSession, current_user_id, discover_naga_controls};
use razinux_protocol::naga_pro::wired_effect_edit::{FirmwareEffect, WiredEffectEdit};
use std::{env, num::NonZeroU8, os::unix::ffi::OsStrExt, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    match apply_and_restore() {
        Ok(()) => {
            println!("Verified the static effect and restored the original lighting observations");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn apply_and_restore() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [node, region, colour] = args.as_slice() else {
        return Err("Usage: naga_firmware_effect_lab NODE REGION RRGGBB".into());
    };
    if current_user_id() == 0 {
        return Err("Run the USB lab example as an ordinary user.".into());
    }
    let region: NonZeroU8 = region.to_str().ok_or("Expected a region ID.")?.parse()?;
    let colour = colour
        .to_str()
        .filter(|value| value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or("Expected six hexadecimal RGB digits.")?;
    let [_, r, g, b] = u32::from_str_radix(colour, 16)?.to_be_bytes();
    let devices = discover_naga_controls()?;
    let device = devices
        .iter()
        .find(|device| device.path().to_bytes() == node.as_bytes())
        .ok_or("The selected node is not a Naga USB control interface.")?;
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or("XDG_RUNTIME_DIR is required for the device lock.")?;
    let parent = device.usb_parent()?;
    let mut session =
        DiagnosticSession::open(device, &runtime).map_err(|error| format!("{error:?}"))?;
    let baseline = session
        .read_wired_effect_snapshot_lab(&parent)
        .map_err(|error| format!("{error:?}"))?;
    let edit = WiredEffectEdit::new(&baseline, region, FirmwareEffect::Static([r, g, b]))
        .map_err(|error| format!("{error:?}"))?;
    let applied = session
        .apply_wired_effect_edit_lab(&parent, &edit)
        .map_err(|error| format!("{error:?}"))?;
    let restore = edit
        .restoration(&applied)
        .map_err(|error| format!("{error:?}"))?;
    session
        .apply_wired_effect_edit_lab(&parent, &restore)
        .map_err(|error| format!("{error:?}"))?;
    Ok(())
}
