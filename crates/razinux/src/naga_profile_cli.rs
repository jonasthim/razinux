use razinux_core::{
    inventory::InventoryPhase,
    workspace::{ProfileBundle, WorkspaceEdit},
};
use razinux_service::{session::Client, workspace_repository::encode_profile};
use std::{
    env,
    ffi::{OsStr, OsString},
    io::{self, Write},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::ExitCode,
    thread,
    time::{Duration, Instant},
};

const USAGE: &str =
    "Usage: razinux assign-naga-profile PROFILE_NAME [--device PATH] [--runtime-dir PATH]";

pub(super) fn prepare_sideplate_profile(args: &[OsString]) -> ExitCode {
    let [name] = args else {
        eprintln!("Usage: razinux prepare-naga-sideplate-profile NAME");
        return ExitCode::from(2);
    };
    let Some(name) = name.to_str() else {
        eprintln!("Enter a UTF-8 profile name.");
        return ExitCode::from(2);
    };
    let bundle = ProfileBundle::naga_sideplate_profile(name.to_owned());
    let result = encode_profile(&bundle)
        .map_err(io::Error::other)
        .and_then(|bytes| io::stdout().lock().write_all(&bytes));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Cannot prepare Naga Pro sideplate profile: {error}");
            ExitCode::FAILURE
        }
    }
}

pub(super) fn command(args: &[OsString]) -> ExitCode {
    let Some((profile, options)) = args.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let Some(profile) = profile.to_str().filter(|name| !name.is_empty()) else {
        eprintln!("Enter the saved profile's name.");
        return ExitCode::from(2);
    };
    let mut device = None;
    let mut runtime = None;
    let mut flags = options.chunks_exact(2);
    for pair in &mut flags {
        match pair[0].to_str() {
            Some("--device") if device.is_none() => device = Some(pair[1].as_os_str()),
            Some("--runtime-dir") if runtime.is_none() => runtime = Some(PathBuf::from(&pair[1])),
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    if !flags.remainder().is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let Some(runtime) = runtime.or_else(|| env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from))
    else {
        eprintln!("Set XDG_RUNTIME_DIR or provide --runtime-dir.");
        return ExitCode::FAILURE;
    };
    match assign(&runtime, profile, device) {
        Ok(true) => {
            println!("Assigned the saved profile to the wired Naga Pro.");
            ExitCode::SUCCESS
        }
        Ok(false) => {
            println!("The saved profile is already assigned to this wired Naga Pro.");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!(
                "Cannot assign Naga Pro profile: {}",
                error.to_string().escape_debug()
            );
            ExitCode::FAILURE
        }
    }
}

fn assign(runtime: &Path, name: &str, path: Option<&OsStr>) -> io::Result<bool> {
    let mut client = Client::connect(runtime)?;
    let snapshot = client
        .load_workspace()?
        .ok_or_else(|| io::Error::other("Import a Naga Pro profile first"))?;
    let profile = snapshot
        .workspace
        .profiles
        .iter()
        .find(|profile| profile.name == name)
        .ok_or_else(|| io::Error::other("No saved profile has that name"))?;
    let mut imported = profile.imported_naga.iter();
    let (entry, mouse) = imported
        .next()
        .filter(|_| imported.next().is_none())
        .ok_or_else(|| io::Error::other("Choose a profile with one imported Naga Pro entry"))?;
    let view = client.load_inventory()?;
    if view.status.phase != InventoryPhase::Ready {
        return Err(io::Error::other("Device inventory is not ready"));
    }
    let connections = view.usb_connections().map_err(io::Error::other)?;
    let mut eligible = connections.iter().filter(|connection| {
        connection.supports_naga_wired_identity_read()
            && path.is_none_or(|path| {
                connection
                    .endpoints
                    .iter()
                    .any(|endpoint| endpoint.interface == 0 && endpoint.path == path.as_bytes())
            })
    });
    let target = eligible
        .next()
        .ok_or_else(|| io::Error::other("No matching wired Naga Pro control interface"))?;
    if eligible.next().is_some() {
        return Err(io::Error::other(
            "Multiple wired Naga Pro control interfaces found. Select one with --device PATH.",
        ));
    }
    let job = client.start_naga_identity_read(target.handle)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    let key = loop {
        if let Some(key) = client.poll_naga_identity_read(target.handle, job)? {
            break key;
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Naga Pro identity read expired",
            ));
        }
        thread::sleep(Duration::from_millis(20));
    };

    let previous = mouse.target;
    let profile_id = profile.id;
    let entry = *entry;
    if previous == Some(key) {
        return Ok(false);
    }
    let mut workspace = snapshot.workspace;
    workspace
        .edit(WorkspaceEdit::AssignImportedNaga {
            profile: profile_id,
            entry,
            target: key,
        })
        .map_err(io::Error::other)?;
    client.save_workspace(Some(snapshot.generation), &workspace)?;
    Ok(true)
}
