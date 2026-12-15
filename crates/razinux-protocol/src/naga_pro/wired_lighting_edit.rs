//! Candidate slot 1 brightness change. Only the USB lab platform admits writes.
use super::{
    Error as CommandError, Query, Response,
    lighting::{Observation, ReadError, WIRED_SLOT_ONE_CONTEXT, read_slot_one},
    wired_edit::{ApplyError, ExchangeError, query, require_mode},
};
use crate::{
    frame25::{Protocol25Encoder, decode_reply},
    protocol25::CommandStatus,
};
use std::num::NonZeroU8;

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    InvalidObservation,
    UnknownRegion,
    PercentOutOfRange,
    Unchanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrightnessTarget {
    NagaPro,
    NagaProReceiver,
    ViperMini,
}

#[derive(Debug, PartialEq, Eq)]
pub struct WiredBrightnessEdit {
    target: BrightnessTarget,
    region: NonZeroU8,
    raw: u8,
    baseline: Observation,
    expected: Observation,
}

impl WiredBrightnessEdit {
    /// The reference floors percent × 255 / 100 to the nearest byte below.
    pub fn new(baseline: &Observation, region: NonZeroU8, percent: u8) -> Result<Self, PlanError> {
        Self::with_raw(
            BrightnessTarget::NagaPro,
            baseline,
            region,
            percent_to_raw(percent)?,
        )
    }

    pub fn new_receiver(
        baseline: &Observation,
        region: NonZeroU8,
        percent: u8,
    ) -> Result<Self, PlanError> {
        Self::with_raw(
            BrightnessTarget::NagaProReceiver,
            baseline,
            region,
            percent_to_raw(percent)?,
        )
    }

    /// The Viper Mini uses the all-regions selector for the slider write, but
    /// reads back the single Logo region observed on wired firmware 1.3.
    #[cfg(feature = "viper-lighting-write-lab")]
    pub fn new_viper_mini(baseline_raw: u8, percent: u8) -> Result<Self, PlanError> {
        use super::lighting::{BrightnessSample, Region};
        let logo = NonZeroU8::new(4).unwrap();
        let baseline = Observation {
            samples: vec![BrightnessSample {
                region: Region {
                    id: logo,
                    update_rate: 25,
                    data_type: 3,
                    array_x: 1,
                    array_y: 1,
                },
                raw: baseline_raw,
            }],
        };
        Self::with_raw(
            BrightnessTarget::ViperMini,
            &baseline,
            logo,
            percent_to_raw(percent)?,
        )
    }

    pub fn target(&self) -> BrightnessTarget {
        self.target
    }

    #[cfg(feature = "viper-lighting-write-lab")]
    pub fn baseline(&self) -> &Observation {
        &self.baseline
    }

    pub fn verifies(&self, observation: &Observation) -> bool {
        &self.expected == observation
    }

    /// Restore the exact previous byte, including values not representable by
    /// integer percentage input. Reject drift outside this transaction.
    pub fn restoration(&self, applied: &Observation) -> Result<Self, PlanError> {
        if !self.verifies(applied) {
            return Err(PlanError::InvalidObservation);
        }
        let previous = self
            .baseline
            .samples
            .iter()
            .find(|sample| sample.region.id == self.region)
            .expect("validated region");
        Self::with_raw(self.target, applied, self.region, previous.raw)
    }

    fn with_raw(
        target: BrightnessTarget,
        baseline: &Observation,
        region: NonZeroU8,
        raw: u8,
    ) -> Result<Self, PlanError> {
        if !baseline.is_valid() {
            return Err(PlanError::InvalidObservation);
        }
        let mut expected = baseline.clone();
        let sample = expected
            .samples
            .iter_mut()
            .find(|sample| sample.region.id == region)
            .ok_or(PlanError::UnknownRegion)?;
        if sample.raw == raw {
            return Err(PlanError::Unchanged);
        }
        sample.raw = raw;
        Ok(Self {
            target,
            region,
            raw,
            baseline: baseline.clone(),
            expected,
        })
    }

    /// Check the full baseline before sending at most one SET and require an
    /// independent full readback before reporting success.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    ) -> Result<Observation, ApplyError<E>> {
        if self.target == BrightnessTarget::NagaProReceiver {
            require_receiver_link(encoder, &mut exchange).map_err(ApplyError::BeforeWrite)?;
        }
        let firmware = query(Query::FirmwareVersion {}, encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?;
        let [major, minor] = match self.target {
            BrightnessTarget::NagaPro | BrightnessTarget::NagaProReceiver => [2, 1],
            BrightnessTarget::ViperMini => [1, 3],
        };
        if firmware != (Response::Firmware { major, minor }) {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        let current = read_in_context(self.target, encoder, &mut exchange)
            .map_err(ApplyError::BeforeWrite)?;
        if current != self.baseline {
            return Err(ApplyError::BaselineChanged);
        }

        let selector = match self.target {
            BrightnessTarget::NagaPro | BrightnessTarget::NagaProReceiver => self.region.get(),
            BrightnessTarget::ViperMini => 0,
        };
        let sent = encoder
            .encode([3, 0x0f, 0x04], &[1, selector, self.raw], None)
            .map_err(|error| {
                ApplyError::BeforeWrite(ExchangeError::Command(CommandError::Frame(error)))
            })?;
        let answered = exchange(&sent)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Transport(error)))?;
        let ack = decode_reply(&answered, &sent)
            .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Reply(error)))?;
        if ack.status != CommandStatus::Success {
            return Err(ApplyError::Unconfirmed(ExchangeError::Rejected(ack.status)));
        }
        let readback = read_in_context(self.target, encoder, &mut exchange)
            .map_err(ApplyError::Unconfirmed)?;
        if !self.verifies(&readback) {
            return Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        Ok(readback)
    }
}

