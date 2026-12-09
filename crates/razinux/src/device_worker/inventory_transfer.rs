use super::protocol::Reply;
use razinux_core::{ProfileId, inventory::HidEndpoint};
use razinux_service::inventory_codec::encode_inventory;
use std::time::{Duration, Instant};
pub(super) struct Snapshot {
    id: ProfileId,
    bytes: Vec<u8>,
    offset: usize,
    started: Instant,
}
impl Snapshot {
    pub fn new(endpoints: &[HidEndpoint], started: Instant) -> Result<Self, String> {
        let bytes = encode_inventory(endpoints).map_err(|e| e.to_string())?;
        Ok(Self {
            id: ProfileId::new_v4(),
            bytes,
            offset: 0,
            started,
        })
    }
    pub fn identity(&self) -> (ProfileId, u32) {
        (self.id, self.bytes.len() as u32)
    }
    pub fn read(
        &mut self,
        id: ProfileId,
        offset: u32,
        now: Instant,
    ) -> Result<(Reply, bool), String> {
        if now.saturating_duration_since(self.started) >= Duration::from_secs(15) {
            return Err("Metadata snapshot expired".into());
        }
        if id != self.id || offset as usize != self.offset || self.offset >= self.bytes.len() {
            return Err("Invalid metadata snapshot identity or offset".into());
        }
        let end = (self.offset + 512).min(self.bytes.len());
        let bytes = self.bytes[self.offset..end].to_vec();
        self.offset = end;
        let done = self.offset == self.bytes.len();
        Ok((
            Reply::InventoryChunk {
                snapshot: self.id,
                offset,
                bytes,
                finished: done,
            },
            done,
        ))
    }
}
