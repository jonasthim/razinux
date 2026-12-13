use razinux_core::{
    device::DeviceId,
    synapse4::{MAX_FILE_BYTES, Synapse4File},
};
use razinux_service::workspace_repository::{MAX_DOCUMENT, decode_profile, encode_profile};
use rustix::fs::{Mode, OFlags};
use std::{
    ffi::OsString,
    fs::File,
    io::{self, Read, Write},
    path::Path,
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
    let [source, number, template, device] = args else {
        eprintln!("Usage: razinux prepare-synapse4-naga SOURCE PROFILE_NUMBER TEMPLATE DEVICE_ID");
        return ExitCode::from(2);
    };
    let Some(index) = number
        .to_str()
        .and_then(|value| value.parse::<usize>().ok())
        .and_then(|number| number.checked_sub(1))
    else {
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
        let draft = file.draft_naga_wired_profile(index, device, template)?;
        let bytes = encode_profile(&draft).map_err(io::Error::other)?;
        io::stdout().lock().write_all(&bytes)
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Cannot prepare Naga Pro profile: {error}");
            ExitCode::FAILURE
        }
    }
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
