use super::{
    client::{command, exchange},
    protocol::{Operation, Reply},
};
use razinux_core::inventory::HidEndpoint;
use razinux_service::{
    inventory_codec::{MAX_DOCUMENT, decode_inventory},
    isolated_worker::{ProcessWorker, WorkerPool},
};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
pub(crate) fn capture(pool: &WorkerPool, cancel: &AtomicBool) -> Result<Vec<HidEndpoint>, String> {
    let worker = pool
        .spawn("hid-metadata", command()?)
        .map_err(|e| e.to_string())?;
    from_worker(worker, cancel, Duration::from_secs(10))
}
pub(super) fn from_worker(
    mut worker: ProcessWorker,
    cancel: &AtomicBool,
    budget: Duration,
) -> Result<Vec<HidEndpoint>, String> {
    let until = Instant::now()
        .checked_add(budget)
        .ok_or("Invalid metadata capture deadline")?;
    let mut request = |operation: &Operation| {
        let left = until
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or("Metadata capture deadline expired")?;
        exchange(
            &mut worker,
            operation,
            left.min(Duration::from_secs(2)),
            cancel,
        )
    };
    match request(&Operation::Hello {})? {
        Reply::Hello {
            parent_pid,
            termination_guard: true,
        } if parent_pid == std::process::id() => {}
        _ => return Err("Metadata worker parent guard not confirmed".into()),
    }
    let (snapshot, length) = match request(&Operation::InventoryBegin {})? {
        Reply::InventoryStarted { snapshot, length }
            if !snapshot.is_nil() && length > 0 && length as usize <= MAX_DOCUMENT =>
        {
            (snapshot, length as usize)
        }
        _ => return Err("Invalid metadata snapshot header".into()),
    };
    let mut bytes = Vec::with_capacity(length);
    while bytes.len() < length {
        match request(&Operation::InventoryRead {
            snapshot,
            offset: bytes.len() as u32,
        })? {
            Reply::InventoryChunk {
                snapshot: returned,
                offset,
                bytes: chunk,
                finished,
            } if returned == snapshot
                && offset as usize == bytes.len()
                && !chunk.is_empty()
                && chunk.len() <= 512
                && chunk.len() <= length - bytes.len()
                && finished == (bytes.len() + chunk.len() == length) =>
            {
                bytes.extend_from_slice(&chunk);
            }
            _ => return Err("Invalid or incomplete metadata snapshot chunk".into()),
        }
    }
    let endpoints = decode_inventory(&bytes).map_err(|e| e.to_string())?;
    if cancel.load(Ordering::Acquire) {
        return Err("Metadata capture cancelled".into());
    }
    if Instant::now() >= until {
        return Err("Metadata capture deadline expired".into());
    }
    Ok(endpoints)
}
