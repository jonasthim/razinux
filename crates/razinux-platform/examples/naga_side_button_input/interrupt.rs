use super::{SETTLE_US, WINDOW_US};
use nix::{libc, sys::stat};
use razinux_platform::{
    hid::{HidBus, UsbParentObservation, discover_razer_hid},
    input_capture::monotonic_time_us,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, Metadata, OpenOptions},
    io::{self, Read},
    os::unix::{
        ffi::OsStrExt,
        fs::{FileTypeExt, MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

pub(super) const INTERFACE: i32 = 1;
const DESCRIPTOR_SHA256: &str = "1a8ded231a2df9765104bf1d0de3449f35676de229dab0300892fda05735c40a";
const REPORT_LEN: usize = 16;
const MAX_SAMPLES: usize = 16;
const MAX_QUEUED: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Endpoint {
    path: PathBuf,
    hid_path: PathBuf,
    hid_inode: u64,
    node: NodeIdentity,
}

#[derive(Debug, PartialEq, Eq)]
struct NodeIdentity {
    fs_device: u64,
    inode: u64,
    device_number: u64,
}

impl NodeIdentity {
    fn from_metadata(metadata: Metadata) -> io::Result<Self> {
        if !metadata.file_type().is_char_device() {
            return Err(io::Error::other("Expected a hidraw character device"));
        }
        Ok(Self {
            fs_device: metadata.dev(),
            inode: metadata.ino(),
            device_number: metadata.rdev(),
        })
    }
}

#[derive(Deserialize, Serialize)]
struct Sample {
    observed_us: u64,
    bytes: [u8; REPORT_LEN],
}

#[derive(Deserialize, Serialize)]
pub(super) struct Trace {
    interface: i32,
    descriptor_sha256: String,
    samples: Vec<Sample>,
}

impl Trace {
    pub(super) fn new() -> Self {
        Self {
            interface: INTERFACE,
            descriptor_sha256: DESCRIPTOR_SHA256.to_owned(),
            samples: Vec::new(),
        }
    }

    pub(super) fn record(&mut self, report: &[u8]) -> io::Result<()> {
        if self.samples.len() == MAX_SAMPLES {
            return Err(io::Error::other(
                "Too many reports arrived for a single observation",
            ));
        }
        let bytes = report.try_into().map_err(|_| {
            io::Error::other("The selected report did not match the observed 16-byte framing")
        })?;
        self.samples.push(Sample {
            observed_us: monotonic_time_us()?,
            bytes,
        });
        Ok(())
    }

    pub(super) fn matches_window(&self, started_us: u64, finished_us: u64) -> bool {
        self.interface == INTERFACE
            && self.descriptor_sha256 == DESCRIPTOR_SHA256
            && self.samples.len() <= MAX_SAMPLES
            && self.samples.iter().all(|sample| {
                (started_us..=finished_us).contains(&sample.observed_us)
                    && matches!(sample.bytes[0], 1 | 4 | 5)
            })
            && self
                .samples
                .windows(2)
                .all(|pair| pair[0].observed_us <= pair[1].observed_us)
            && self.settled(finished_us)
    }

    pub(super) fn settled(&self, now: u64) -> bool {
        self.samples
            .last()
            .is_none_or(|sample| now.saturating_sub(sample.observed_us) >= SETTLE_US)
    }
}

pub(super) struct Stream {
    file: File,
    buffer: [u8; 64],
}

impl Stream {
    pub(super) fn packet(&mut self) -> io::Result<Option<&[u8]>> {
        match self.file.read(&mut self.buffer) {
            Ok(0) => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "The hidraw stream closed",
            )),
            Ok(len) => Ok(Some(&self.buffer[..len])),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(None),
            Err(error) => Err(error),
        }
    }
}

#[derive(Serialize)]
pub(super) struct Receipt {
    #[serde(flatten)]
    trace: Trace,
    report_id: u8,
    started_us: u64,
    finished_us: u64,
}

impl Endpoint {
    pub(super) fn discover(parent: &UsbParentObservation) -> io::Result<Self> {
        let mut entries = discover_razer_hid()?.into_iter().filter(|entry| {
            entry.bus == HidBus::Usb
                && entry.interface == INTERFACE
                && entry.usb_parent.as_ref() == Some(parent)
        });
        let entry = entries
            .next()
            .ok_or_else(|| io::Error::other("Wired Naga interface 01 was not found"))?;
        if entries.next().is_some() {
            return Err(io::Error::other("Wired Naga interface 01 is ambiguous"));
        }
        let path = PathBuf::from(std::ffi::OsStr::from_bytes(entry.path.as_bytes()));
        let name = path
            .file_name()
            .ok_or_else(|| io::Error::other("Missing hidraw node name"))?;
        let class = Path::new("/sys/class/hidraw").join(name);
        let hid_path = fs::canonicalize(class.join("device"))?;
        if !hid_path.starts_with(&parent.sysfs_path) {
            return Err(io::Error::other(
                "The hidraw node left the selected USB parent",
            ));
        }
        let hid_inode = fs::metadata(&hid_path)?.ino();
        let descriptor = fs::read(hid_path.join("report_descriptor"))?;
        if format!("{:x}", Sha256::digest(&descriptor)) != DESCRIPTOR_SHA256 {
            return Err(io::Error::other(
                "Unexpected wired Naga interface 01 descriptor",
            ));
        }
        let node = NodeIdentity::from_metadata(fs::symlink_metadata(&path)?)?;
        let (major, minor) = (
            stat::major(node.device_number),
            stat::minor(node.device_number),
        );
        if fs::read_to_string(class.join("dev"))?.trim() != format!("{major}:{minor}") {
            return Err(io::Error::other("The hidraw node does not match sysfs"));
        }
        Ok(Self {
            path,
            hid_path,
            hid_inode,
            node,
        })
    }

    pub(super) fn open_handle(&self) -> io::Result<File> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(&self.path)?;
        if NodeIdentity::from_metadata(file.metadata()?)? != self.node {
            return Err(io::Error::other("The hidraw node changed before it opened"));
        }
        Ok(file)
    }

    pub(super) fn open(&self) -> io::Result<Stream> {
        let mut stream = Stream {
            file: self.open_handle()?,
            buffer: [0; 64],
        };
        for _ in 0..MAX_QUEUED {
            if stream.packet()?.is_none() {
                return Ok(stream);
            }
        }
        Err(io::Error::other(
            "Release the mouse buttons before arming the observation",
        ))
    }

    pub(super) fn observe(&self, report_id: u8) -> io::Result<Receipt> {
        capture(&mut self.open()?, report_id)
    }
}

fn capture(stream: &mut Stream, report_id: u8) -> io::Result<Receipt> {
    let started_us = monotonic_time_us()?;
    let mut trace = Trace::new();
    eprintln!(
        "Tap the selected Naga button once now. Observing report ID {report_id} for up to eight seconds."
    );
    loop {
        let now = monotonic_time_us()?;
        if now.saturating_sub(started_us) >= WINDOW_US {
            return Err(io::Error::other(
                "No bounded sample window completed before the deadline",
            ));
        }
        if let Some(report) = stream.packet()? {
            if report[0] == report_id {
                trace.record(report)?;
            }
        } else if !trace.samples.is_empty() && trace.settled(now) {
            return Ok(Receipt {
                trace,
                report_id,
                started_us,
                finished_us: now,
            });
        } else {
            thread::sleep(Duration::from_millis(5));
        }
    }
}
