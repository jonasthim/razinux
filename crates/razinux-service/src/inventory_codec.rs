//! Bounded ephemeral inventory documents, separate from workspace storage.
use razinux_core::inventory::{HidEndpoint, validate_endpoints};
use serde::{Deserialize, Serialize};
use std::io::{self, Write};
pub const MAX_DOCUMENT: usize = 16 * 1024 * 1024;
const FORMAT: &str = "razinux.hid-inventory";
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document<T> {
    format: String,
    version: u16,
    endpoints: T,
}
pub fn encode_inventory(endpoints: &[HidEndpoint]) -> io::Result<Vec<u8>> {
    validate_endpoints(endpoints).map_err(invalid)?;
    struct Bounded(Vec<u8>);
    impl Write for Bounded {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if bytes.len() > MAX_DOCUMENT - self.0.len() {
                return Err(invalid("Inventory document exceeds limit"));
            }
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut output = Bounded(Vec::new());
    serde_json::to_writer(
        &mut output,
        &Document {
            format: FORMAT.to_owned(),
            version: 2,
            endpoints,
        },
    )
    .map_err(invalid)?;
    Ok(output.0)
}
pub fn decode_inventory(bytes: &[u8]) -> io::Result<Vec<HidEndpoint>> {
    if bytes.len() > MAX_DOCUMENT {
        return Err(invalid("Inventory document exceeds limit"));
    }
    let document: Document<Vec<HidEndpoint>> = serde_json::from_slice(bytes).map_err(invalid)?;
    if document.format != FORMAT || document.version != 2 {
        return Err(invalid("Unsupported inventory document"));
    }
    validate_endpoints(&document.endpoints).map_err(invalid)?;
    Ok(document.endpoints)
}
fn invalid(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}
