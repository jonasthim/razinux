//! Encode lighting render rows for the wired USB lab.
//!
//! Region selectors and RGB pixel positions are supplied by the renderer.
//! See `docs/research/naga-lighting-frames.md` for the vendor replay and scope.
use crate::frame25::{EncodeError, Protocol25Encoder};

const PROFILE: u8 = 0;
const PARAMETER_COUNT: usize = 5;
const PAYLOAD_CAPACITY: usize = 80;
const MAX_COLUMNS: usize = (PAYLOAD_CAPACITY - PARAMETER_COUNT) / 3;
const MAX_ROWS: usize = u8::MAX as usize + 1;

#[derive(Debug, PartialEq, Eq)]
pub enum FrameError {
    ColumnCount,
    IncompleteRows,
    RowCount,
    Protocol(EncodeError),
}

/// Encode one report per complete RGB row, in row order, using the volatile
/// profile selector from the observed render path. All dimensions are checked
/// before consuming a transaction ID.
pub fn encode_render_frame(
    encoder: &mut Protocol25Encoder,
    region: u8,
    columns: u8,
    pixels: &[[u8; 3]],
) -> Result<Vec<[u8; 90]>, FrameError> {
    let columns = usize::from(columns);
    if !(1..=MAX_COLUMNS).contains(&columns) {
        return Err(FrameError::ColumnCount);
    }
    let rows = pixels.chunks_exact(columns);
    if !rows.remainder().is_empty() {
        return Err(FrameError::IncompleteRows);
    }
    if !(1..=MAX_ROWS).contains(&rows.len()) {
        return Err(FrameError::RowCount);
    }

    let size = PARAMETER_COUNT + columns * 3;
    let mut payload = [0; PAYLOAD_CAPACITY];
    payload[..PARAMETER_COUNT].copy_from_slice(&[PROFILE, region, 0, 0, (columns - 1) as u8]);
    rows.enumerate()
        .map(|(row, colours)| {
            payload[2] = row as u8;
            for (output, colour) in payload[PARAMETER_COUNT..size]
                .chunks_exact_mut(3)
                .zip(colours)
            {
                output.copy_from_slice(colour);
            }
            encoder
                .encode([size as u8, 0x0f, 0x03], &payload[..size], None)
                .map_err(FrameError::Protocol)
        })
        .collect()
}
