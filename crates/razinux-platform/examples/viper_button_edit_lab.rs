use razinux_platform::hid::{DiagnosticSession, current_user_id, discover_viper_mini_controls};
use razinux_protocol::viper_buttons::edit::ViperButtonEdit;
use std::{env, fs::File, io::Read, os::unix::ffi::OsStrExt, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    match apply_and_restore() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn apply_and_restore() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [node, descriptor] = args.as_slice() else {
        return Err("Usage: viper_button_edit_lab NODE REFERENCE-DESCRIPTOR.bin".into());
    };
    if current_user_id() == 0 {
        return Err("Run the USB lab example as an ordinary user.".into());
    }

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
        .apply_viper_button_edit(&parent, &reference, ViperButtonEdit::Apply)
        .map_err(|error| format!("{error:?}"))?;
    println!("Verified second-layer selector {}", applied.data[0]);
    let restored = session
        .apply_viper_button_edit(&parent, &reference, ViperButtonEdit::Restore)
        .map_err(|error| format!("{error:?}"))?;
    println!("Restored second-layer selector {}", restored.data[0]);
    Ok(())
}
