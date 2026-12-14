use razinux_core::{
    device::DeviceId,
    ipc::{MacroPlaybackPhase, SavedTextAssignment},
    workspace::{MouseBindingInput, MouseButtonAction, MouseButtonLayer, MouseSideplate},
};
use razinux_service::session::Client;
use std::{env, ffi::OsString, io, path::PathBuf, process::ExitCode, thread, time::Duration};

pub(super) const USAGE: &str = "Usage: razinux play-naga-text --profile NAME --plate 2|6|12 --button N --layer base|second --consent [--device UUID] [--runtime-dir PATH]";

pub(super) fn command(mut args: &[OsString]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let mut profile = None;
    let mut plate = None;
    let mut button = None;
    let mut layer = None;
    let mut device = None;
    let mut runtime = None;
    let mut consent = false;
    loop {
        match args {
            [flag, value, rest @ ..] if flag == "--profile" && profile.is_none() => {
                profile = value.to_str().filter(|name| !name.is_empty());
                if profile.is_none() {
                    return usage();
                }
                args = rest;
            }
            [flag, value, rest @ ..] if flag == "--plate" && plate.is_none() => {
                plate = match value.to_str() {
                    Some("2") => Some(MouseSideplate::TwoButtons),
                    Some("6") => Some(MouseSideplate::SixButtons),
                    Some("12") => Some(MouseSideplate::TwelveButtons),
                    _ => return usage(),
                };
                args = rest;
            }
            [flag, value, rest @ ..] if flag == "--button" && button.is_none() => {
                button = value.to_str().and_then(|value| value.parse::<u8>().ok());
                if button.is_none() {
                    return usage();
                }
                args = rest;
            }
            [flag, value, rest @ ..] if flag == "--layer" && layer.is_none() => {
                layer = match value.to_str() {
                    Some("base") => Some(MouseButtonLayer::Base),
                    Some("second") => Some(MouseButtonLayer::Second),
                    _ => return usage(),
                };
                args = rest;
            }
            [flag, value, rest @ ..] if flag == "--device" && device.is_none() => {
                device = value
                    .to_str()
                    .and_then(|value| value.parse::<DeviceId>().ok());
                if device.is_none_or(|id| id.is_nil()) {
                    return usage();
                }
                args = rest;
            }
            [flag, value, rest @ ..] if flag == "--runtime-dir" && runtime.is_none() => {
                runtime = Some(PathBuf::from(value));
                args = rest;
            }
            [flag, rest @ ..] if flag == "--consent" && !consent => {
                consent = true;
                args = rest;
            }
            [] => break,
            _ => return usage(),
        }
    }
    let (Some(profile), Some(plate), Some(position), Some(layer), true) =
        (profile, plate, button, layer, consent)
    else {
        return usage();
    };
    if position == 0 || position > plate.button_count() {
        return usage();
    }
    let Some(runtime) = runtime.or_else(|| env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from))
    else {
        eprintln!("Set XDG_RUNTIME_DIR or provide a private --runtime-dir.");
        return ExitCode::FAILURE;
    };
    let input = MouseBindingInput::Side { plate, position };
    match play(&runtime, profile, device, input, layer) {
        Ok(()) => {
            println!("Text playback finished.");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Text playback: {}", error.to_string().escape_debug());
            ExitCode::FAILURE
        }
    }
}

fn play(
    runtime: &std::path::Path,
    name: &str,
    device: Option<DeviceId>,
    input: MouseBindingInput,
    layer: MouseButtonLayer,
) -> io::Result<()> {
    let mut client = Client::connect(runtime)?;
    let snapshot = client
        .load_workspace()?
        .ok_or_else(|| io::Error::other("No saved workspace"))?;
    let profile = snapshot
        .workspace
        .profiles
        .iter()
        .find(|profile| profile.name == name)
        .ok_or_else(|| io::Error::other("No saved profile with that name"))?;
    let mut devices = profile.mouse_buttons.iter().filter(|(candidate, rows)| {
        device.is_none_or(|requested| requested == **candidate)
            && rows.iter().any(|binding| {
                binding.input == input
                    && binding.layer == layer
                    && matches!(binding.action, MouseButtonAction::Text(_))
            })
    });
    let (&device, _) = devices
        .next()
        .ok_or_else(|| io::Error::other("No saved text on the selected button and layer"))?;
    if devices.next().is_some() {
        return Err(io::Error::other(
            "Multiple devices have a text assignment there. Specify --device.",
        ));
    }
    let job = client.start_saved_text_playback(
        SavedTextAssignment {
            profile: profile.id,
            device,
            input,
            layer,
        },
        snapshot.generation,
        true,
    )?;
    loop {
        match client.poll_macro_playback(job)? {
            MacroPlaybackPhase::Running | MacroPlaybackPhase::Stopping => {
                thread::sleep(Duration::from_millis(25));
            }
            MacroPlaybackPhase::Completed => return Ok(()),
            MacroPlaybackPhase::Cancelled => return Err(io::Error::other("The run was cancelled")),
            MacroPlaybackPhase::Failed { message } => return Err(io::Error::other(message)),
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}
