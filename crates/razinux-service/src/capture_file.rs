//! Versioned local capture exports. No device access or upload.
use razinux_core::capture::CaptureDocument;
use serde::Serialize;
#[derive(Serialize)]
struct Envelope<'a> {
    format: &'static str,
    version: u16,
    data: &'a CaptureDocument,
}
pub fn encode(document: &CaptureDocument) -> Result<Vec<u8>, String> {
    document.validate().map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec(&Envelope {
        format: "razinux-capture",
        version: 1,
        data: document,
    })
    .map_err(|e| e.to_string())?;
    if bytes.len() > crate::workspace_repository::MAX_DOCUMENT {
        return Err("Capture document exceeds the size limit".into());
    }
    Ok(bytes)
}
