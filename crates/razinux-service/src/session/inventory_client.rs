use super::Client;
use razinux_core::{inventory::InventoryView, ipc::*};
use std::{
    io,
    time::{Duration, Instant},
};
impl Client {
    pub fn load_inventory(&mut self) -> io::Result<InventoryView> {
        let started = Instant::now();
        let until = started + Duration::from_secs(10);
        let (transfer, mut status) =
            match self.request_before(RequestBody::InventoryBeginRead {}, until)? {
                ResponseBody::InventoryReadStarted { transfer, status }
                    if !transfer.is_nil() && status.validate().is_ok() =>
                {
                    (transfer, status)
                }
                _ => return self.reject("Invalid inventory snapshot header"),
            };
        let mut endpoints = Vec::with_capacity(status.endpoints as usize);
        for expected in 0..status.endpoints {
            match self.request_before(
                RequestBody::InventoryRead {
                    transfer,
                    offset: expected,
                },
                until,
            )? {
                ResponseBody::InventoryEntry {
                    transfer: id,
                    offset,
                    entry,
                } if id == transfer
                    && offset == expected
                    && razinux_core::inventory::validate_endpoints(std::slice::from_ref(
                        &entry,
                    ))
                    .is_ok() =>
                {
                    endpoints.push(entry)
                }
                _ => return self.reject("Invalid inventory snapshot entry"),
            }
        }
        if let Some(age) = status.observed_ago_ms.as_mut() {
            *age = age.saturating_add(started.elapsed().as_millis().min(u64::MAX as u128) as u64);
        }
        let view = InventoryView { status, endpoints };
        if view.validate().is_err()
            || crate::inventory_codec::encode_inventory(&view.endpoints).is_err()
        {
            return self.reject("Invalid complete inventory snapshot");
        }
        if Instant::now() >= until {
            return self
                .reject_with_kind(io::ErrorKind::TimedOut, "Inventory read deadline expired");
        }
        Ok(view)
    }
    pub fn refresh_inventory(&mut self) -> io::Result<()> {
        match self.request_before(
            RequestBody::InventoryRefresh {},
            Instant::now() + super::FRAME_TIMEOUT,
        )? {
            ResponseBody::InventoryRefreshQueued {} => Ok(()),
            _ => self.reject("Unexpected inventory refresh acknowledgement"),
        }
    }
}
