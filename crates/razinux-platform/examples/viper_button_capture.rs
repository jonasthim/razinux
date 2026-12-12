use razinux_platform::hid::{DiagnosticSession, current_user_id, discover_viper_mini_controls};
use std::{
    env,
    fs::File,
    io::{self, Read, Write},
    os::unix::ffi::OsStrExt,
    path::PathBuf,
    process::ExitCode,
};

fn main() -> ExitCode {
    match capture() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn capture() -> Result<bool, Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [node, descriptor] = args.as_slice() else {
        return Err("Usage: viper_button_capture /dev/hidrawN REFERENCE-DESCRIPTOR.bin".into());
    };
    if current_user_id() == 0 {
        return Err("Run this capture as the desktop user.".into());
    }
    let devices = discover_viper_mini_controls()?;
    let device = devices
        .iter()
        .find(|dev| dev.path().to_bytes() == node.as_bytes())
        .ok_or("The selected node is not a Viper Mini USB interface 0.")?;
    let reference = &mut Vec::new();
    File::open(descriptor)?.take(4097).read_to_end(reference)?;
    if reference.is_empty() || reference.len() > hidapi::MAX_REPORT_DESCRIPTOR_SIZE {
        return Err("Invalid reference descriptor length.".into());
    }
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or("XDG_RUNTIME_DIR is required for the device lock.")?;
    let parent = device.usb_parent()?;
    let mut session =
        DiagnosticSession::open(device, &runtime).map_err(|error| format!("{error:?}"))?;
    let capture = session
        .capture_viper_buttons(&parent, reference)
        .map_err(|error| format!("{error:?}"))?;
    let mut stdout = io::stdout().lock();
    serde_json::to_writer_pretty(&mut stdout, &capture)?;
    writeln!(stdout)?;
    Ok(capture.outcome.is_ok())
}
