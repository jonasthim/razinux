//! Frame output and renderer layout for the seven recovered mouse mats.
//!
//! The layout positions are declarations from the original Lighting Engine
//! manifests; frame encoding is measured against the original renderer.
use super::MouseMatProtocol;
use crate::{
    frame25::{self, Protocol25Encoder},
    lighting25::{MatrixRow, MatrixRowError},
};

const FIREFLY: &[[u8; 2]] = &[
    [0, 6],
    [2, 6],
    [4, 6],
    [6, 6],
    [8, 6],
    [8, 5],
    [8, 4],
    [8, 3],
    [8, 2],
    [8, 1],
    [8, 0],
    [6, 0],
    [4, 0],
    [2, 0],
    [0, 0],
];
const SINGLE: &[[u8; 2]] = &[[0, 0]];
const FIREFLY_V2: &[[u8; 2]] = &[
    [0, 3],
    [0, 2],
    [0, 0],
    [2, 0],
    [4, 0],
    [6, 0],
    [8, 0],
    [8, 1],
    [8, 2],
    [8, 3],
    [8, 4],
    [8, 5],
    [8, 6],
    [6, 6],
    [4, 6],
    [2, 6],
    [0, 6],
    [0, 5],
    [0, 4],
];
const STRIDER: &[[u8; 2]] = &[
    [3, 0],
    [4, 1],
    [4, 2],
    [4, 3],
    [4, 4],
    [4, 5],
    [4, 6],
    [4, 7],
    [4, 8],
    [2, 8],
    [0, 8],
    [0, 7],
    [0, 6],
    [0, 5],
    [0, 4],
    [0, 3],
    [0, 2],
    [0, 1],
    [1, 0],
];
const FIREFLY_V2_PRO: &[[u8; 2]] = &[
    [0, 0],
    [0, 0],
    [0, 1],
    [0, 2],
    [0, 3],
    [0, 4],
    [0, 5],
    [0, 6],
    [0, 7],
    [0, 8],
    [0, 9],
    [0, 10],
    [0, 11],
    [0, 12],
    [0, 13],
    [0, 14],
    [0, 14],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameLayout {
    protocol: MouseMatProtocol,
    rows: u8,
    columns: u8,
    output_to_logical: &'static [[u8; 2]],
}

#[derive(Debug, PartialEq, Eq)]
pub enum FrameError {
    PixelCount { expected: usize, actual: usize },
    Legacy(frame25::EncodeError),
    Chroma(MatrixRowError),
}

impl FrameLayout {
    /// Exact layout declarations of the current original product manifests.
    pub fn for_catalogue_product(product: u16) -> Option<Self> {
        let protocol = MouseMatProtocol::for_catalogue_product(product)?;
        let (rows, columns, output_to_logical) = match product {
            3072 => (9, 7, FIREFLY),
            3073 | 3074 | 3078 => (1, 1, SINGLE),
            3076 => (9, 7, FIREFLY_V2),
            3077 => (5, 9, STRIDER),
            3080 => (1, 15, FIREFLY_V2_PRO),

            _ => return None,
        };
        Some(Self {
            protocol,
            rows,
            columns,
            output_to_logical,
        })
    }

    /// The logical matrix dimensions declared to the host lighting engine.
    pub fn logical_dimensions(self) -> (u8, u8) {
        (self.rows, self.columns)
    }

    /// Map each device output column to a logical matrix position (row, column).
    /// Multiple output columns may reference the same logical position.
    pub fn output_to_logical(self) -> &'static [[u8; 2]] {
        self.output_to_logical
    }

    pub fn output_columns(self) -> usize {
        self.output_to_logical.len()
    }

    /// Encode the device-ordered RGB row of an original host frame event.
    ///
    /// The observed mats all have a single output row. The legacy device
    /// sends a second report to activate the custom frame after its row.
    /// This function uses only the established catalogue shape; it does not
    /// validate that a physical device supports the reports.
    pub fn encode_output(
        self,
        colours: &[[u8; 3]],
        encoder: &mut Protocol25Encoder,
    ) -> Result<Vec<[u8; 90]>, FrameError> {
        if colours.len() != self.output_columns() {
            return Err(FrameError::PixelCount {
                expected: self.output_columns(),
                actual: colours.len(),
            });
        }
        match self.protocol {
            MouseMatProtocol::LegacyLed => {
                let mut payload = Vec::with_capacity(2 + colours.len() * 3);
                payload.extend([0, (colours.len() - 1) as u8]);
                for colour in colours {
                    payload.extend(colour);
                }
                let row = encoder
                    .encode([80, 3, 0x0c], &payload, Some(payload.len() as u8))
                    .map_err(FrameError::Legacy)?;
                let activation = self
                    .protocol
                    .encode_custom_frame(encoder)
                    .map_err(FrameError::Legacy)?;
                Ok(vec![row, activation])
            }
            MouseMatProtocol::Chroma => {
                let row = MatrixRow {
                    profile: 0,
                    region: 0,
                    row: 0,
                    first_column: 0,
                    colours,
                }
                .encode(encoder)
                .map_err(FrameError::Chroma)?;
                Ok(vec![row])
            }
        }
    }
}
