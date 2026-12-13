use razinux_platform::hid::{DiagnosticSession, current_user_id, discover_viper_mini_controls};
use razinux_protocol::naga_pro::{PollingRate, viper_polling_edit::ViperPollingEdit};
use std::{
    env, ffi::OsStr, fs::File, io::Read, os::unix::ffi::OsStrExt, path::PathBuf, process::ExitCode,
};

fn main() -> ExitCode {
    match apply() {
        Ok(rate) => {
            println!("Verified {} Hz", rate.hertz());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn apply() -> Result<PollingRate, Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [node, descriptor, baseline, target] = args.as_slice() else {
        return Err(
            "Usage: viper_polling_lab NODE REFERENCE-DESCRIPTOR.bin BASELINE-HZ TARGET-HZ".into(),
        );
    };
    if current_user_id() == 0 {
        return Err("Run the USB lab example as an ordinary user.".into());
    }
    let edit = ViperPollingEdit::new(parse_rate(baseline)?, parse_rate(target)?)
        .ok_or("The target rate must differ from the baseline.")?;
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
    session
        .apply_viper_polling_edit(&parent, &reference, &edit)
        .map_err(|error| format!("{error:?}").into())
}

fn parse_rate(value: &OsStr) -> Result<PollingRate, &'static str> {
    match value.as_bytes() {
        b"125" => Ok(PollingRate::Hz125),
        b"500" => Ok(PollingRate::Hz500),
        b"1000" => Ok(PollingRate::Hz1000),
        _ => Err("Choose 125, 500 or 1000 Hz."),
    }
}
