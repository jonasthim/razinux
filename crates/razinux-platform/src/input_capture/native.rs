use super::{InputIdentity, RawSample, Source};
use crate::input_output::LinuxKeyCode;
use crate::input_sources::{InputNodeStamp, InputSelection};
use input_linux::{EvdevHandle, sys};
use std::{
    fs::{File, OpenOptions},
    io,
    os::fd::AsRawFd,
    os::unix::{
        ffi::OsStrExt,
        fs::{FileTypeExt, OpenOptionsExt},
    },
    path::Path,
};

pub(super) fn admit(uid: u32) -> io::Result<()> {
    if uid == 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Run the input worker as your ordinary desktop user",
        ));
    }
    Ok(())
}
pub(super) struct NativeSource {
    handle: EvdevHandle<File>,
}
impl NativeSource {
    pub(super) fn open(selection: &InputSelection) -> io::Result<Self> {
        let path = Path::new(std::ffi::OsStr::from_bytes(&selection.path));
        // Inspect the opened descriptor; a path check would race node replacement.
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(nix::libc::O_NONBLOCK | nix::libc::O_CLOEXEC | nix::libc::O_NOFOLLOW)
            .open(path)?;
        let metadata = file.metadata()?;
        if !metadata.file_type().is_char_device() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected a character input device",
            ));
        }
        if InputNodeStamp::from_metadata(&metadata) != selection.node {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Input node changed since selection; enumerate again",
            ));
        }
        let handle = EvdevHandle::new(file);
        let id = handle.device_id()?;
        let actual = InputIdentity {
            bus: id.bustype,
            vendor: id.vendor,
            product: id.product,
            version: id.version,
        };
        if actual != selection.identity {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Input device ID does not match the selected device",
            ));
        }
        handle.set_clock_id(nix::libc::CLOCK_MONOTONIC)?;
        Ok(Self { handle })
    }
    pub(super) fn key_state(&self) -> io::Result<Vec<LinuxKeyCode>> {
        // EVIOCGKEY flushes pending EV_KEY events on the queried evdev client.
        // Reopen our still-owned descriptor for an independent client, rather
        // than dup() (which would share the destructive queue) or reopening the
        // original pathname (which could now identify a replacement node).
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(nix::libc::O_NONBLOCK | nix::libc::O_CLOEXEC)
            .open(format!("/proc/self/fd/{}", self.handle.as_raw_fd()))?;
        let snapshot = EvdevHandle::new(file);
        let mut bits = [0u8; 0x300 / 8];
        snapshot.key_state(&mut bits)?;
        (1..=0x2ffu16)
            .filter(|code| bits[usize::from(*code) / 8] & (1 << (*code % 8)) != 0)
            .map(LinuxKeyCode::new)
            .collect::<io::Result<_>>()
    }
}
impl Source for NativeSource {
    fn read(&mut self, out: &mut [RawSample]) -> io::Result<usize> {
        let mut rows = [sys::input_event {
            time: sys::timeval {
                tv_sec: 0,
                tv_usec: 0,
            },
            type_: 0,
            code: 0,
            value: 0,
        }; super::READ_BATCH];
        let count = self.handle.read(&mut rows[..out.len()])?;
        for (target, row) in out.iter_mut().zip(&rows[..count]) {
            *target = RawSample {
                seconds: row.time.tv_sec,
                microseconds: row.time.tv_usec,
                event_type: row.type_,
                code: row.code,
                value: row.value,
            };
        }
        Ok(count)
    }
}
