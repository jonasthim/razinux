//! Encode lighting render rows for the wired USB lab.
//!
//! Region selectors and RGB pixel positions are supplied by the renderer.
//! See `docs/research/naga-lighting-frames.md` for the vendor replay and scope.
use crate::{
    frame25::{EncodeError, Protocol25Encoder},
    lighting25::{MatrixRow, MatrixRowError},
};

const PROFILE: u8 = 0;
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
    if !(1..=MatrixRow::MAX_COLOURS).contains(&columns) {
        return Err(FrameError::ColumnCount);
    }
    let rows = pixels.chunks_exact(columns);
    if !rows.remainder().is_empty() {
        return Err(FrameError::IncompleteRows);
    }
    if !(1..=MAX_ROWS).contains(&rows.len()) {
        return Err(FrameError::RowCount);
    }

    rows.enumerate()
        .map(|(row, colours)| {
            MatrixRow {
                profile: PROFILE,
                region,
                row: row as u8,
                first_column: 0,
                colours,
            }
            .encode(encoder)
            .map_err(|error| match error {
                MatrixRowError::ColumnCount | MatrixRowError::ColumnRange => {
                    FrameError::ColumnCount
                }
                MatrixRowError::Protocol(error) => FrameError::Protocol(error),
            })
        })
        .collect()
}
