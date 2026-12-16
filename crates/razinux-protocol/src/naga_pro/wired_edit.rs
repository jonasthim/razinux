//! Candidate normal DPI transaction for the measured wired Naga Pro.
//! Callers must bind one verified USB 1532:008f generation and retain exclusive
//! ownership across every exchange. The resident exposes it only in the USB lab.
use super::{Command, Error as CommandError, Query, Response, stages};
use crate::{
    frame25::{Protocol25Encoder, ReplyError, decode_reply},
    protocol25::CommandStatus,
};

const OBSERVED_STAGE_COUNT: usize = 5;

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    UnsupportedBank,
    StageBank(stages::Error),
    Unchanged,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ExchangeError<E> {
    Transport(E),
    Reply(ReplyError),
    Command(CommandError),
    StageBank(stages::Error),
    UnexpectedDeviceState,
    Rejected(CommandStatus),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError<E> {
    BeforeWrite(ExchangeError<E>),
    BaselineChanged,
    Unconfirmed(ExchangeError<E>),
}

/// Validated edit of a normal wired stage bank with complete readback.
#[derive(Debug, PartialEq, Eq)]
pub struct WiredStageEdit {
    baseline: stages::StageWrite,
    edited: stages::StageWrite,
}

impl WiredStageEdit {
    pub fn new(bank: &stages::Observation, dpi: u16) -> Result<Self, PlanError> {
        let (active, mut levels) = observed_levels(bank)?;
        let baseline = stages::StageWrite::new(active, &levels).map_err(PlanError::StageBank)?;
        if levels[active] == [dpi, dpi] {
            return Err(PlanError::Unchanged);
        }
        levels[active] = [dpi, dpi];
        let edited = stages::StageWrite::new(active, &levels).map_err(PlanError::StageBank)?;
        Ok(Self { baseline, edited })
    }

    pub fn replace_bank(
        bank: &stages::Observation,
        active: usize,
        levels: &[[u16; 2]],
    ) -> Result<Self, PlanError> {
        let baseline = writable_observation(bank)?;
        let edited = stages::StageWrite::new(active, levels).map_err(PlanError::StageBank)?;
        if baseline == edited {
            return Err(PlanError::Unchanged);
        }
        Ok(Self { baseline, edited })
    }

    pub fn supports_baseline(bank: &stages::Observation) -> bool {
        observed_levels(bank)
            .is_ok_and(|(active, levels)| stages::StageWrite::new(active, &levels).is_ok())
    }

    pub fn verify_readback(&self, bank: &stages::Observation) -> Result<(), stages::Error> {
        self.edited.verify_readback(bank)
    }

    /// Check firmware, operating mode and the complete saved baseline before
    /// attempting one SET. Confirm it with a new GET while still in mode 0.
    /// The transport sends each supplied frame once.
    /// A failed SET exchange may have changed the device. Callers must report
    /// uncertainty and obtain a fresh observation before offering another edit.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<stages::Observation, ApplyError<E>> {
        apply_normal_stages(
            [2, 1],
            |current| self.baseline.verify_readback(current).is_ok(),
            &self.edited,
            encoder,
            exchange,
        )
    }
}

