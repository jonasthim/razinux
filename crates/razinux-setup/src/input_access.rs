//! Installer-scoped input-event activation; sysfs metadata only, never streams.
use nix::{
    fcntl::{OFlag, open},
    sys::stat::Mode,
};
use std::{
    ffi::{OsStr, OsString},
    fs::{self, File, Metadata},
    io::{self, Read},
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::{Path, PathBuf},
};
const MAX_ENTRIES: usize = 1024;
#[derive(Debug, PartialEq, Eq)]
struct Stamp {
    device: u64,
    inode: u64,
    changed: i64,
    changed_ns: i64,
}
impl From<&Metadata> for Stamp {
    fn from(m: &Metadata) -> Self {
        Self {
            device: m.dev(),
            inode: m.ino(),
            changed: m.ctime(),
            changed_ns: m.ctime_nsec(),
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Target {
    class: PathBuf,
    name: OsString,
    event: PathBuf,
    parent: PathBuf,
    vendor: u16,
    class_stamp: Stamp,
    event_stamp: Stamp,
    parent_stamp: Stamp,
    device_stamp: Stamp,
    vendor_stamp: Stamp,
}
fn invalid(message: &str) -> io::Error {
    io::Error::other(message)
}
fn numbered(name: &OsStr, prefix: &[u8]) -> bool {
    name.as_bytes()
        .strip_prefix(prefix)
        .is_some_and(|s| !s.is_empty() && s.iter().all(u8::is_ascii_digit))
}
fn directory(path: &Path) -> io::Result<Metadata> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir() {
        return Err(invalid(
            "Input metadata directory is missing or substituted",
        ));
    }
    Ok(metadata)
}
fn vendor(parent: &Path) -> io::Result<(u16, Stamp)> {
    directory(&parent.join("id"))?;
    let fd = open(
        &parent.join("id/vendor"),
        OFlag::O_RDONLY | OFlag::O_CLOEXEC | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK,
        Mode::empty(),
    )?;
    let file = File::from(fd);
    let before = file.metadata()?;
    if !before.is_file() {
        return Err(invalid(
            "Input vendor metadata is not a regular sysfs attribute",
        ));
    }
    let before = Stamp::from(&before);
    let mut bytes = Vec::new();
    (&file).take(6).read_to_end(&mut bytes)?;
    if Stamp::from(&file.metadata()?) != before {
        return Err(invalid("Input vendor metadata changed during observation"));
    }
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    if bytes.len() != 4 || !bytes.iter().all(u8::is_ascii_hexdigit) {
        return Err(invalid(
            "Input vendor metadata must contain exactly four hexadecimal digits",
        ));
    }
    let value = u16::from_str_radix(
        std::str::from_utf8(&bytes).map_err(|_| invalid("Input vendor encoding"))?,
        16,
    )
    .map_err(|_| invalid("Input vendor encoding"))?;
    Ok((value, before))
}
fn observe(class: &Path, devices: &Path) -> io::Result<Target> {
    let name = class
        .file_name()
        .ok_or_else(|| invalid("Input event name missing"))?;
    if !numbered(name, b"event") {
        return Err(invalid("Invalid input event sysname"));
    }
    let link = fs::symlink_metadata(class)?;
    if !link.file_type().is_symlink() {
        return Err(invalid("Input class entry must be a kernel symlink"));
    }
    let class_stamp = Stamp::from(&link);
    let event = class.canonicalize()?;
    if !event.starts_with(devices) || event.file_name() != Some(name) {
        return Err(invalid(
            "Input event escaped its observed devices tree or changed sysname",
        ));
    }
    let event_stamp = Stamp::from(&directory(&event)?);
    let parent = event
        .parent()
        .ok_or_else(|| invalid("Input event parent missing"))?;
    if !parent.file_name().is_some_and(|n| numbered(n, b"input"))
        || parent.parent().and_then(Path::file_name) != Some(OsStr::new("input"))
    {
        return Err(invalid(
            "Input event does not have the observed input/inputN parent shape",
        ));
    }
    let parent_stamp = Stamp::from(&directory(parent)?);
    let device = event.join("device");
    let device_meta = fs::symlink_metadata(&device)?;
    if !device_meta.file_type().is_symlink() || device.canonicalize()?.as_path() != parent {
        return Err(invalid(
            "Input event device link does not identify its input parent",
        ));
    }
    let (vendor, vendor_stamp) = vendor(parent)?;
    if Stamp::from(&fs::symlink_metadata(class)?) != class_stamp || class.canonicalize()? != event {
        return Err(invalid("Input class target changed during observation"));
    }
    Ok(Target {
        class: class.to_owned(),
        name: name.to_owned(),
        event: event.clone(),
        parent: parent.to_owned(),
        vendor,
        class_stamp,
        event_stamp,
        parent_stamp,
        device_stamp: Stamp::from(&device_meta),
        vendor_stamp,
    })
}
fn targets(class: &Path, devices: &Path) -> io::Result<Vec<Target>> {
    let devices = devices.canonicalize()?;
    let mut targets = Vec::new();
    for (count, entry) in fs::read_dir(class)?.enumerate() {
        if count >= MAX_ENTRIES {
            return Err(invalid(
                "Input class metadata exceeds its enumeration bound",
            ));
        }
        let entry = entry?;
        let name = entry.file_name();
        if !name.as_bytes().starts_with(b"event") {
            continue;
        }
        let target = observe(&entry.path(), &devices)?;
        if target.vendor == 0x1532 {
            targets.push(target);
        }
    }
    targets.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(targets)
}
pub(super) fn refresh(
    class_root: &Path,
    devices_root: &Path,
    run: &mut impl FnMut(&[OsString]) -> io::Result<()>,
) -> io::Result<()> {
    let devices = devices_root.canonicalize()?;
    let selected = targets(class_root, &devices)?;
    for target in selected {
        if observe(&target.class, &devices)? != target {
            return Err(invalid(
                "Input metadata changed before access refresh; retry installer setup",
            ));
        }
        let mut sysname = OsString::from("--sysname-match=");
        sysname.push(&target.name);
        run(&[
            "trigger".into(),
            "--action=change".into(),
            "--subsystem-match=input".into(),
            sysname,
            target.event.into_os_string(),
        ])?;
    }
    Ok(())
}
#[cfg(test)]
mod tests;
