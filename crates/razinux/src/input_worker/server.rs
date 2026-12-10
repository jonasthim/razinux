use super::sources_codec::{SOURCE_CHUNK, encode_inventory};
use super::{Selection, protocol::*};
use razinux_platform::input_capture::{
    CaptureRead, InputFrame, InputObservation, MAX_CAPTURE_FRAME_EVENTS,
};
use razinux_platform::input_sources::InputInventory;
use razinux_service::{
    isolated_worker::{MAX_BODY, Message, VERSION},
    wire::{read_message, write_message},
};
use std::io::{self, Read, Write};
pub(super) trait Driver {
    fn parent_state(&self) -> io::Result<(u32, bool)>;
    fn inventory(&mut self) -> io::Result<InputInventory>;
    fn open(&mut self, selection: &Selection) -> io::Result<()>;
    fn read_frame(&mut self) -> io::Result<CaptureRead>;
    fn key_state(&self) -> io::Result<Vec<u16>>;
    fn observe(&self) -> io::Result<InputObservation>;
}
struct Catalogue {
    bytes: Vec<u8>,
    next: usize,
}
impl Catalogue {
    fn page(&mut self, offset: u32) -> io::Result<Reply> {
        if offset as usize != self.next || self.next >= self.bytes.len() {
            return Err(invalid("Invalid input catalogue offset"));
        }
        let end = (self.next + SOURCE_CHUNK).min(self.bytes.len());
        let reply = Reply::SourcesChunk {
            offset,
            bytes: self.bytes[self.next..end].to_vec(),
            finished: end == self.bytes.len(),
        };
        self.next = end;
        Ok(reply)
    }
}
struct Transfer {
    id: u64,
    frame: InputFrame,
    next: usize,
}
impl Transfer {
    fn page(&mut self) -> Reply {
        let end = (self.next + PAGE_EVENTS).min(self.frame.events.len());
        let reply = Reply::Frame {
            frame: self.id,
            offset: self.next as u32,
            total: self.frame.events.len() as u32,
            report_at_us: self.frame.report_at_us,
            events: self.frame.events[self.next..end].to_vec(),
        };
        self.next = end;
        reply
    }
}
pub(super) fn serve(
    input: &mut impl Read,
    output: &mut impl Write,
    mut driver: impl Driver,
) -> io::Result<()> {
    let (mut previous, mut frame_id) = (0u64, 0u64);
    let (mut hello, mut opened) = (false, false);
    let mut transfer: Option<Transfer> = None;
    let mut catalogue: Option<Catalogue> = None;
    while let Some(message) = read_message::<Message>(input)
        .map_err(|e| invalid(&format!("Invalid input worker envelope: {e:?}")))?
    {
        if message.version != VERSION
            || Some(message.id) != previous.checked_add(1)
            || message.bytes.len() > MAX_BODY
        {
            return Err(invalid("Invalid input worker request identity or size"));
        }
        previous = message.id;
        let result = (|| -> io::Result<Reply> {
            let operation = decode_operation(&message.bytes)?;
            match operation {
                Operation::Hello {} if !hello && !opened => {
                    let (parent_pid, termination_guard) = driver.parent_state()?;
                    if parent_pid <= 1 || !termination_guard {
                        return Err(invalid("Input worker guard is not armed"));
                    }
                    hello = true;
                    Ok(Reply::Hello {
                        parent_pid,
                        termination_guard,
                    })
                }
                Operation::SourcesBegin {} if hello && !opened && catalogue.is_none() => {
                    let bytes = encode_inventory(&driver.inventory()?)?;
                    let length = bytes.len() as u32;
                    catalogue = Some(Catalogue { bytes, next: 0 });
                    Ok(Reply::SourcesStarted { length })
                }
                Operation::SourcesRead { offset } if hello && !opened => catalogue
                    .as_mut()
                    .ok_or_else(|| invalid("No input catalogue transfer"))?
                    .page(offset),
                Operation::Open { selection } if hello && !opened && catalogue.is_none() => {
                    selection.validate()?;
                    driver.open(&selection)?;
                    opened = true;
                    Ok(Reply::Ready {})
                }
                Operation::Poll {} if opened && transfer.is_none() => match driver.read_frame()? {
                    CaptureRead::Pending { partial_frame } => Ok(Reply::Pending { partial_frame }),
                    CaptureRead::Frame(frame) => {
                        if frame.events.len() > MAX_CAPTURE_FRAME_EVENTS {
                            return Err(invalid("Input frame exceeds event bound"));
                        }
                        validate_samples(&frame.events, 0, frame.report_at_us)?;
                        frame_id = frame_id
                            .checked_add(1)
                            .ok_or_else(|| invalid("Input frame identities exhausted"))?;
                        let mut t = Transfer {
                            id: frame_id,
                            frame,
                            next: 0,
                        };
                        let reply = t.page();
                        if t.next < t.frame.events.len() {
                            transfer = Some(t);
                        }
                        Ok(reply)
                    }
                    CaptureRead::Lost(reason) => Ok(Reply::Lost { reason }),
                    CaptureRead::Ended {
                        reason,
                        partial_frame_discarded,
                    } => Ok(Reply::Ended {
                        reason,
                        partial_frame_discarded,
                    }),
                    CaptureRead::Closed => Ok(Reply::Closed {}),
                },
                Operation::Continue { frame, offset } if opened => {
                    let t = transfer
                        .as_mut()
                        .ok_or_else(|| invalid("No input frame transfer"))?;
                    if frame != t.id || offset as usize != t.next {
                        return Err(invalid("Input frame identity or offset changed"));
                    }
                    let reply = t.page();
                    if t.next == t.frame.events.len() {
                        transfer = None;
                    }
                    Ok(reply)
                }
                Operation::Keys {} if opened => {
                    let codes = driver.key_state()?;
                    validate_keys(&codes)?;
                    Ok(Reply::Keys { codes })
                }
                Operation::Observe {} if opened => {
                    let observation = driver.observe()?;
                    observation.validate()?;
                    Ok(Reply::Observed { observation })
                }
                _ => Err(invalid("Input worker operation is invalid in this state")),
            }
        })();
        let stop = result.is_err()
            || matches!(
                &result,
                Ok(Reply::Lost { .. }
                    | Reply::Ended { .. }
                    | Reply::Closed {}
                    | Reply::SourcesChunk { finished: true, .. })
            );
        let reply = result.unwrap_or_else(|e| Reply::Failed {
            message: e.to_string().chars().take(256).collect(),
        });
        let bytes = serde_json::to_vec(&reply).map_err(io::Error::other)?;
        if bytes.len() > MAX_BODY {
            return Err(invalid("Input worker reply exceeds body bound"));
        }
        write_message(
            output,
            &Message {
                version: VERSION,
                id: message.id,
                bytes,
            },
        )
        .map_err(|e| invalid(&format!("Input worker reply failed: {e:?}")))?;
        output.flush()?;
        if stop {
            break;
        }
    }
    Ok(())
}
