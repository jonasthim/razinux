use razinux_core::synapse4::{MAX_FILE_BYTES, Synapse4File};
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
    file.take(MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    let observed = Synapse4File::from_bytes(&bytes)?;
    serde_json::to_writer_pretty(&mut *output, &observed)?;
    writeln!(output)
}