pub(super) fn apply_normal_stages<E>(
    firmware: [u8; 2],
    baseline_matches: impl FnOnce(&stages::Observation) -> bool,
    edited: &stages::StageWrite,
    encoder: &mut Protocol25Encoder,
    exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<stages::Observation, ApplyError<E>> {
    apply_stages(
        firmware,
        baseline_matches,
        edited,
        require_mode,
        encoder,
        exchange,
    )
}

fn apply_stages<E, F>(
    [major, minor]: [u8; 2],
    baseline_matches: impl FnOnce(&stages::Observation) -> bool,
    edited: &stages::StageWrite,
    check_context: impl Fn(&mut Protocol25Encoder, &mut F) -> Result<(), ExchangeError<E>>,
    encoder: &mut Protocol25Encoder,
    mut exchange: F,
) -> Result<stages::Observation, ApplyError<E>>
where
    F: FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
{
    let firmware = query(Query::FirmwareVersion {}, encoder, &mut exchange)
        .map_err(ApplyError::BeforeWrite)?;
    if firmware != (Response::Firmware { major, minor }) {
        return Err(ApplyError::BeforeWrite(
            ExchangeError::UnexpectedDeviceState,
        ));
    }
    check_context(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
    let current = read_bank(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
    if !baseline_matches(&current) {
        return Err(ApplyError::BaselineChanged);
    }
    check_context(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;

    let set = edited
        .encode(encoder)
        .map_err(|error| ApplyError::BeforeWrite(ExchangeError::StageBank(error)))?;
    let answered =
        exchange(&set).map_err(|error| ApplyError::Unconfirmed(ExchangeError::Transport(error)))?;
    let reply = decode_reply(&answered, &set)
        .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Reply(error)))?;
    if reply.status != CommandStatus::Success {
        return Err(ApplyError::Unconfirmed(ExchangeError::Rejected(
            reply.status,
        )));
    }
    let readback = read_bank(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
    check_context(encoder, &mut exchange).map_err(ApplyError::Unconfirmed)?;
    edited
        .verify_readback(&readback)
        .map_err(|error| ApplyError::Unconfirmed(ExchangeError::StageBank(error)))?;
    Ok(readback)
}

/// The pair of banks covered by the pinned stage-three edit and restore replays.
#[cfg(feature = "naga-dpi-wired-trial")]
pub struct WiredStageTrial(WiredStageEdit);

#[cfg(feature = "naga-dpi-wired-trial")]
impl WiredStageTrial {
    pub const ORIGINAL_DPI: u16 = 1600;
    pub const EDITED_DPI: u16 = 1650;

    fn template(dpi: u16) -> stages::StageWrite {
        stages::StageWrite::new(
            2,
            &[
                [400, 400],
                [800, 800],
                [dpi, dpi],
                [3200, 3200],
                [6400, 6400],
            ],
        )
        .expect("trial bank template uses valid stage values")
    }

    pub fn supports_baseline(bank: &stages::Observation) -> bool {
        [Self::ORIGINAL_DPI, Self::EDITED_DPI]
            .into_iter()
            .any(|dpi| Self::template(dpi).verify_readback(bank).is_ok())
    }

    pub fn new(bank: &stages::Observation, dpi: u16) -> Result<Self, PlanError> {
        if !matches!(dpi, Self::ORIGINAL_DPI | Self::EDITED_DPI) || !Self::supports_baseline(bank) {
            return Err(PlanError::UnsupportedBank);
        }
        WiredStageEdit::new(bank, dpi).map(Self)
    }

    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<stages::Observation, ApplyError<E>> {
        apply_stages(
            [2, 1],
            |current| self.0.baseline.verify_readback(current).is_ok(),
            &self.0.edited,
            Self::read_context,
            encoder,
            exchange,
        )
    }

    /// Check the live trial context without issuing a setter.
    pub fn read_context<E>(
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<(), ExchangeError<E>> {
        let firmware = Response::ExtendedFirmware {
            major: 2,
            minor: 1,
            internal: 0,
            reserved: 0,
        };
        let slot = Response::ActiveProfile { profile_id: 1 };
        if query(Query::ExtendedFirmwareVersion {}, encoder, exchange)? != firmware
            || query(Query::ActiveProfile {}, encoder, exchange)? != slot
        {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
        require_mode(encoder, exchange)
    }
}

fn writable_observation(bank: &stages::Observation) -> Result<stages::StageWrite, PlanError> {
    if !bank.is_structurally_valid()
        || bank
            .stages
            .iter()
            .enumerate()
            .any(|(index, row)| usize::from(row.id) != index + 1 || row.z != 0)
    {
        return Err(PlanError::UnsupportedBank);
    }
    let levels: Vec<_> = bank.stages.iter().map(|row| [row.x, row.y]).collect();
    stages::StageWrite::new(usize::from(bank.active_stage) - 1, &levels)
        .map_err(PlanError::StageBank)
}

fn observed_levels(bank: &stages::Observation) -> Result<(usize, Vec<[u16; 2]>), PlanError> {
    if !bank.is_structurally_valid()
        || bank.stages.len() != OBSERVED_STAGE_COUNT
        || bank
            .stages
            .iter()
            .enumerate()
            .any(|(i, row)| usize::from(row.id) != i + 1 || row.x != row.y || row.z != 0)
    {
        return Err(PlanError::UnsupportedBank);
    }
    let active = usize::from(bank.active_stage) - 1;
    Ok((
        active,
        bank.stages.iter().map(|row| [row.x, row.y]).collect(),
    ))
}

pub(super) fn query<E>(
    request: Query,
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<Response, ExchangeError<E>> {
    let command = Command::from(request);
    let frame = command.encode(encoder).map_err(ExchangeError::Command)?;
    let answered = exchange(&frame).map_err(ExchangeError::Transport)?;
    let reply = decode_reply(&answered, &frame).map_err(ExchangeError::Reply)?;
    command.decode(reply).map_err(ExchangeError::Command)
}

pub(super) fn require_mode<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<(), ExchangeError<E>> {
    match query(Query::DeviceMode {}, encoder, exchange)? {
        Response::DeviceMode {
            mode: 0,
            parameter: 0,
        } => Ok(()),
        _ => Err(ExchangeError::UnexpectedDeviceState),
    }
}

fn read_bank<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<stages::Observation, ExchangeError<E>> {
    match query(Query::NormalStages {}, encoder, exchange)? {
        Response::NormalStages { bank } => Ok(bank),
        _ => Err(ExchangeError::UnexpectedDeviceState),
    }
}
