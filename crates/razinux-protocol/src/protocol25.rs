//! Protocol 2.5 command/reply classification reconstructed from Synapse 4.0.896.
//!
//! The reference accepts exactly 90-byte packets, or 65/91-byte packets with
//! a leading report ID. This module reproduces its classification only: it
//! neither sends packets nor validates checksums, transaction IDs or device
//! identity. A successful classification alone is not a verified device write.
//!
//! See `docs/research/protocol-25.md` for the pinned static REA evidence.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandStatus {
    NewCommand,
    Busy,
    Success,
    Failed,
    Timeout,
    NotSupported,
}

fn header(data: &[u8]) -> Option<&[u8]> {
    match data.len() {
        90 => Some(data),
        65 | 91 => Some(&data[1..]),
        _ => None,
    }
}

/// Classify a reply using the reference's exact length, command and status rules.
///
/// Command mismatch yields `NotSupported` before the status byte is evaluated.
/// Unsupported lengths and unknown status codes yield `Failed`.
pub fn get_command_send_status(data: &[u8], command: [u8; 2]) -> CommandStatus {
    let Some(bytes) = header(data) else {
        return CommandStatus::Failed;
    };
    if [bytes[6], bytes[7]] != command {
        return CommandStatus::NotSupported;
    }
    match bytes[0] {
        0 => CommandStatus::NewCommand,
        1 => CommandStatus::Busy,
        2 => CommandStatus::Success,
        4 => CommandStatus::Timeout,
        5 => CommandStatus::NotSupported,
        _ => CommandStatus::Failed,
    }
}

/// Identify a device-mode command, including the reference's payload-size check.
pub fn is_set_device_mode(data: &[u8]) -> bool {
    header(data).is_some_and(|bytes| bytes[5] == 2 && bytes[6] == 0 && bytes[7] == 4)
}

fn has_command(data: &[u8], command: [u8; 2]) -> bool {
    header(data).is_some_and(|bytes| [bytes[6], bytes[7]] == command)
}

/// Identify command 03:0a; this does not assert that a device accepted it.
pub fn is_led_matrix_rgb_effect(data: &[u8]) -> bool {
    has_command(data, [3, 10])
}

/// Identify command 0f:02; this does not assert that a device accepted it.
pub fn is_chroma_effect(data: &[u8]) -> bool {
    has_command(data, [15, 2])
}

/// Identify command 03:00; this does not assert that a device accepted it.
pub fn is_led_state(data: &[u8]) -> bool {
    has_command(data, [3, 0])
}
