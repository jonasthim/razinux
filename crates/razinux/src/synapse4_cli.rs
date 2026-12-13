use razinux_core::{
    device::DeviceId,
    synapse4::{MAX_FILE_BYTES, Synapse4File},
    workspace::{Macro, Workspace, WorkspaceEdit},
};
use razinux_service::{
    session::Client,
    workspace_repository::{MAX_DOCUMENT, decode_profile, encode_profile},
};
use rustix::fs::{Mode, OFlags};
use std::{
    env,
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

pub(super) fn command(args: &[OsString]) -> ExitCode {
    let [path] = args else {
        eprintln!("Usage: razinux inspect-synapse4 PATH");
        return ExitCode::from(2);
    };
    match inspect(Path::new(path), &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Cannot inspect Synapse 4 profile file: {error}");
            ExitCode::FAILURE
        }
    }
}

fn inspect(path: &Path, output: &mut impl Write) -> io::Result<()> {
    let observed = Synapse4File::from_bytes(&read_file(path, MAX_FILE_BYTES)?)?;
    serde_json::to_writer_pretty(&mut *output, &observed)?;
    writeln!(output)
}

pub(super) fn prepare_naga(args: &[OsString]) -> ExitCode {
    let (source, number, template, device, with_macros) = match args {
        [source, number, template, device] => (source, number, template, device, false),
        [source, number, template, device, flag] if flag == "--with-macros" => {
            (source, number, template, device, true)
        }
        _ => {
            eprintln!(
                "Usage: razinux prepare-synapse4-naga SOURCE PROFILE_NUMBER TEMPLATE DEVICE_ID [--with-macros]"
            );
            return ExitCode::from(2);
        }
    };
    let Some(index) = one_based_index(number) else {
        eprintln!("Choose a profile number starting at 1");
        return ExitCode::from(2);
    };
    let Some(device) = device
        .to_str()
        .and_then(|value| value.parse::<DeviceId>().ok())
    else {
        eprintln!("Enter the template device UUID");
        return ExitCode::from(2);
    };
    let result = (|| {
        let file = Synapse4File::from_bytes(&read_file(Path::new(source), MAX_FILE_BYTES)?)?;
        let template = decode_profile(&read_file(Path::new(template), MAX_DOCUMENT)?)
            .map_err(io::Error::other)?;
        let draft = if with_macros {
            file.draft_naga_wired_profile_with_macros(index, device, template)?
        } else {
            file.draft_naga_wired_profile(index, device, template)?
        };
        let bytes = encode_profile(&draft).map_err(io::Error::other)?;
        io::stdout().lock().write_all(&bytes)
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "Cannot prepare Naga Pro profile: {}",
                error.to_string().escape_debug()
            );
            ExitCode::FAILURE
        }
    }
}

pub(super) fn import_macro(args: &[OsString]) -> ExitCode {
    let (source, number, runtime) = match args {
        [source, number] => (
            source,
            number,
            env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from),
        ),
        [source, number, flag, runtime] if flag == "--runtime-dir" => {
            (source, number, Some(PathBuf::from(runtime)))
        }
        _ => {
            eprintln!(
                "Usage: razinux import-synapse4-macro SOURCE MACRO_NUMBER [--runtime-dir PATH]"
            );
            return ExitCode::from(2);
        }
    };
    let Some(index) = one_based_index(number) else {
        eprintln!("Choose a macro number starting at 1");
        return ExitCode::from(2);
    };
    let Some(runtime) = runtime else {
        eprintln!("Set XDG_RUNTIME_DIR or provide --runtime-dir.");
        return ExitCode::FAILURE;
    };
    match save_macro(Path::new(source), index, &runtime) {
        Ok(draft) => {
            println!(
                "Imported macro {} with {} steps.",
                draft.name,
                draft.steps.len()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!(
                "Cannot import Synapse 4 macro: {}",
                error.to_string().escape_debug()
            );
            ExitCode::FAILURE
        }
    }
}

fn save_macro(source: &Path, index: usize, runtime: &Path) -> io::Result<Macro> {
    let source = Synapse4File::from_bytes(&read_file(source, MAX_FILE_BYTES)?)?;
    let draft = source.draft_standard_macro(index)?;
    let mut client = Client::connect(runtime)?;
    let (expected, mut workspace) = client.load_workspace()?.map_or_else(
        || (None, Workspace::default()),
        |snapshot| (Some(snapshot.generation), snapshot.workspace),
    );
    workspace
        .edit(WorkspaceEdit::PutMacro(draft.clone()))
        .map_err(io::Error::other)?;
    client.save_workspace(expected, &workspace)?;
    Ok(draft)
}

fn one_based_index(number: &OsStr) -> Option<usize> {
    number.to_str()?.parse::<usize>().ok()?.checked_sub(1)
}

fn read_file(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let file = File::from(rustix::fs::open(
        path,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )?);
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Expected a regular file",
        ));
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}
