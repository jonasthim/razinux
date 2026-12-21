//! Bounded extraction helpers for locally supplied, digest-pinned audio driver archives.
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceImportError {
    UnsupportedSource,
    UnsupportedBlackSharkSource,
    InvalidStage(&'static str),
}

impl std::fmt::Display for ReferenceImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedSource => {
                formatter.write_str("Unverified Leviathan driver or speaker configuration")
            }
            Self::UnsupportedBlackSharkSource => {
                formatter.write_str("Unverified BlackShark driver or headphone configuration")
            }
            Self::InvalidStage(stage) => {
                write!(formatter, "Invalid audio reference archive at {stage}")
            }
        }
    }
}

impl std::error::Error for ReferenceImportError {}

#[derive(Clone, Copy)]
pub(super) struct Pin {
    pub(super) size: usize,
    sha256: &'static str,
}

impl Pin {
    pub(super) const fn new(size: usize, sha256: &'static str) -> Self {
        Self { size, sha256 }
    }

    pub(super) fn matches(self, data: &[u8]) -> bool {
        data.len() == self.size && format!("{:x}", Sha256::digest(data)) == self.sha256
    }

    pub(super) fn range<'a>(
        self,
        data: &'a [u8],
        offset: usize,
        stage: &'static str,
    ) -> Result<&'a [u8], ReferenceImportError> {
        let end = offset
            .checked_add(self.size)
            .ok_or(ReferenceImportError::InvalidStage(stage))?;
        let bytes = data
            .get(offset..end)
            .filter(|bytes| self.matches(bytes))
            .ok_or(ReferenceImportError::InvalidStage(stage))?;
        Ok(bytes)
    }

    pub(super) fn read(
        self,
        reader: impl Read,
        stage: &'static str,
    ) -> Result<Vec<u8>, ReferenceImportError> {
        let mut bytes = Vec::with_capacity(self.size);
        reader
            .take(self.size as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| ReferenceImportError::InvalidStage(stage))?;
        if !self.matches(&bytes) {
            return Err(ReferenceImportError::InvalidStage(stage));
        }
        Ok(bytes)
    }
}

pub(super) fn cabinet_member(
    bytes: &[u8],
    name: &str,
    pin: Pin,
    stage: &'static str,
) -> Result<Vec<u8>, ReferenceImportError> {
    let mut cabinet = cab::Cabinet::new(Cursor::new(bytes))
        .map_err(|_| ReferenceImportError::InvalidStage(stage))?;
    let reader = cabinet
        .read_file(name)
        .map_err(|_| ReferenceImportError::InvalidStage(stage))?;
    pin.read(reader, stage)
}

pub(super) fn zip_member(
    bytes: &[u8],
    name: &str,
    pin: Pin,
    stage: &'static str,
) -> Result<Vec<u8>, ReferenceImportError> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| ReferenceImportError::InvalidStage(stage))?;
    let reader = archive
        .by_name(name)
        .map_err(|_| ReferenceImportError::InvalidStage(stage))?;
    pin.read(reader, stage)
}
