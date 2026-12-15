use razinux_platform::hid::{DiagnosticSession, current_user_id, discover_viper_mini_controls};
use razinux_protocol::naga_pro::{stages::Observation, viper_stage_edit::ViperStageEdit};
use std::{
    env, ffi::OsStr, fs::File, io::Read, os::unix::ffi::OsStrExt, path::PathBuf, process::ExitCode,
};

fn main() -> ExitCode {
    match apply() {
        Ok(observed) => {
            println!("{}", serde_json::to_string(&observed).unwrap());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn apply() -> Result<Observation, Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [node, descriptor, baseline, action @ ..] = args.as_slice() else {
        return Err(usage().into());
    };
    if current_user_id() == 0 {
        return Err("Run the USB lab example as an ordinary user.".into());
    }
    let baseline = serde_json::from_slice(&read_bounded(baseline, 4096)?)?;
    let edit = match action {
        [targets] => ViperStageEdit::new(baseline, serde_json::from_slice(targets.as_bytes())?),
        [restore, original] if restore == "--restore" => {
            let original = serde_json::from_slice(&read_bounded(original, 4096)?)?;
            ViperStageEdit::restore(baseline, &original)
        }
        _ => return Err(usage().into()),
    }
    .map_err(|error| format!("{error:?}"))?;
    let devices = discover_viper_mini_controls()?;
    let device = devices
        .iter()
        .find(|dev| dev.path().to_bytes() == node.as_bytes())
        .ok_or("The selected node is not a Viper Mini USB interface 0.")?;
    let reference = read_bounded(descriptor, hidapi::MAX_REPORT_DESCRIPTOR_SIZE)?;
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or("XDG_RUNTIME_DIR is required for the device lock.")?;
    let parent = device.usb_parent()?;
    let mut session =
        DiagnosticSession::open(device, &runtime).map_err(|error| format!("{error:?}"))?;
    session
        .apply_viper_stage_edit(&parent, &reference, &edit)
        .map_err(|error| format!("{error:?}").into())
}

fn usage() -> &'static str {
    "Usage: viper_stage_lab NODE DESCRIPTOR.bin BASELINE.json {LEVELS_JSON | --restore ORIGINAL.json}"
}

fn read_bounded(path: &OsStr, limit: usize) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut contents = Vec::new();
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut contents)?;
    if contents.is_empty() || contents.len() > limit {
        return Err("Invalid USB lab input size.".into());
    }
    Ok(contents)
}
