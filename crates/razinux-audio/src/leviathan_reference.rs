//! Extract the measured speaker EQ table from an exact, locally supplied Razer installer.
//!
//! The two source layouts are pinned by complete archive hashes. No executable is
//! loaded or run, and no vendor configuration is bundled in Razinux.
use crate::LeviathanEqConfig;
use base64::{Engine, engine::general_purpose::STANDARD};
use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read};

pub const LEVIATHAN_REFERENCE_SOURCE_LIMIT: usize = 66_242_704;
pub(super) const EMBEDDED_CONFIGURATION_BYTES: usize = 76_594;
pub(super) const EMBEDDED_CONFIGURATION_SHA256: &str =
    "cc96fd9f2574f195c69dc57b01f6da5fe9c15decf1fb1e89351cd3b923c4a129";
const ENCODED_CONFIGURATION_BYTES: usize = 25_844;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceImportError {
    UnsupportedSource,
    InvalidStage(&'static str),
}

impl std::fmt::Display for ReferenceImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedSource => {
                formatter.write_str("Unverified Leviathan driver or speaker configuration")
            }
            Self::InvalidStage(stage) => {
                write!(formatter, "Invalid Leviathan reference archive at {stage}")
            }
        }
    }
}

impl std::error::Error for ReferenceImportError {}

#[derive(Clone, Copy)]
struct Pin {
    size: usize,
    sha256: &'static str,
}

impl Pin {
    const fn new(size: usize, sha256: &'static str) -> Self {
        Self { size, sha256 }
    }

    fn matches(self, data: &[u8]) -> bool {
        data.len() == self.size && format!("{:x}", Sha256::digest(data)) == self.sha256
    }

    fn range<'a>(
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

