//! Bounded Linux metadata observations, never input events or access admission.
use crate::input_capture::InputIdentity;
use serde::{Deserialize, Serialize};
use std::{
    fs::Metadata,
    io,
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::Path,
};
mod native;
pub use native::discover_input_sources;
pub const MAX_SOURCES: usize = 256;
pub const MAX_SCANNED_ENTRIES: usize = 1024;
pub const MAX_FIELD: usize = 256;
pub const MAX_PATH: usize = 512;

/// A transient filesystem observation, not unique or stable physical identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputNodeStamp {
    pub filesystem: u64,
    pub inode: u64,
    pub device: u64,
}
impl InputNodeStamp {
    pub fn from_metadata(metadata: &Metadata) -> Self {
        Self {
            filesystem: metadata.dev(),
            inode: metadata.ino(),
            device: metadata.rdev(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputSelection {
    pub path: Vec<u8>,
    pub identity: InputIdentity,
    pub node: InputNodeStamp,
}
impl InputSelection {
    pub fn new(path: &Path, identity: InputIdentity, node: InputNodeStamp) -> io::Result<Self> {
        let selection = Self {
            path: path.as_os_str().as_bytes().to_vec(),
            identity,
            node,
        };
        selection.validate()?;
        Ok(selection)
    }
    pub fn validate(&self) -> io::Result<()> {
        if self.path.is_empty()
            || self.path.len() > MAX_PATH
            || self.path[0] != b'/'
            || self.path.contains(&0)
        {
            return Err(invalid(
                "Expected an absolute input byte path of at most 512 bytes without NUL",
            ));
        }
        Ok(())
    }
}
/// Raw high-word-first kernel text, with only its one framing LF removed.
/// No scan-code translation, capability mapping or permission inference occurs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawInputCapabilities {
    pub ev: Option<Vec<u8>>,
    pub key: Option<Vec<u8>>,
    pub rel: Option<Vec<u8>>,
    pub abs: Option<Vec<u8>>,
    pub msc: Option<Vec<u8>>,
    pub led: Option<Vec<u8>>,
    pub snd: Option<Vec<u8>>,
    pub ff: Option<Vec<u8>>,
    pub sw: Option<Vec<u8>>,
}
fn valid_mask(bytes: &[u8]) -> bool {
    !bytes.is_empty()
        && bytes.len() <= MAX_FIELD
        && bytes.iter().all(|b| b.is_ascii_hexdigit() || *b == b' ')
        && bytes.iter().any(u8::is_ascii_hexdigit)
        && bytes.split(|b| *b == b' ').all(|word| word.len() <= 16)
}
impl RawInputCapabilities {
    fn validate(&self) -> io::Result<()> {
        for field in [
            &self.ev, &self.key, &self.rel, &self.abs, &self.msc, &self.led, &self.snd, &self.ff,
            &self.sw,
        ] {
            if field.as_ref().is_some_and(|bytes| !valid_mask(bytes)) {
                return Err(invalid("Invalid bounded raw input capability mask"));
            }
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputSource {
    pub selection: InputSelection,
    pub name: Option<Vec<u8>>,
    pub phys: Option<Vec<u8>>,
    pub capabilities: RawInputCapabilities,
}
impl InputSource {
    pub fn validate(&self) -> io::Result<()> {
        self.selection.validate()?;
        if [&self.name, &self.phys]
            .iter()
            .any(|field| field.as_ref().is_some_and(|bytes| bytes.len() > MAX_FIELD))
        {
            return Err(invalid("Input metadata field exceeds its bound"));
        }
        self.capabilities.validate()
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputInventory {
    pub sources: Vec<InputSource>,
    pub unavailable_entries: u32,
}
impl InputInventory {
    pub fn validate(&self) -> io::Result<()> {
        if self.sources.len() > MAX_SOURCES
            || self.unavailable_entries as usize > MAX_SCANNED_ENTRIES
            || self.sources.len() + self.unavailable_entries as usize > MAX_SCANNED_ENTRIES
        {
            return Err(invalid("Input catalogue exceeds its source/scan bound"));
        }
        for source in &self.sources {
            source.validate()?;
        }
        if self
            .sources
            .windows(2)
            .any(|p| p[0].selection.path >= p[1].selection.path)
        {
            return Err(invalid("Input source paths must be distinct and ordered"));
        }
        Ok(())
    }
}
fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
#[cfg(test)]
mod tests;
