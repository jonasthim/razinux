use crate::blackshark_eq_cli::snapshot;
use razinux_core::{
    inventory::UsbParent,
    ipc::{
        EqualizerGains, EqualizerRouteRequest, LeviathanStereoRouteRequest,
        PlaybackEqualizerSettings,
    },
};
use rustix::fs::{MemfdFlags, OFlags, fcntl_getfl, fcntl_setfl};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsStr,
    io::{self, Read, Write},
    os::unix::ffi::OsStrExt,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

const STARTUP_TIMEOUT: Duration = Duration::from_secs(12);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Preparation {
    pub gains: EqualizerGains,
    pub usb: Option<UsbParent>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LeviathanPreparation {
    pub dialogue_level: Option<u8>,
    pub equalizer: Option<PlaybackEqualizerSettings>,
    pub usb: Option<UsbParent>,
}

#[derive(Deserialize, Serialize)]
pub(crate) enum Announcement {
    FilterLoaded,
    Rejected(String),
}

impl Announcement {
    pub fn write(&self) -> io::Result<()> {
        let mut stdout = io::stdout().lock();
        serde_json::to_writer(&mut stdout, self)?;
        stdout.write_all(b"\n")?;
        stdout.flush()
    }

    pub fn rejected(error: impl std::fmt::Display) -> Self {
        Self::Rejected(error.to_string().chars().take(512).collect())
    }
}

struct RouteChild(Child);

impl RouteChild {
    fn stop(&mut self) -> io::Result<()> {
        if self.0.try_wait()?.is_none() {
            self.0.kill()?;
        }
        self.0.wait()?;
        Ok(())
    }
}

impl Drop for RouteChild {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

pub(crate) fn run(
    request: EqualizerRouteRequest,
    usb: Option<UsbParent>,
    cancel: &AtomicBool,
    filter_loaded: &dyn Fn(),
) -> io::Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Ok(());
    }
    let preparation = snapshot(
        "razinux-resident-eq-preparation",
        &serde_json::to_vec(&Preparation {
            gains: request.gains,
            usb,
        })?,
        MemfdFlags::CLOEXEC,
    )?;
    let mut command = Command::new(crate::worker_executable()?);
    command
        .arg("--internal-prepare-resident-eq")
        .arg(std::process::id().to_string())
        .arg("--target-serial")
        .arg(request.target_serial.to_string())
        .arg("--target-cookie")
        .arg(request.graph_cookie.to_string())
        .arg("--reference")
        .arg(OsStr::from_bytes(&request.reference))
        .arg("--gains")
        .arg("/proc/self/fd/0")
        .arg("--consent")
        .stdin(Stdio::from(preparation))
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    watch_child(command, cancel, filter_loaded)
}

pub(crate) fn run_leviathan(
    request: LeviathanStereoRouteRequest,
    usb: Option<UsbParent>,
    cancel: &AtomicBool,
    filter_loaded: &dyn Fn(),
) -> io::Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Ok(());
    }
    let level = request
        .dialogue_level
        .map_or_else(|| "off".to_owned(), |value| value.to_string());
    let preparation = snapshot(
        "razinux-resident-leviathan-preparation",
        &serde_json::to_vec(&LeviathanPreparation {
            dialogue_level: request.dialogue_level,
            equalizer: request.equalizer,
            usb,
        })?,
        MemfdFlags::CLOEXEC,
    )?;
    let mut command = Command::new(crate::worker_executable()?);
    command
        .arg("--internal-prepare-resident-leviathan")
        .arg(std::process::id().to_string())
        .args([
            "--target-serial",
            &request.target_serial.to_string(),
            "--target-cookie",
            &request.graph_cookie.to_string(),
            "--dialogue-level",
            &level,
            "--consent",
        ])
        .stdin(Stdio::from(preparation))
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    watch_child(command, cancel, filter_loaded)
}

fn watch_child(
    mut command: Command,
    cancel: &AtomicBool,
    filter_loaded: &dyn Fn(),
) -> io::Result<()> {
    let mut child = RouteChild(command.spawn()?);
    let mut stdout = child
        .0
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("Missing equaliser startup channel"))?;
    fcntl_setfl(&stdout, fcntl_getfl(&stdout)? | OFlags::NONBLOCK)?;
    let deadline = Instant::now() + STARTUP_TIMEOUT;
    let mut record = Vec::new();
    let mut loaded = false;
    loop {
        if cancel.load(Ordering::Acquire) {
            return child.stop();
        }
        if !loaded {
            let mut chunk = [0; 512];
            match stdout.read(&mut chunk) {
                Ok(length) => record.extend_from_slice(&chunk[..length]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => return Err(error),
            }
            if record.len() > 4096 {
                return Err(io::Error::other("Equaliser startup response was too large"));
            }
            if record.ends_with(b"\n") {
                match serde_json::from_slice::<Announcement>(&record)? {
                    Announcement::FilterLoaded => {
                        loaded = true;
                        filter_loaded();
                    }
                    Announcement::Rejected(message) => return Err(io::Error::other(message)),
                }
            } else if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "The resident equaliser did not load in time",
                ));
            }
        }
        if let Some(result) = child.0.try_wait()? {
            return Err(io::Error::other(format!(
                "The resident equaliser stopped ({result})"
            )));
        }
        thread::park_timeout(POLL_INTERVAL);
    }
}
