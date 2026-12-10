use super::Selection;
use razinux_platform::input_capture::{InputEnd, InputLoss, InputObservation, InputSample};
use serde::{Deserialize, Serialize};
use std::io;
pub(super) const PAGE_EVENTS: usize = 32;
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Operation {
    Hello {},
    SourcesBegin {},
    SourcesRead { offset: u32 },
    Open { selection: Selection },
    Poll {},
    Continue { frame: u64, offset: u32 },
    Keys {},
    Observe {},
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Reply {
    Hello {
        parent_pid: u32,
        termination_guard: bool,
    },
    Ready {},
    SourcesStarted {
        length: u32,
    },
    SourcesChunk {
        offset: u32,
        bytes: Vec<u8>,
        finished: bool,
    },
    Pending {
        partial_frame: bool,
    },
    Frame {
        frame: u64,
        offset: u32,
        total: u32,
        report_at_us: u64,
        events: Vec<InputSample>,
    },
    Keys {
        codes: Vec<u16>,
    },
    Observed {
        observation: InputObservation,
    },
    Lost {
        reason: InputLoss,
    },
    Ended {
        reason: InputEnd,
        partial_frame_discarded: bool,
    },
    Closed {},
    Failed {
        message: String,
    },
}
// Serde structs also accept positional sequences. The private JSON protocol
// requires named objects so timestamps/identity fields cannot change shape.
// Keep typed deserialization on the original bytes to reject duplicate fields.
pub(super) fn decode_operation(bytes: &[u8]) -> io::Result<Operation> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| invalid("Invalid input operation JSON"))?;
    if !value.is_object() {
        return Err(invalid("Input operation must be a named object"));
    }
    if let Some(selection) = value.get("selection")
        && (!selection.is_object()
            || !selection
                .get("identity")
                .is_some_and(serde_json::Value::is_object)
            || !selection
                .get("node")
                .is_some_and(serde_json::Value::is_object))
    {
        return Err(invalid(
            "Input selection, identity and node stamp must be named objects",
        ));
    }
    serde_json::from_slice(bytes).map_err(|_| invalid("Invalid typed input worker operation"))
}
pub(super) fn decode_reply(bytes: &[u8]) -> io::Result<Reply> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| invalid("Invalid input reply JSON"))?;
    if !value.is_object() {
        return Err(invalid("Input reply must be a named object"));
    }
    if value
        .get("observation")
        .is_some_and(|value| !value.is_object())
    {
        return Err(invalid("Timed input observation must be a named object"));
    }
    if let Some(events) = value.get("events")
        && !events
            .as_array()
            .is_some_and(|rows| rows.iter().all(serde_json::Value::is_object))
    {
        return Err(invalid("Input samples must be named objects"));
    }
    serde_json::from_slice(bytes).map_err(|_| invalid("Invalid typed input worker response"))
}
pub(super) fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
pub(super) fn validate_keys(codes: &[u16]) -> io::Result<()> {
    if codes.len() > 0x2ff
        || codes.iter().any(|c| !(1..=0x2ff).contains(c))
        || codes.windows(2).any(|p| p[0] >= p[1])
    {
        return Err(invalid(
            "Invalid key snapshot; keys must be distinct and ordered Linux codes",
        ));
    }
    Ok(())
}
pub(super) fn validate_samples(
    events: &[InputSample],
    mut previous: u64,
    report: u64,
) -> io::Result<()> {
    for event in events {
        if event.at_us < previous
            || event.at_us > report
            || (event.event_type == 0 && matches!(event.code, 0 | 3))
        {
            return Err(invalid(
                "Invalid input frame timestamps or embedded report/loss marker",
            ));
        }
        previous = event.at_us;
    }
    Ok(())
}
