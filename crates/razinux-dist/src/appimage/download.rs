//! Fresh, bounded transfers; only bytes matching the original pin may leave staging.
use super::{fail, verify_file};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

const MAX_ATTEMPTS: usize = 3;
pub(super) struct Input<'a> {
    pub name: &'a Path,
    pub url: &'a str,
    pub size: u64,
    pub hash: &'a str,
}

fn discard(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

pub(super) fn verified(root: &Path, input: Input<'_>, program: &Path) -> io::Result<PathBuf> {
    let mut last = String::new();
    for attempt in 1..=MAX_ATTEMPTS {
        let payload = root.join(format!("payload-{attempt}"));
        // Keep curl's output in a named file, never append retried responses to stdout.
        drop(
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&payload)?,
        );
        let status = Command::new(program)
            .args([
                "--disable",
                "--fail",
                "--location",
                "--silent",
                "--show-error",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--max-time",
                "120",
                "--max-filesize",
            ])
            .arg(input.size.to_string())
            .arg("--output")
            .arg(&payload)
            .arg(input.url)
            .stdout(Stdio::null())
            .status();
        let status = match status {
            Ok(status) => status,
            Err(error) => {
                discard(&payload)?;
                return Err(fail(format!(
                    "Cannot execute download for {}: {error}",
                    input.name.display()
                )));
            }
        };
        if status.success() {
            match verify_file(&payload, input.size, input.hash) {
                Ok(()) => return Ok(payload),
                Err(error) => last = error.to_string(),
            }
        } else {
            last = format!("download process failed ({status})");
        }
        // Retain diagnostics, not rejected bytes. At most one bounded payload is live.
        eprintln!(
            "AppImage input {} attempt {attempt}/{MAX_ATTEMPTS} rejected: {last}",
            input.name.display()
        );
        discard(&payload)?;
        if attempt < MAX_ATTEMPTS {
            std::thread::sleep(Duration::from_millis(250));
        }
    }
    Err(fail(format!(
        "AppImage input {} ({}) rejected after {MAX_ATTEMPTS} verified attempts: {last}",
        input.name.display(),
        input.url
    )))
}

#[cfg(test)]
mod tests;
