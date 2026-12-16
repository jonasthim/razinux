use super::{
    CHUNK_POINTS, CUSTOM_STAGE, CompiledCustomMode, Error, Generator, Metadata, Observation,
    Request, Table, valid_slot,
};
use crate::frame25::Protocol25Encoder;

const TABLES: [Table; 3] = [Table::Clockwise, Table::CounterClockwise, Table::Velocity];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableLimit {
    pub table: Table,
    pub points: u16,
    pub capacity: u16,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CustomExchangeError<E> {
    Protocol(Error),
    Transport(E),
    InvalidMetadataOrder(u8),
    PointsOutsideBudget(TableLimit),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomWrite {
    Metadata,
    Generator,
    Table { table: Table, offset: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomField {
    Metadata,
    Generator,
    Table(Table),
}

#[derive(Debug, PartialEq)]
pub enum CustomApplyError<E> {
    BeforeWrite(CustomExchangeError<E>),
    BaselineChanged(Box<CustomObservation>),
    TargetExceedsBudget(TableLimit),
    WriteUnconfirmed {
        write: CustomWrite,
        error: CustomExchangeError<E>,
    },
    ReadbackUnconfirmed(CustomExchangeError<E>),
    ReadbackMismatch {
        field: CustomField,
        observed: Box<CustomObservation>,
    },
}

#[derive(Debug)]
struct StoredMode {
    metadata: Metadata,
    generator: Generator,
    tables: [Vec<[f32; 2]>; 3],
}

impl PartialEq for StoredMode {
    fn eq(&self, other: &Self) -> bool {
        self.metadata == other.metadata
            && same_generator(&self.generator, &other.generator)
            && self
                .tables
                .iter()
                .zip(&other.tables)
                .all(|(left, right)| same_table(left, right))
    }
}

/// Readback for one slot's custom wheel stage. A zero metadata size denotes an empty record.
#[derive(Debug, PartialEq)]
pub struct CustomObservation {
    slot: u8,
    budget: [u16; 3],
    stored: Option<StoredMode>,
}

impl CustomObservation {
    pub fn slot(&self) -> u8 {
        self.slot
    }

    pub fn point_budget(&self) -> [u16; 3] {
        self.budget
    }

    pub fn metadata(&self) -> Option<&Metadata> {
        self.stored.as_ref().map(|state| &state.metadata)
    }

    pub fn generator(&self) -> Option<&Generator> {
        self.stored.as_ref().map(|state| &state.generator)
    }

    pub fn table(&self, table: Table) -> Option<&[[f32; 2]]> {
        self.stored
            .as_ref()
            .map(|state| state.tables[table as usize - 1].as_slice())
    }

    pub fn read_with_transport<E>(
        slot: u8,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<Self, CustomExchangeError<E>> {
        if !valid_slot(slot) {
            return Err(CustomExchangeError::Protocol(Error::Value));
        }
        let Observation::PointBudget(budget) =
            report(Request::ReadPointBudget, encoder, &mut exchange)?
        else {
            return Err(correspondence());
        };
        let Observation::Metadata(metadata) =
            report(Request::ReadMetadata(slot), encoder, &mut exchange)?
        else {
            return Err(correspondence());
        };
        let Some(metadata) = metadata else {
            return Ok(Self {
                slot,
                budget,
                stored: None,
            });
        };
        if metadata.order != CUSTOM_STAGE {
            return Err(CustomExchangeError::InvalidMetadataOrder(metadata.order));
        }
        let Observation::Generator(generator) = report(
            Request::ReadGenerator {
                slot,
                stage: CUSTOM_STAGE,
            },
            encoder,
            &mut exchange,
        )?
        else {
            return Err(correspondence());
        };
        if let Some(limit) = over_budget(generator.points, budget) {
            return Err(CustomExchangeError::PointsOutsideBudget(limit));
        }

        let mut tables = std::array::from_fn(|_| Vec::new());
        for ((table, points), stored) in TABLES.into_iter().zip(generator.points).zip(&mut tables) {
            for offset in (0..points).step_by(usize::from(CHUNK_POINTS)) {
                let count = (points - offset).min(CHUNK_POINTS);
                let Observation::Table(mut chunk) = report(
                    Request::ReadTable {
                        slot,
                        stage: CUSTOM_STAGE,
                        table,
                        offset,
                        count,
                    },
                    encoder,
                    &mut exchange,
                )?
                else {
                    return Err(correspondence());
                };
                stored.append(&mut chunk);
            }
        }
        Ok(Self {
            slot,
            budget,
            stored: Some(StoredMode {
                metadata,
                generator,
                tables,
            }),
        })
    }

    /// Re-read the same slot before writing metadata, settings and table chunks.
    /// The caller pins the device generation, holds exclusive access and sends
    /// each supplied frame once. A failed write or readback requires a new
    /// observation before retrying.
    pub fn apply_with_transport<E>(
        &self,
        target: &CompiledCustomMode,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<Self, CustomApplyError<E>> {
        let slot = self.slot;
        let current = Self::read_with_transport(slot, encoder, &mut exchange)
            .map_err(CustomApplyError::BeforeWrite)?;
        if &current != self {
            return Err(CustomApplyError::BaselineChanged(Box::new(current)));
        }
        if let Some(limit) = over_budget(target.generator().points, current.budget) {
            return Err(CustomApplyError::TargetExceedsBudget(limit));
        }
        if current.difference(target).is_none() {
            return Ok(current);
        }
        let mut write = |write, request| {
            report(request, encoder, &mut exchange)
                .map_err(|error| CustomApplyError::WriteUnconfirmed { write, error })
        };
        write(
            CustomWrite::Metadata,
            Request::WriteMetadata {
                slot,
                metadata: target.metadata(),
            },
        )?;
        write(
            CustomWrite::Generator,
            Request::WriteGenerator {
                slot,
                stage: CUSTOM_STAGE,
                generator: target.generator(),
            },
        )?;
        let chunk = usize::from(CHUNK_POINTS);
        for (table, count) in TABLES.into_iter().zip(target.generator().points) {
            let batches = target.table(table).chunks(chunk);
            for (offset, batch) in (0..count).step_by(chunk).zip(batches) {
                write(
                    CustomWrite::Table { table, offset },
                    Request::WriteTable {
                        slot,
                        stage: CUSTOM_STAGE,
                        table,
                        offset,
                        points: batch,
                    },
                )?;
            }
        }

        let observed = Self::read_with_transport(slot, encoder, exchange)
            .map_err(CustomApplyError::ReadbackUnconfirmed)?;
        if let Some(field) = observed.difference(target) {
            return Err(CustomApplyError::ReadbackMismatch {
                field,
                observed: Box::new(observed),
            });
        }
        Ok(observed)
    }

    fn difference(&self, target: &CompiledCustomMode) -> Option<CustomField> {
        let Some(stored) = &self.stored else {
            return Some(CustomField::Metadata);
        };
        if &stored.metadata != target.metadata() {
            return Some(CustomField::Metadata);
        }
        if !same_generator(&stored.generator, target.generator()) {
            return Some(CustomField::Generator);
        }
        TABLES
            .into_iter()
            .zip(&stored.tables)
            .find_map(|(table, observed)| {
                (!same_table(observed, target.table(table))).then_some(CustomField::Table(table))
            })
    }
}

fn over_budget(points: [u16; 3], budget: [u16; 3]) -> Option<TableLimit> {
    TABLES
        .into_iter()
        .zip(points)
        .zip(budget)
        .find_map(|((table, points), capacity)| {
            (points > capacity).then_some(TableLimit {
                table,
                points,
                capacity,
            })
        })
}

fn same_generator(left: &Generator, right: &Generator) -> bool {
    left.enabled == right.enabled
        && left.alternate_current == right.alternate_current
        && left.points == right.points
        && left.angles.map(f32::to_bits) == right.angles.map(f32::to_bits)
}

fn same_table(left: &[[f32; 2]], right: &[[f32; 2]]) -> bool {
    left.iter()
        .map(|point| point.map(f32::to_bits))
        .eq(right.iter().map(|point| point.map(f32::to_bits)))
}

fn report<E>(
    request: Request<'_>,
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Observation, CustomExchangeError<E>> {
    let sent = request
        .encode(encoder)
        .map_err(CustomExchangeError::Protocol)?;
    let received = exchange(&sent).map_err(CustomExchangeError::Transport)?;
    request
        .decode(&sent, &received)
        .map_err(CustomExchangeError::Protocol)
}

fn correspondence<E>() -> CustomExchangeError<E> {
    CustomExchangeError::Protocol(Error::Correspondence)
}