fn percent_to_raw(percent: u8) -> Result<u8, PlanError> {
    if percent > 100 {
        return Err(PlanError::PercentOutOfRange);
    }
    Ok((u16::from(percent) * 255 / 100) as u8)
}

fn read_in_context<E>(
    target: BrightnessTarget,
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<Observation, ExchangeError<E>> {
    let receiver = target == BrightnessTarget::NagaProReceiver;
    if receiver {
        require_receiver_link(encoder, exchange)?;
    }
    let check = match target {
        BrightnessTarget::NagaPro => require_context,
        BrightnessTarget::NagaProReceiver => require_receiver_context,
        BrightnessTarget::ViperMini => require_mode,
    };
    check(encoder, exchange)?;
    let data =
        read_slot_one(|request| query(request, encoder, exchange)).map_err(
            |error| match error {
                ReadError::Query(error) => error,
                _ => ExchangeError::UnexpectedDeviceState,
            },
        )?;
    check(encoder, exchange)?;
    if receiver {
        require_receiver_link(encoder, exchange)?;
    }
    Ok(data)
}

pub(super) fn require_context<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<(), ExchangeError<E>> {
    require_naga_context(encoder, exchange, WIRED_SLOT_ONE_CONTEXT)
}

fn require_receiver_context<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<(), ExchangeError<E>> {
    let [mode, profile, (sideplate, _)] = WIRED_SLOT_ONE_CONTEXT;
    require_naga_context(
        encoder,
        exchange,
        [
            mode,
            profile,
            (sideplate, Response::Sideplate { status: 3 }),
        ],
    )
}

fn require_receiver_link<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
) -> Result<(), ExchangeError<E>> {
    if query(Query::ReceiverLink {}, encoder, exchange)? != (Response::ReceiverLink { raw: 1 }) {
        return Err(ExchangeError::UnexpectedDeviceState);
    }
    Ok(())
}

fn require_naga_context<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
    context: [(Query, Response); 3],
) -> Result<(), ExchangeError<E>> {
    for (request, expected) in context {
        if query(request, encoder, exchange)? != expected {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::naga_pro::lighting::{BrightnessSample, Region, brightness_percent};

    #[test]
    fn receiver_without_a_link_stops_before_querying_the_child_or_writing() {
        let wheel = NonZeroU8::new(1).unwrap();
        let baseline = Observation {
            samples: vec![BrightnessSample {
                region: Region {
                    id: wheel,
                    update_rate: 25,
                    data_type: 3,
                    array_x: 2,
                    array_y: 2,
                },
                raw: 191,
            }],
        };
        let edit = WiredBrightnessEdit::new_receiver(&baseline, wheel, 25).unwrap();
        let mut queries = 0;
        let outcome = edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
            queries += 1;
            assert_eq!(request[5..8], [1, 0, 0xb8]);
            // Correlated success carrying the measured inactive link value.
            let mut reply = *request;
            reply[0] = 2;
            Ok::<_, ()>(reply.to_vec())
        });
        assert_eq!(queries, 1);
        assert_eq!(
            outcome,
            Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState
            ))
        );
    }

    #[test]
    fn restoration_keeps_the_exact_original_byte_and_rejects_other_zone_drift() {
        let wheel = NonZeroU8::new(1).unwrap();
        let logo = NonZeroU8::new(4).unwrap();
        let baseline = Observation {
            samples: [(wheel, 2, 1), (logo, 11, 0)]
                .map(|(id, size, raw)| BrightnessSample {
                    region: Region {
                        id,
                        update_rate: 25,
                        data_type: 3,
                        array_x: size,
                        array_y: size,
                    },
                    raw,
                })
                .into(),
        };
        let edit = WiredBrightnessEdit::new(&baseline, wheel, 25).unwrap();
        assert_eq!(edit.raw, 63);
        assert_eq!(brightness_percent(edit.raw), 25);

        let restore = edit.restoration(&edit.expected).unwrap();
        assert_eq!(restore.raw, 1);
        assert_eq!(restore.expected, baseline);
        let mut changed = edit.expected.clone();
        changed.samples[1].raw = 5;
        assert_eq!(
            edit.restoration(&changed),
            Err(PlanError::InvalidObservation)
        );
        assert_eq!(
            WiredBrightnessEdit::new(&baseline, logo, 101),
            Err(PlanError::PercentOutOfRange)
        );
        assert_eq!(
            WiredBrightnessEdit::new(&baseline, logo, 0),
            Err(PlanError::Unchanged)
        );
    }
}