    fn read(self, reader: impl Read, stage: &'static str) -> Result<Vec<u8>, ReferenceImportError> {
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

struct InstallerLayout {
    installer: Pin,
    embedded_offset: usize,
    embedded_installer: Pin,
    cabinet_offset: usize,
    cabinet: Pin,
    msi_cabinet: Pin,
    package_zip: Pin,
    driver_zip: Pin,
    utility: Pin,
    configuration_offset: usize,
}

// Both product-specific installers contain a Win32 Burn bundle in a managed
// resource, then the pinned MSI payload cabinet and two ZIP archive layers.
const PRODUCTS: [InstallerLayout; 2] = [
    InstallerLayout {
        installer: Pin::new(
            45_648_072,
            "3a40398c6e6960d8af5ace4f44d356e3fd7b5350367a991dd52a3354b727e63d",
        ),
        embedded_offset: 2_460,
        embedded_installer: Pin::new(
            45_518_656,
            "5ce6213921dfa9daf3cf518e8c63d7cdcd70782d9cbe794b0ef55be248cfbaa5",
        ),
        cabinet_offset: 1_023_184,
        cabinet: Pin::new(
            44_480_978,
            "416fa23306dd5a8df652e45bc3306b43d53b5c12b2f48bb2c21746d2d9bb410c",
        ),
        msi_cabinet: Pin::new(
            39_975_692,
            "7aa0ab17f47f1e8a6e33dfc8c4bd50061835c8ba647332cbc5e9e768e72adf98",
        ),
        package_zip: Pin::new(
            39_960_154,
            "fd6ef326e248ce9811361ab4ae2d90aa9eef0fde3bd3756db77bba665743da5f",
        ),
        driver_zip: Pin::new(
            40_122_585,
            "bf21f334731dd85c0be137f2b073618afb360bfcfaf35acba09aafd363a5c883",
        ),
        utility: Pin::new(
            11_347_776,
            "22e51530086b00521ade5474df0297808a07e798cb137d0c7d0e8ef4cf7616d4",
        ),
        configuration_offset: 5_375_955,
    },
    InstallerLayout {
        installer: Pin::new(
            66_242_704,
            "89c8990c8ffd10b0202f25be472284b6041a0572195266b37e10d7117181398e",
        ),
        embedded_offset: 2_530,
        embedded_installer: Pin::new(
            66_125_024,
            "75e59f923ee447d37263b9276eab03b4033747e4a3d0bf5e977d74c7c44e11a1",
        ),
        cabinet_offset: 1_023_176,
        cabinet: Pin::new(
            65_087_366,
            "87ea0dd02dd810abaaa72a44d01cc89504c1ee4ed6bfbd255c37237b1f16f99e",
        ),
        msi_cabinet: Pin::new(
            60_574_412,
            "198e861f1e241a23c7f85fb36c7b25958dfc25f28c70ef17fd7635795a9e832b",
        ),
        package_zip: Pin::new(
            60_549_445,
            "1925543f2a943f6af2772157354a89cea3655c0c7c5d221e6110f11f16631d4e",
        ),
        driver_zip: Pin::new(
            60_707_891,
            "bd08a1ea21968b4f5380130a8f05eeb654d42304d88aae1814b67d763248a779",
        ),
        utility: Pin::new(
            12_561_768,
            "ae70a5080a508b0784773b06018680abf30a065235c70ca040887de9cfdc62aa",
        ),
        configuration_offset: 6_115_446,
    },
];

fn cabinet_member(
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

fn zip_member(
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

impl InstallerLayout {
    fn extract_utility(&self, input: &[u8]) -> Result<Vec<u8>, ReferenceImportError> {
        let embedded = self.embedded_installer.range(
            input,
            self.embedded_offset,
            "managed installer resource",
        )?;
        let cabinet = self
            .cabinet
            .range(embedded, self.cabinet_offset, "Burn payload cabinet")?;
        let payload = cabinet_member(cabinet, "a1", self.msi_cabinet, "MSI payload cabinet")?;
        let package = cabinet_member(&payload, "packageZip", self.package_zip, "package ZIP")?;
        let driver = zip_member(&package, "driver.zip", self.driver_zip, "driver ZIP")?;
        zip_member(
            &driver,
            r"THXRTComp\THXRTSCU\spatial-config-util.exe",
            self.utility,
            "configuration utility",
        )
    }

    fn extract_configuration(&self, utility: &[u8]) -> Result<Vec<u8>, ReferenceImportError> {
        let encoded = utility
            .get(self.configuration_offset..self.configuration_offset + ENCODED_CONFIGURATION_BYTES)
            .ok_or(ReferenceImportError::InvalidStage("embedded speaker table"))?;
        let base64: Vec<u8> = encoded
            .iter()
            .copied()
            .filter(|byte| !byte.is_ascii_whitespace())
            .collect();
        let compressed = STANDARD
            .decode(base64)
            .map_err(|_| ReferenceImportError::InvalidStage("embedded speaker table"))?;
        let configuration = Pin::new(EMBEDDED_CONFIGURATION_BYTES, EMBEDDED_CONFIGURATION_SHA256)
            .read(
            GzDecoder::new(compressed.as_slice()),
            "speaker configuration",
        )?;
        LeviathanEqConfig::from_reference_json(&configuration)
            .map_err(|_| ReferenceImportError::InvalidStage("speaker equaliser"))?;
        Ok(configuration)
    }
}

/// Import either pinned official driver installer, either pinned configuration
/// utility, or an already verified local JSON configuration. The returned data
/// is intended for local use by the playback processor.
pub fn import_leviathan_reference(bytes: &[u8]) -> Result<Vec<u8>, ReferenceImportError> {
    if LeviathanEqConfig::from_reference_json(bytes).is_ok() {
        return Ok(bytes.to_vec());
    }
    for product in PRODUCTS {
        if product.utility.matches(bytes) {
            return product.extract_configuration(bytes);
        }
        if product.installer.matches(bytes) {
            return product.extract_configuration(&product.extract_utility(bytes)?);
        }
    }
    Err(ReferenceImportError::UnsupportedSource)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unverified_driver_and_truncated_resource() {
        assert_eq!(
            import_leviathan_reference(b"unverified source"),
            Err(ReferenceImportError::UnsupportedSource)
        );
        let pin = Pin::new(8, "wrong hash");
        assert!(pin.range(b"short", 1, "test resource").is_err());
        assert!(pin.read(Cursor::new([0; 9]), "test resource").is_err());
    }
}
