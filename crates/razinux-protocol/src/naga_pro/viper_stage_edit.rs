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

    /// In the lab, compare all original IDs and axes before attempting one SET.
    /// A successful result confirms the edited zero-Z bank. It does not show
    /// that firmware can restore the nonzero-Z values observed on hardware.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<Observation, ApplyError<E>> {
        apply_normal_stages(
            [1, 3],
            |current| {
                current.active_stage == self.baseline.active_stage
                    && current.stages == self.baseline.stages
            },
            &self.edited,
            encoder,
            exchange,
        )
    }
}

fn valid_dpi(value: u16) -> bool {
    (DPI_MIN..=DPI_MAX).contains(&value) && value % DPI_STEP == 0
}
