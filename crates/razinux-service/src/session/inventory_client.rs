use super::Client;
use razinux_core::{inventory::InventoryView, ipc::*};
use std::{
    io,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
impl Client {
    pub fn load_inventory(&mut self) -> io::Result<InventoryView> {
        self.load_inventory_inner(None)
    }
    pub fn load_inventory_cancellable(&mut self, cancel: &AtomicBool) -> io::Result<InventoryView> {
        self.load_inventory_inner(Some(cancel))
    }
    fn check_inventory_cancel(&mut self, cancel: Option<&AtomicBool>) -> io::Result<()> {
        if cancel.is_some_and(|c| c.load(Ordering::Acquire)) {
            self.reject_with_kind(io::ErrorKind::ConnectionAborted, "Inventory read cancelled")
        } else {
            Ok(())
        }
    }
    fn load_inventory_inner(&mut self, cancel: Option<&AtomicBool>) -> io::Result<InventoryView> {
        self.check_inventory_cancel(cancel)?;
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
            self.check_inventory_cancel(cancel)?;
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
        self.check_inventory_cancel(cancel)?;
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
        self.check_inventory_cancel(cancel)?;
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
