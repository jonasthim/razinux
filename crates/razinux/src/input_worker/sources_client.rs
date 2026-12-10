use super::{
    client::{check, deadline},
    protocol::*,
    sources_codec::{MAX_CATALOG_BYTES, SOURCE_CHUNK, decode_inventory},
};
use razinux_platform::input_sources::InputInventory;
use razinux_service::isolated_worker::{ProcessWorker, WorkerPool};
use std::{
    io,
    path::Path,
    process::Command,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

/// One frozen observation. The executable must be the trusted fixed sibling
/// CLI, never a public-IPC selected command. No capture is opened by this role.
pub fn capture_sources(
    executable: &Path,
    pool: &WorkerPool,
    timeout: Duration,
    cancel: &AtomicBool,
) -> io::Result<InputInventory> {
    capture_until(executable, pool, deadline(timeout)?, cancel)
}
/// One-shot callers use a private pool and confirm its retired children were
/// collected before success. Resident callers keep asynchronous retirement.
/// The original deadline also bounds this completion wait; a stuck child
/// remains owned by the reaper rather than extending the operation.
pub fn capture_sources_collected(
    executable: &Path,
    pool: &WorkerPool,
    timeout: Duration,
    cancel: &AtomicBool,
) -> io::Result<InputInventory> {
    let until = deadline(timeout)?;
    let inventory = capture_until(executable, pool, until, cancel)?;
    wait_for_retirement(pool, until, cancel)?;
    Ok(inventory)
}
fn capture_until(
    executable: &Path,
    pool: &WorkerPool,
    until: Instant,
    cancel: &AtomicBool,
) -> io::Result<InputInventory> {
    check(until, cancel)?;
    if razinux_platform::hid::current_user_id() == 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Input workers must run as the ordinary desktop user",
        ));
    }
    let mut command = Command::new(executable);
    command
        .arg("--internal-input-worker")
        .arg(std::process::id().to_string());
    let worker = pool.spawn("linux-input-metadata", command)?;
    from_worker(worker, until, cancel)
}
pub(super) fn from_worker(
    mut worker: ProcessWorker,
    until: Instant,
    cancel: &AtomicBool,
) -> io::Result<InputInventory> {
    let mut request = |operation: &Operation| -> io::Result<Reply> {
        check(until, cancel)?;
        let bytes = serde_json::to_vec(operation).map_err(io::Error::other)?;
        let response = worker.exchange_until(&bytes, until, cancel)?;
        let reply = decode_reply(&response)?;
        check(until, cancel)?;
        if let Reply::Failed { message } = reply {
            return Err(io::Error::other(message));
        }
        Ok(reply)
    };
    match request(&Operation::Hello {})? {
        Reply::Hello {
            parent_pid,
            termination_guard: true,
        } if parent_pid == std::process::id() => {}
        _ => {
            return Err(invalid(
                "Input metadata worker did not confirm its parent guard",
            ));
        }
    }
    let length = match request(&Operation::SourcesBegin {})? {
        Reply::SourcesStarted { length } if length > 0 && length as usize <= MAX_CATALOG_BYTES => {
            length as usize
        }
        _ => return Err(invalid("Invalid input catalogue length")),
    };
    let mut bytes = Vec::with_capacity(length);
    while bytes.len() < length {
        match request(&Operation::SourcesRead {
            offset: bytes.len() as u32,
        })? {
            Reply::SourcesChunk {
                offset,
                bytes: chunk,
                finished,
            } if offset as usize == bytes.len()
                && !chunk.is_empty()
                && chunk.len() <= SOURCE_CHUNK
                && chunk.len() <= length - bytes.len()
                && finished == (bytes.len() + chunk.len() == length) =>
            {
                bytes.extend_from_slice(&chunk);
            }
            _ => return Err(invalid("Invalid or nonprogressing input catalogue chunk")),
        }
    }
    let inventory = decode_inventory(&bytes)?;
    check(until, cancel)?;
    Ok(inventory)
}

pub(super) fn wait_for_retirement(
    pool: &WorkerPool,
    until: Instant,
    cancel: &AtomicBool,
) -> io::Result<()> {
    loop {
        check(until, cancel)?;
        // Capacity is released only after the reaper confirms child exit.
        if pool.active_count() == 0 {
            check(until, cancel)?;
            return Ok(());
        }
        std::thread::sleep(
            until
                .saturating_duration_since(Instant::now())
                .min(Duration::from_millis(2)),
        );
    }
}
