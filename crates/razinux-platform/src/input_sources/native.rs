use super::{
    InputInventory, InputNodeStamp, InputSelection, InputSource, MAX_FIELD, MAX_SCANNED_ENTRIES,
    MAX_SOURCES, RawInputCapabilities, invalid, valid_mask,
};
use crate::input_capture::InputIdentity;
use std::{
    fs,
    io::{self, Read},
    os::unix::fs::FileTypeExt,
    path::Path,
};

pub(super) fn read_attribute(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take((MAX_FIELD + 2) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.last() != Some(&b'\n') {
        return Err(invalid("Input attribute has no complete framing LF"));
    }
    bytes.pop();
    if bytes.len() > MAX_FIELD {
        return Err(invalid("Input attribute exceeds its bound"));
    }
    Ok(bytes)
}
pub(super) fn read_id(path: &Path) -> io::Result<u16> {
    let bytes = read_attribute(path)?;
    if bytes.len() != 4 || !bytes.iter().all(u8::is_ascii_hexdigit) {
        return Err(invalid("Invalid kernel input ID"));
    }
    u16::from_str_radix(
        std::str::from_utf8(&bytes).map_err(|_| invalid("Invalid input ID text"))?,
        16,
    )
    .map_err(|_| invalid("Invalid kernel input ID"))
}
pub(super) fn read_dev(path: &Path) -> io::Result<(u64, u64)> {
    let bytes = read_attribute(path)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| invalid("Invalid input device number"))?;
    let (a, b) = text
        .split_once(':')
        .ok_or_else(|| invalid("Invalid input device number"))?;
    if a.is_empty()
        || b.is_empty()
        || !a.bytes().all(|b| b.is_ascii_digit())
        || !b.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(invalid("Invalid input device number"));
    }
    Ok((
        a.parse()
            .map_err(|_| invalid("Invalid input device major"))?,
        b.parse()
            .map_err(|_| invalid("Invalid input device minor"))?,
    ))
}
pub(super) fn read_capability(path: &Path) -> Option<Vec<u8>> {
    read_attribute(path).ok().filter(|bytes| valid_mask(bytes))
}
fn identity(root: &Path) -> io::Result<InputIdentity> {
    let root = root.join("device/id");
    Ok(InputIdentity {
        bus: read_id(&root.join("bustype"))?,
        vendor: read_id(&root.join("vendor"))?,
        product: read_id(&root.join("product"))?,
        version: read_id(&root.join("version"))?,
    })
}
fn observe_node(path: &Path) -> io::Result<InputNodeStamp> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.file_type().is_char_device() {
        return Err(invalid("Expected an unsymlinked character input node"));
    }
    Ok(InputNodeStamp::from_metadata(&metadata))
}
pub(super) fn read_source(sysfs: &Path, path: &Path) -> io::Result<InputSource> {
    let before = observe_node(path)?;
    let dev = read_dev(&sysfs.join("dev"))?;
    if dev
        != (
            nix::sys::stat::major(before.device),
            nix::sys::stat::minor(before.device),
        )
    {
        return Err(invalid("Input sysfs/node device numbers differ"));
    }
    let id = identity(sysfs)?;
    let masks = sysfs.join("device/capabilities");
    let source = InputSource {
        selection: InputSelection::new(path, id, before)?,
        name: read_attribute(&sysfs.join("device/name")).ok(),
        phys: read_attribute(&sysfs.join("device/phys")).ok(),
        capabilities: RawInputCapabilities {
            ev: read_capability(&masks.join("ev")),
            key: read_capability(&masks.join("key")),
            rel: read_capability(&masks.join("rel")),
            abs: read_capability(&masks.join("abs")),
            msc: read_capability(&masks.join("msc")),
            led: read_capability(&masks.join("led")),
            snd: read_capability(&masks.join("snd")),
            ff: read_capability(&masks.join("ff")),
            sw: read_capability(&masks.join("sw")),
        },
    };
    if observe_node(path)? != before
        || identity(sysfs)? != id
        || read_dev(&sysfs.join("dev"))? != dev
    {
        return Err(invalid("Input source changed during enumeration"));
    }
    source.validate()?;
    Ok(source)
}
/// Read fixed-format sysfs metadata and lstat only. Call from an isolated
/// worker: even bounded sysfs reads can block inside a driver callback.
/// Individual unavailable entries are counted; a root/limit error fails the
/// whole observation. This snapshot is not atomic or access admission.
pub fn discover_input_sources(sysfs: &Path, nodes: &Path) -> io::Result<InputInventory> {
    collect(sysfs, nodes, read_source)
}
pub(super) fn collect(
    sysfs: &Path,
    nodes: &Path,
    mut observe: impl FnMut(&Path, &Path) -> io::Result<InputSource>,
) -> io::Result<InputInventory> {
    if !sysfs.is_absolute() || !nodes.is_absolute() {
        return Err(invalid("Input metadata roots must be absolute"));
    }
    let mut result = InputInventory::default();
    for (count, entry) in fs::read_dir(sysfs)?.enumerate() {
        if count >= MAX_SCANNED_ENTRIES {
            return Err(invalid("Input directory scan exceeds its bound"));
        }
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                result.unavailable_entries += 1;
                continue;
            }
        };
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some(number) = name.strip_prefix("event") else {
            continue;
        };
        if number.is_empty()
            || (number.len() > 1 && number.starts_with('0'))
            || !number.bytes().all(|b| b.is_ascii_digit())
            || number.parse::<u32>().is_err()
        {
            continue;
        }
        match observe(&entry.path(), &nodes.join(name)) {
            Ok(source) => {
                if result.sources.len() == MAX_SOURCES {
                    return Err(invalid("Input source count exceeds its bound"));
                }
                result.sources.push(source);
            }
            Err(_) => result.unavailable_entries += 1,
        }
    }
    result
        .sources
        .sort_unstable_by(|a, b| a.selection.path.cmp(&b.selection.path));
    result.validate()?;
    Ok(result)
}
