//! Offline import of the exact measured BlackShark V2 Pro driver configuration.
use crate::{
    BlackSharkEqConfig,
    equalizer::CONFIGURATION_BYTES,
    reference_archive::{Pin, ReferenceImportError, cabinet_member, zip_member},
};
use lzma_rust2::LzmaReader;

pub const BLACKSHARK_REFERENCE_SOURCE_LIMIT: usize = 41_619_992;
const CONFIGURATION: Pin = Pin::new(
    CONFIGURATION_BYTES,
    "dca31bfc186acef508fd1776eafb596dcbed8c33ea80f76f8711ec6fa69730e6",
);

struct InstallerLayout {
    installer: Pin,
    member_offset: usize,
    member: Pin,
    inner: Pin,
    cabinet_offset: usize,
    cabinet: Pin,
    msi_cabinet: Pin,
    package_zip: Pin,
    driver_zip: Pin,
}

// The pinned NSIS members use raw LZMA1 with a 5-byte property header. Both
// decompress to Win32 Burn bundles with the observed attached cabinet layout.
const PRODUCTS: [InstallerLayout; 2] = [
    InstallerLayout {
        installer: Pin::new(
            41_619_992,
            "d886eef784e9118e7718ad2ea4f621c416178b7ea64cbbe975896a644f3cf446",
        ),
        member_offset: 254_354,
        member: Pin::new(
            41_355_358,
            "d8f96087416e3665a735daea4ae72d6721d30776348d48cf4c72e273fc491a50",
        ),
        inner: Pin::new(
            41_459_704,
            "01eb16b55a1c8cb55fd58dd8bf56e26762ec5af74d5a933dfbe3eefa1f47262b",
        ),
        cabinet_offset: 1_023_120,
        cabinet: Pin::new(
            40_422_112,
            "1eb2bbdf9331c74e6c5cd776e8241554d99511a059e067da60e9174d0f24248c",
        ),
        msi_cabinet: Pin::new(
            39_928_646,
            "32723a1ba7dba040058769dc45b8a7e14464f44476a81630298e9217e4eb3a9c",
        ),
        package_zip: Pin::new(
            39_913_204,
            "67d05b3253de117f3ad05b6900467f2911ef4f21a9ae4c18d54864ac91673587",
        ),
        driver_zip: Pin::new(
            40_091_942,
            "96bf5b4161163951a306a528429b5b7556eb02ca4412348f6523b27ebe71db9f",
        ),
    },
    InstallerLayout {
        installer: Pin::new(
            41_618_480,
            "8fb66381e7548f5c6dcdea16adb7289e8c368354f03b4074e83e8fc2f3b37d07",
        ),
        member_offset: 254_359,
        member: Pin::new(
            41_353_841,
            "11fde8e61228700b05ff9e29ba1fe7e9a0dcc396fa2a9e60b9557fa35898ff02",
        ),
        inner: Pin::new(
            41_459_880,
            "2f6362577a36e0997e5d7179e9b4830bc6b443d9854e8f8c2fe90e67cf6c3f02",
        ),
        cabinet_offset: 1_023_152,
        cabinet: Pin::new(
            40_422_250,
            "5ff8aab759c2cb773b9a5521591d42ef9e4eb6eaae25cf9d87f6de32784728bb",
        ),
        msi_cabinet: Pin::new(
            39_927_720,
            "c3f5cd983d26259992838a2ff0792026bad3464a1660a5902cf87a84ac1bb6fa",
        ),
        package_zip: Pin::new(
            39_912_373,
            "94e34fe6a4e299c7a65ab689c41a26f38c92298471bec6b0e5a2c353124b10ff",
        ),
        driver_zip: Pin::new(
            40_091_672,
            "613039669f80b4f92c99a519dfe4709812da4fef7155f8c473c35136cdede48a",
        ),
    },
];

impl InstallerLayout {
    fn extract_configuration(&self, input: &[u8]) -> Result<Vec<u8>, ReferenceImportError> {
        let member = self
            .member
            .range(input, self.member_offset, "NSIS compressed member")?;
        let compressed = member
            .strip_prefix(&[0x5d, 0, 0, 0x80, 0])
            .ok_or(ReferenceImportError::InvalidStage("NSIS LZMA properties"))?;
        let decoder =
            LzmaReader::new_with_props(compressed, self.inner.size as u64, 0x5d, 8_388_608, None)
                .map_err(|_| ReferenceImportError::InvalidStage("NSIS LZMA member"))?;
        let inner = self.inner.read(decoder, "NSIS Burn installer")?;
        let cabinet = self
            .cabinet
            .range(&inner, self.cabinet_offset, "Burn payload cabinet")?;
        let payload = cabinet_member(cabinet, "a1", self.msi_cabinet, "MSI payload cabinet")?;
        let package = cabinet_member(&payload, "packageZip", self.package_zip, "package ZIP")?;
        let driver = zip_member(&package, "driver.zip", self.driver_zip, "driver ZIP")?;
        let configuration = zip_member(
            &driver,
            r"THXRTComp\THXRTSCU\thx_spatial.conf.json",
            CONFIGURATION,
            "headphone configuration",
        )?;
        BlackSharkEqConfig::from_reference_json(&configuration)
            .map_err(|_| ReferenceImportError::InvalidStage("headphone equaliser"))?;
        Ok(configuration)
    }
}

/// Import either exact official driver installer or the verified local JSON.
/// The vendor executable is never loaded and the output stays local.
pub fn import_blackshark_reference(bytes: &[u8]) -> Result<Vec<u8>, ReferenceImportError> {
    if BlackSharkEqConfig::from_reference_json(bytes).is_ok() {
        return Ok(bytes.to_vec());
    }
    for product in PRODUCTS {
        if product.installer.matches(bytes) {
            return product.extract_configuration(bytes);
        }
    }
    Err(ReferenceImportError::UnsupportedBlackSharkSource)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unverified_driver_or_configuration() {
        assert_eq!(
            import_blackshark_reference(b"unverified source"),
            Err(ReferenceImportError::UnsupportedBlackSharkSource)
        );
    }

    #[test]
    #[ignore = "requires the locally acquired pinned official installers"]
    fn extracts_both_reference_installers() {
        let paths = [
            "RAZINUX_BLACKSHARK_2020_INSTALLER",
            "RAZINUX_BLACKSHARK_2023_INSTALLER",
        ];
        let mut configurations = Vec::new();
        for path in paths {
            let mut source = std::fs::read(std::env::var_os(path).expect(path)).unwrap();
            let imported = import_blackshark_reference(&source).unwrap();
            assert_eq!(import_blackshark_reference(&imported).unwrap(), imported);
            let table = BlackSharkEqConfig::from_reference_json(&imported).unwrap();
            assert!(
                table
                    .prepare([0.0; crate::GAINS], crate::SAMPLE_RATE)
                    .is_ok()
            );
            configurations.push(imported);
            source[0] ^= 1;
            assert_eq!(
                import_blackshark_reference(&source),
                Err(ReferenceImportError::UnsupportedBlackSharkSource)
            );
        }
        assert_eq!(configurations[0], configurations[1]);
    }
}
