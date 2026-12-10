use super::inventory_transfer::Snapshot;
use super::protocol::{Operation, Reply};
use razinux_core::inventory::HidEndpoint;
use razinux_platform::hid::ControlToken;
use razinux_protocol::naga_pro::{Query, Response};
use razinux_service::{
    isolated_worker::{MAX_BODY, Message, VERSION},
    wire::{read_message, write_message},
};
use std::time::Instant;
use std::{
    io::{self, Read, Write},
    path::Path,
};
pub(super) trait Driver {
    fn read_dpi(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::DpiObservation, String> {
        Err("DPI observation unavailable".into())
    }
    fn inventory(&mut self) -> Result<Vec<HidEndpoint>, String> {
        Err("Metadata discovery unavailable".into())
    }
    fn parent_state(&self) -> Result<(u32, bool), String> {
        Ok((0, false))
    }
    fn open(&mut self, expected: &ControlToken, runtime: &Path) -> Result<(), String>;
    fn query(&mut self, query: Query) -> Result<Response, String>;
}
pub(super) fn serve(
    input: &mut impl Read,
    output: &mut impl Write,
    mut driver: impl Driver,
) -> io::Result<()> {
    let mut previous = 0u64;
    let mut opened = false;
    let mut inventory_used = false;
    let mut inventory: Option<Snapshot> = None;
    while let Some(message) = read_message::<Message>(input)
        .map_err(|e| io::Error::other(format!("Invalid worker request: {e:?}")))?
    {
        if message.version != VERSION
            || Some(message.id) != previous.checked_add(1)
            || message.bytes.len() > MAX_BODY
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid device worker request identity or size",
            ));
        }
        previous = message.id;
        let mut finished_capture = false;
        let result: Result<Reply, String> = (|| {
            let operation: Operation = serde_json::from_slice(&message.bytes)
                .map_err(|e| format!("Invalid device worker operation: {e}"))?;
            match operation {
                Operation::ReadDpi { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid DPI worker role or runtime directory".into());
                    }
                    finished_capture = true;
                    Ok(Reply::Dpi {
                        observation: driver.read_dpi(&target, &runtime)?,
                    })
                }
                Operation::InventoryBegin {} => {
                    if opened || inventory_used {
                        return Err("Worker role already selected".into());
                    }
                    inventory_used = true;
                    let endpoints = driver.inventory()?;
                    let captured = Snapshot::new(&endpoints, Instant::now())?;
                    let (snapshot, length) = captured.identity();
                    inventory = Some(captured);
                    Ok(Reply::InventoryStarted { snapshot, length })
                }
                Operation::InventoryRead { snapshot, offset } => {
                    let (reply, done) = inventory
                        .as_mut()
                        .ok_or("No active metadata snapshot")?
                        .read(snapshot, offset, Instant::now())?;
                    if done {
                        inventory = None;
                        finished_capture = true;
                    }
                    Ok(reply)
                }
                Operation::Hello {} => {
                    let (parent_pid, termination_guard) = driver.parent_state()?;
                    Ok(Reply::Hello {
                        parent_pid,
                        termination_guard,
                    })
                }
                Operation::Open { expected, runtime } => {
                    if opened || inventory_used {
                        return Err("Getter worker is already initialised".into());
                    }
                    if !runtime.is_absolute() || !matches!(expected.product_id, 0x008f | 0x0090) {
                        return Err("Invalid Naga control selection or runtime path".into());
                    }
                    driver.open(&expected, &runtime)?;
                    opened = true;
                    Ok(Reply::Ready {})
                }
                Operation::Query { query } => {
                    if !opened {
                        return Err("Getter worker has not been initialised".into());
                    }
                    let value = driver.query(query)?;
                    if !query.matches_response(&value) {
                        return Err("Device driver returned a mismatched getter response".into());
                    }
                    Ok(Reply::Data { value })
                }
            }
        })();
        let stop = result.is_err() || finished_capture;
        let reply = result.unwrap_or_else(|message| Reply::Failed {
            message: message.chars().take(256).collect(),
        });
        let bytes = serde_json::to_vec(&reply).map_err(io::Error::other)?;
        if bytes.len() > MAX_BODY {
            return Err(io::Error::other("Worker reply body exceeds limit"));
        }
        write_message(
            output,
            &Message {
                version: VERSION,
                id: message.id,
                bytes,
            },
        )
        .map_err(|e| io::Error::other(format!("Worker reply failed: {e:?}")))?;
        output.flush()?;
        if stop {
            break;
        }
    }
    Ok(())
}
