//! Normal Viper Mini stage writes recovered from product 138 in the USB lab.
use super::{
    stages::{self, Observation, StageWrite},
    wired_edit::{ApplyError, PlanError, apply_normal_stages},
};
use crate::frame25::Protocol25Encoder;

const STAGE_COUNT: usize = 5;
pub const DPI_MIN: u16 = 200;
pub const DPI_MAX: u16 = 8500;
pub const DPI_STEP: u16 = 100;

/// One class-1 bank with a pinned selection and Viper Mini coupled axes.
#[derive(Debug, PartialEq, Eq)]
pub struct ViperStageEdit {
    baseline: Observation,
    edited: StageWrite,
}

impl ViperStageEdit {
    pub fn new(bank: Observation, levels: [u16; STAGE_COUNT]) -> Result<Self, PlanError> {
        if !Self::supports_baseline(&bank) {
            return Err(PlanError::UnsupportedBank);
        }
        if let Some(invalid) = levels.iter().copied().find(|dpi| !valid_dpi(*dpi)) {
            return Err(PlanError::StageBank(stages::Error::DpiValue(invalid)));
        }
        if bank.stages.iter().map(|row| row.x).eq(levels) {
            return Err(PlanError::Unchanged);
        }
        let active = usize::from(bank.active_stage) - 1;
        let edited =
            StageWrite::new(active, &levels.map(|dpi| [dpi, dpi])).map_err(PlanError::StageBank)?;
        Ok(Self {
            baseline: bank,
            edited,
        })
    }

    /// Restore a complete bank retained before the edit, including the reported Z
    /// values and active rank. The caller pins the same device generation as the
    /// original read. Only simulated restoration has been verified.
    pub fn restore(bank: Observation, original: &Observation) -> Result<Self, PlanError> {
        if !Self::supports_baseline(&bank) || !Self::supports_baseline(original) {
            return Err(PlanError::UnsupportedBank);
        }
        if same_bank(&bank, original) {
            return Err(PlanError::Unchanged);
        }
        Ok(Self {
            baseline: bank,
            edited: StageWrite::restoring(original),
        })
    }

    pub fn supports_baseline(bank: &Observation) -> bool {
        bank.is_structurally_valid()
            && bank.stages.len() == STAGE_COUNT
            && bank.stages.iter().enumerate().all(|(index, row)| {
                usize::from(row.id) == index + 1
                    && row.x == row.y
                    && (row.z == 0 || row.z == row.x)
                    && valid_dpi(row.x)
            })
    }

    pub fn verify_readback(&self, bank: &Observation) -> Result<(), stages::Error> {
        self.edited.verify_readback(bank)
    }

    /// Compare all current IDs and axes before attempting one SET in the lab.
    /// Require a fresh read of every requested row and axis before confirming it.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<Observation, ApplyError<E>> {
        apply_normal_stages(
            [1, 3],
            |current| same_bank(current, &self.baseline),
            &self.edited,
            encoder,
            exchange,
        )
    }
}

fn same_bank(left: &Observation, right: &Observation) -> bool {
    left.active_stage == right.active_stage && left.stages == right.stages
}

fn valid_dpi(value: u16) -> bool {
    (DPI_MIN..=DPI_MAX).contains(&value) && value % DPI_STEP == 0
}
