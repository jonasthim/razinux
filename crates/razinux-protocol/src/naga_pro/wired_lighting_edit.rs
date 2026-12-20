//! Candidate slot 1 brightness edits with scoped write admission in the platform.
use super::{
    Error as CommandError, Query, Response, effects,
    lighting::{
        BrightnessSample, Observation, ReadError, WIRED_SLOT_ONE_CONTEXT,
        read_brightness_selectors, read_slot_one,
    },
    wired_edit::{ApplyError, ExchangeError, query, require_mode},
};
use crate::{
    frame25::{Protocol25Encoder, decode_reply},
    protocol25::CommandStatus,
};
use serde::{Deserialize, Serialize};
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
    #[cfg(feature = "naga-wired-brightness-trial")]
    NagaProWheelTrial,
    NagaProReceiver,
    ViperMini,
}

impl BrightnessTarget {
    fn uses_paired_readback(self) -> bool {
        match self {
            Self::NagaPro => true,
            #[cfg(feature = "naga-wired-brightness-trial")]
            Self::NagaProWheelTrial => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrightnessSelection {
    Zone(NonZeroU8),
    AllZones,
}

impl BrightnessSelection {
    pub fn includes(self, region: NonZeroU8) -> bool {
        match self {
            Self::Zone(selected) => selected == region,
            Self::AllZones => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BrightnessWrite {
    selection: BrightnessSelection,
    raw: u8,
}

impl BrightnessWrite {
    fn apply(self, observation: &mut Observation) -> Result<(), PlanError> {
        let mut matched = false;
        for sample in &mut observation.samples {
            if self.selection.includes(sample.region.id) {
                sample.raw = self.raw;
                matched = true;
            }
        }
        if matched {
            Ok(())
        } else {
            Err(PlanError::UnknownRegion)
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct WiredBrightnessEdit {
    target: BrightnessTarget,
    writes: Vec<BrightnessWrite>,
    verify_effects: bool,
    #[cfg(feature = "naga-wired-brightness-trial")]
    restoring: bool,
    baseline: Observation,
    expected: Observation,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BrightnessReadback {
    Stored,
    LiveAndStored,
}

pub(super) struct Readback {
    pub brightness: Observation,
    pub(super) live_brightness: Option<Observation>,
    pub effects: Option<Vec<effects::RegionEffects>>,
}

impl WiredBrightnessEdit {
    /// The reference floors percent × 255 / 100 to the nearest byte below.
    pub fn new(baseline: &Observation, region: NonZeroU8, percent: u8) -> Result<Self, PlanError> {
        Self::with_raw(
            BrightnessTarget::NagaPro,
            baseline,
            BrightnessSelection::Zone(region),
            percent_to_raw(percent)?,
        )
    }

    /// Use the reference percentage conversion on the measured wheel zone.
    /// Preserve the original raw wheel byte for restoration.
    #[cfg(feature = "naga-wired-brightness-trial")]
    pub fn new_wired_wheel_trial(
        baseline: &Observation,
        region: NonZeroU8,
        percent: u8,
    ) -> Result<Self, PlanError> {
        if region != NonZeroU8::MIN {
            return Err(PlanError::UnknownRegion);
        }
        if !Self::supports_wired_wheel_baseline(baseline) {
            return Err(PlanError::InvalidObservation);
        }
        Self::with_raw(
            BrightnessTarget::NagaProWheelTrial,
            baseline,
            BrightnessSelection::Zone(region),
            percent_to_raw(percent)?,
        )
    }

    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    pub fn supports_wired_wheel_baseline(baseline: &Observation) -> bool {
        let [wheel, logo, backlight] = baseline.samples.as_slice() else {
            return false;
        };
        baseline.is_valid()
            && wheel.region.id.get() == 1
            && logo.region.id.get() == 4
            && backlight.region.id.get() == 5
    }

    pub fn new_all_zones(baseline: &Observation, percent: u8) -> Result<Self, PlanError> {
        Self::with_raw(
            BrightnessTarget::NagaPro,
            baseline,
            BrightnessSelection::AllZones,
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
            BrightnessSelection::Zone(region),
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
            BrightnessSelection::Zone(logo),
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

    pub fn expected_observation(&self) -> &Observation {
        &self.expected
    }

    /// Restore the exact previous byte, including values not representable by
    /// integer percentage input. Reject drift outside this transaction.
    pub fn restoration(&self, applied: &Observation) -> Result<Self, PlanError> {
        if !self.verifies(applied) {
            return Err(PlanError::InvalidObservation);
        }
        let writes = self
            .baseline
            .samples
            .iter()
            .zip(&applied.samples)
            .filter(|(previous, current)| previous.raw != current.raw)
            .map(|(previous, _)| BrightnessWrite {
                selection: BrightnessSelection::Zone(previous.region.id),
                raw: previous.raw,
            })
            .collect();
        Ok(Self {
            target: self.target,
            writes,
            verify_effects: self.verify_effects,
            #[cfg(feature = "naga-wired-brightness-trial")]
            restoring: true,
            baseline: applied.clone(),
            expected: self.baseline.clone(),
        })
    }

    fn with_raw(
        target: BrightnessTarget,
        baseline: &Observation,
        selection: BrightnessSelection,
        raw: u8,
    ) -> Result<Self, PlanError> {
        if !baseline.is_valid() || baseline.samples.is_empty() {
            return Err(PlanError::InvalidObservation);
        }
        let write = BrightnessWrite { selection, raw };
        let mut expected = baseline.clone();
        write.apply(&mut expected)?;
        if expected == *baseline {
            return Err(PlanError::Unchanged);
        }
        Ok(Self {
            target,
            writes: vec![write],
            verify_effects: target.uses_paired_readback()
                || selection == BrightnessSelection::AllZones,
            #[cfg(feature = "naga-wired-brightness-trial")]
            restoring: false,
            baseline: baseline.clone(),
            expected,
        })
    }

    /// Check the full baseline before writing. Confirm each step independently
    /// before continuing with a multi-zone restoration.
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
            #[cfg(feature = "naga-wired-brightness-trial")]
            BrightnessTarget::NagaProWheelTrial => [2, 1],
            BrightnessTarget::ViperMini => [1, 3],
        };
        if firmware != (Response::Firmware { major, minor }) {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        let verify = if self.target.uses_paired_readback() {
            BrightnessReadback::LiveAndStored
        } else {
            BrightnessReadback::Stored
        };
        let current = read_in_context(
            self.target,
            self.verify_effects,
            verify,
            encoder,
            &mut exchange,
        )
        .map_err(ApplyError::BeforeWrite)?;
        if current.brightness != self.baseline {
            return Err(ApplyError::BaselineChanged);
        }
        #[cfg(feature = "naga-wired-brightness-trial")]
        if self.target == BrightnessTarget::NagaProWheelTrial
            && !current
                .effects
                .as_deref()
                .is_some_and(verified_trial_effects)
        {
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }
        if let Some(live) = &current.live_brightness
            && live
                .samples
                .iter()
                .zip(&current.brightness.samples)
                .any(|(live, slot)| {
                    self.writes.iter().any(|write| {
                        if live.raw == slot.raw || !write.selection.includes(slot.region.id) {
                            return false;
                        }
                        #[cfg(feature = "naga-wired-brightness-trial")]
                        if self.target == BrightnessTarget::NagaProWheelTrial
                            && self.restoring
                            && live.raw == write.raw
                        {
                            // Recover when the trial changed the stored wheel
                            // byte but the original live byte was retained.
                            return false;
                        }
                        true
                    })
                })
        {
            // Restoring this draft writes stored bytes. Only edit regions
            // whose original live bytes can also be restored by that route.
            return Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState,
            ));
        }

        let mut expected = current.brightness;
        let mut expected_live = current.live_brightness;
        let mut readback = expected.clone();
        for (index, &write) in self.writes.iter().enumerate() {
            write
                .apply(&mut expected)
                .expect("validated brightness plan");
            if let Some(live) = &mut expected_live {
                write
                    .apply(live)
                    .expect("validated live brightness regions");
            }
            let selector = match (self.target, write.selection) {
                (BrightnessTarget::ViperMini, _) | (_, BrightnessSelection::AllZones) => 0,
                (_, BrightnessSelection::Zone(region)) => region.get(),
            };
            let sent = encoder
                .encode([3, 0x0f, 0x04], &[1, selector, write.raw], None)
                .map_err(|error| {
                    let failure = ExchangeError::Command(CommandError::Frame(error));
                    if index == 0 {
                        ApplyError::BeforeWrite(failure)
                    } else {
                        ApplyError::Unconfirmed(failure)
                    }
                })?;
            let reply = exchange(&sent)
                .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Transport(error)))?;
            let ack = decode_reply(&reply, &sent)
                .map_err(|error| ApplyError::Unconfirmed(ExchangeError::Reply(error)))?;
            if ack.status != CommandStatus::Success {
                return Err(ApplyError::Unconfirmed(ExchangeError::Rejected(ack.status)));
            }
            let observed = read_in_context(
                self.target,
                self.verify_effects,
                verify,
                encoder,
                &mut exchange,
            )
            .map_err(ApplyError::Unconfirmed)?;
            if observed.brightness != expected
                || observed.live_brightness != expected_live
                || observed.effects != current.effects
            {
                return Err(ApplyError::Unconfirmed(
                    ExchangeError::UnexpectedDeviceState,
                ));
            }
            readback = observed.brightness;
        }
        Ok(readback)
    }
}

#[cfg(feature = "naga-wired-brightness-trial")]
fn verified_trial_effects(effects: &[effects::RegionEffects]) -> bool {
    use super::wired_effect_edit::FirmwareEffect;
    let [wheel, logo, backlight] = effects else {
        return false;
    };
    [(wheel, 1), (logo, 4), (backlight, 5)]
        .into_iter()
        .all(|(sample, region)| {
            sample.region.id.get() == region && sample.selector_zero == sample.selector_one
        })
        && matches!(
            FirmwareEffect::parse(&wheel.selector_one),
            Some(FirmwareEffect::Static(_))
        )
        && FirmwareEffect::parse(&logo.selector_one) == Some(FirmwareEffect::Off)
        && FirmwareEffect::parse(&backlight.selector_one) == Some(FirmwareEffect::Spectrum)
}

fn percent_to_raw(percent: u8) -> Result<u8, PlanError> {
    if percent > 100 {
        return Err(PlanError::PercentOutOfRange);
    }
    Ok((u16::from(percent) * 255 / 100) as u8)
}

pub(super) fn read_in_context<E, F>(
    target: BrightnessTarget,
    verify_effects: bool,
    brightness_readback: BrightnessReadback,
    encoder: &mut Protocol25Encoder,
    exchange: &mut F,
) -> Result<Readback, ExchangeError<E>>
where
    F: FnMut(&[u8; 90]) -> Result<Vec<u8>, E>,
{
    let receiver = target == BrightnessTarget::NagaProReceiver;
    if receiver {
        require_receiver_link(encoder, exchange)?;
    }
    let check_slot = match target {
        BrightnessTarget::NagaPro => require_context,
        #[cfg(feature = "naga-wired-brightness-trial")]
        BrightnessTarget::NagaProWheelTrial => require_context,
        BrightnessTarget::NagaProReceiver => require_receiver_context,
        BrightnessTarget::ViperMini => require_mode,
    };
    let check = |encoder: &mut Protocol25Encoder, exchange: &mut F| {
        check_slot(encoder, exchange)?;
        if brightness_readback == BrightnessReadback::LiveAndStored
            && query(Query::ExtendedFirmwareVersion {}, encoder, exchange)?
                != (Response::ExtendedFirmware {
                    major: 2,
                    minor: 1,
                    internal: 0,
                    reserved: 0,
                })
        {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
        Ok(())
    };
    check(encoder, exchange)?;
    let (data, live_brightness) = match brightness_readback {
        BrightnessReadback::Stored => {
            read_slot_one(|request| query(request, encoder, exchange)).map(|data| (data, None))
        }
        BrightnessReadback::LiveAndStored => {
            read_brightness_selectors(|request| query(request, encoder, exchange)).map(|rows| {
                let (stored, live) = rows
                    .into_iter()
                    .map(|row| {
                        (
                            BrightnessSample {
                                region: row.region,
                                raw: row.slot_one,
                            },
                            BrightnessSample {
                                region: row.region,
                                raw: row.live,
                            },
                        )
                    })
                    .unzip();
                (
                    Observation { samples: stored },
                    Some(Observation { samples: live }),
                )
            })
        }
    }
    .map_err(|error| match error {
        ReadError::Query(error) => error,
        _ => ExchangeError::UnexpectedDeviceState,
    })?;
    let effects = if verify_effects {
        let observed = effects::read(|request| query(request, encoder, exchange)).map_err(
            |error| match error {
                effects::ReadError::Query(error) => error,
                _ => ExchangeError::UnexpectedDeviceState,
            },
        )?;
        let read_regions = data.samples.iter().map(|sample| sample.region);
        if !read_regions.eq(observed.iter().map(|sample| sample.region)) {
            return Err(ExchangeError::UnexpectedDeviceState);
        }
        Some(observed)
    } else {
        None
    };
    check(encoder, exchange)?;
    if receiver {
        require_receiver_link(encoder, exchange)?;
    }
    Ok(Readback {
        brightness: data,
        live_brightness,
        effects,
    })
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

    // Geometry, starting brightness and effects from the wired firmware 2.1
    // getter receipts in docs/research/naga-lighting.md. SET behaviour is synthetic.
    const REGIONS: [u8; 15] = [1, 25, 3, 2, 2, 4, 25, 3, 11, 11, 5, 25, 3, 11, 11];
    const ORIGINAL: [u8; 3] = [191, 191, 0];

    struct SimulatedLighting {
        brightness: [u8; 3],
        live_brightness: [u8; 3],
        effect_ids: [u8; 3],
        writes: Vec<[u8; 3]>,
    }

    impl SimulatedLighting {
        fn new(brightness: [u8; 3]) -> Self {
            Self {
                brightness,
                live_brightness: brightness,
                effect_ids: [0, 0, 3],
                writes: Vec::new(),
            }
        }

        fn observe(&self) -> Observation {
            let regions = crate::naga_pro::lighting::decode_regions(&REGIONS).unwrap();
            Observation {
                samples: regions
                    .into_iter()
                    .zip(self.brightness)
                    .map(|(region, raw)| BrightnessSample { region, raw })
                    .collect(),
            }
        }

        fn exchange(&mut self, request: &[u8; 90]) -> Result<Vec<u8>, ()> {
            let region_index = |region| [1, 4, 5].into_iter().position(|id| id == region).unwrap();
            let payload = match (request[6], request[7]) {
                (0, 0x81) => vec![2, 1],
                (0, 0x87) => vec![2, 1, 0, 0],
                (0, 0x84) => vec![0, 0],
                (0, 0xb9) => vec![4],
                (5, 0x84) => vec![1],
                (0x0f, 0x80) => REGIONS.to_vec(),
                (0x0f, 0x81) => vec![request[8], 0, 1, 2, 3, 5, 8],
                (0x0f, 0x82) => {
                    let region = request[9];
                    vec![
                        0,
                        region,
                        self.effect_ids[region_index(region)],
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    ]
                }
                (0x0f, 0x84) => {
                    let [selector, region] = request[8..10].try_into().unwrap();
                    let bank = match selector {
                        0 => self.live_brightness,
                        1 => self.brightness,
                        other => panic!("Unexpected brightness selector {other}"),
                    };
                    vec![selector, region, bank[region_index(region)]]
                }
                (0x0f, 0x04) => {
                    let [slot, selector, raw] = request[8..11].try_into().unwrap();
                    assert_eq!(slot, 1);
                    self.writes.push([slot, selector, raw]);
                    if selector == 0 {
                        self.brightness.fill(raw);
                        self.live_brightness.fill(raw);
                    } else {
                        let index = region_index(selector);
                        self.brightness[index] = raw;
                        self.live_brightness[index] = raw;
                    }
                    vec![slot, selector, raw]
                }
                _ => panic!("unexpected lighting report {:02x?}", &request[5..11]),
            };
            let mut reply = *request;
            reply[0] = 2;
            reply[5] = payload.len().try_into().unwrap();
            reply[8..88].fill(0);
            reply[8..8 + payload.len()].copy_from_slice(&payload);
            reply[88] = reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
            Ok(reply.to_vec())
        }

        #[cfg(feature = "naga-wired-brightness-trial")]
        fn exchange_with_blue_wheel(&mut self, request: &[u8; 90]) -> Result<Vec<u8>, ()> {
            let mut answer = self.exchange(request)?;
            if request[6..8] == [0x0f, 0x82] && request[9] == 1 {
                // The exact Static reply accepted in the earlier wired effect trial.
                answer[8..20].copy_from_slice(&[0, 1, 1, 0, 0, 1, 0x24, 0x68, 0xac, 0, 0, 0]);
                answer[88] = answer[2..88].iter().fold(0, |sum, byte| sum ^ byte);
            }
            Ok(answer)
        }
    }

    #[test]
    fn all_zones_uses_one_reference_set_and_restores_each_changed_zone() {
        for (percent, expected_raw, expected_restore) in [
            (0, 0, vec![[1, 1, 191], [1, 4, 191]]),
            (25, 63, vec![[1, 1, 191], [1, 4, 191], [1, 5, 0]]),
        ] {
            let mut device = SimulatedLighting::new(ORIGINAL);
            let mut encoder = Protocol25Encoder::default();
            let baseline = device.observe();
            let edit = WiredBrightnessEdit::new_all_zones(&baseline, percent).unwrap();
            let applied = edit
                .apply_with_transport(&mut encoder, |request| device.exchange(request))
                .unwrap();
            assert_eq!(device.writes, [[1, 0, expected_raw]]);
            assert_eq!(device.brightness, [expected_raw; 3]);
            assert_eq!(device.live_brightness, [expected_raw; 3]);

            device.writes.clear();
            let restore = edit.restoration(&applied).unwrap();
            let restored = restore
                .apply_with_transport(&mut encoder, |request| device.exchange(request))
                .unwrap();
            assert_eq!(device.writes, expected_restore);
            assert_eq!(restored, baseline);
            assert_eq!(device.live_brightness, ORIGINAL);
            assert_eq!(device.effect_ids, [0, 0, 3]);
        }
    }

    #[test]
    fn all_zone_edit_rejects_stale_raw_baseline_and_partial_state() {
        let mut device = SimulatedLighting::new(ORIGINAL);
        let mut encoder = Protocol25Encoder::default();
        let edit = WiredBrightnessEdit::new_all_zones(&device.observe(), 25).unwrap();
        device.brightness[1] = 190;
        device.live_brightness[1] = 190;
        assert_eq!(
            edit.apply_with_transport(&mut encoder, |request| device.exchange(request)),
            Err(ApplyError::BaselineChanged)
        );
        assert!(device.writes.is_empty());

        device.brightness = ORIGINAL;
        device.live_brightness = ORIGINAL;
        let result = edit.apply_with_transport(&mut encoder, |request| {
            let reply = device.exchange(request);
            if request[6..8] == [0x0f, 0x04] {
                device.brightness[2] = 0;
            }
            reply
        });
        assert_eq!(
            result,
            Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState
            ))
        );
        assert_eq!(device.writes, [[1, 0, 63]]);
    }

    #[test]
    fn all_zone_restore_stops_after_first_unconfirmed_change() {
        let mut device = SimulatedLighting::new([63; 3]);
        let mut encoder = Protocol25Encoder::default();
        let baseline = SimulatedLighting::new(ORIGINAL).observe();
        let restore = WiredBrightnessEdit::new_all_zones(&baseline, 25)
            .unwrap()
            .restoration(&device.observe())
            .unwrap();
        let result = restore.apply_with_transport(&mut encoder, |request| {
            let reply = device.exchange(request);
            if request[6..8] == [0x0f, 0x04] {
                device.effect_ids[2] = 0;
            }
            reply
        });
        assert_eq!(
            result,
            Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState
            ))
        );
        assert_eq!(device.writes, [[1, 1, 191]]);
        assert_eq!(device.brightness, [191, 63, 63]);
    }

    #[test]
    fn single_zone_apply_and_restore_preserve_other_live_and_stored_values() {
        let mut device = SimulatedLighting::new(ORIGINAL);
        device.live_brightness[1] = 63;
        let initial_live = device.live_brightness;
        let baseline = device.observe();
        let edit = WiredBrightnessEdit::new(&baseline, NonZeroU8::MIN, 50).unwrap();
        let mut encoder = Protocol25Encoder::default();
        let applied = edit
            .apply_with_transport(&mut encoder, |request| device.exchange(request))
            .unwrap();
        assert_eq!(device.brightness, [127, 191, 0]);
        assert_eq!(device.live_brightness, [127, 63, 0]);
        let restored = edit
            .restoration(&applied)
            .unwrap()
            .apply_with_transport(&mut encoder, |request| device.exchange(request))
            .unwrap();
        assert_eq!(device.writes, [[1, 1, 127], [1, 1, 191]]);
        assert_eq!(restored, baseline);
        assert_eq!(device.live_brightness, initial_live);
    }

    #[test]
    fn an_edit_that_cannot_restore_the_original_live_byte_stops_before_writing() {
        let mut device = SimulatedLighting::new(ORIGINAL);
        device.live_brightness[0] = 63;
        let edit = WiredBrightnessEdit::new(&device.observe(), NonZeroU8::MIN, 50).unwrap();
        let result = edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
            device.exchange(request)
        });
        assert!(device.writes.is_empty());
        assert_eq!(
            result,
            Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState
            ))
        );
    }

    #[test]
    fn single_zone_acknowledgement_cannot_confirm_missing_live_change_or_collateral_changes() {
        let faults: [fn(&mut SimulatedLighting); 3] = [
            |device| device.live_brightness[0] = ORIGINAL[0],
            |device| device.live_brightness[1] = 25,
            |device| device.effect_ids[2] = 0,
        ];
        for fault in faults {
            let mut device = SimulatedLighting::new(ORIGINAL);
            let edit = WiredBrightnessEdit::new(&device.observe(), NonZeroU8::MIN, 25).unwrap();
            let result = edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
                let reply = device.exchange(request);
                if request[6..8] == [0x0f, 0x04] {
                    fault(&mut device);
                }
                reply
            });
            assert_eq!(device.writes, [[1, 1, 63]]);
            assert_eq!(device.brightness, [63, 191, 0]);
            assert_eq!(
                result,
                Err(ApplyError::Unconfirmed(
                    ExchangeError::UnexpectedDeviceState
                ))
            );
        }
    }

    #[cfg(feature = "naga-wired-brightness-trial")]
    #[test]
    fn wired_trial_requires_static_wheel_and_restores_exactly() {
        let wheel = NonZeroU8::MIN;
        let mut device = SimulatedLighting::new(ORIGINAL);
        let baseline = device.observe();
        let mut encoder = Protocol25Encoder::default();
        let edit = WiredBrightnessEdit::new_wired_wheel_trial(&baseline, wheel, 50).unwrap();
        assert_eq!(edit.target(), BrightnessTarget::NagaProWheelTrial);
        assert_eq!(
            edit.apply_with_transport(&mut encoder, |request| device.exchange(request)),
            Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState
            ))
        );
        assert!(device.writes.is_empty());

        let mut exchange = |request: &[u8; 90]| device.exchange_with_blue_wheel(request);
        let applied = edit
            .apply_with_transport(&mut encoder, &mut exchange)
            .unwrap();
        assert_eq!(applied.samples[0].raw, 127);
        let restore = edit.restoration(&applied).unwrap();
        assert_eq!(
            restore
                .apply_with_transport(&mut encoder, &mut exchange)
                .unwrap(),
            baseline
        );
        assert_eq!(device.writes, [[1, 1, 127], [1, 1, 191]]);
        assert_eq!(device.live_brightness, ORIGINAL);
    }

    #[cfg(feature = "naga-wired-brightness-trial")]
    #[test]
    fn wired_trial_can_restore_a_stored_only_change_without_retrying_it() {
        let mut device = SimulatedLighting::new(ORIGINAL);
        let baseline = device.observe();
        let mut encoder = Protocol25Encoder::default();
        let edit =
            WiredBrightnessEdit::new_wired_wheel_trial(&baseline, NonZeroU8::MIN, 50).unwrap();
        let result = edit.apply_with_transport(&mut encoder, |request| {
            let reply = device.exchange_with_blue_wheel(request);
            if request[6..8] == [0x0f, 0x04] {
                device.live_brightness[0] = ORIGINAL[0];
            }
            reply
        });
        assert_eq!(
            result,
            Err(ApplyError::Unconfirmed(
                ExchangeError::UnexpectedDeviceState
            ))
        );
        assert_eq!(device.writes, [[1, 1, 127]]);
        let restore = edit.restoration(&device.observe()).unwrap();
        let restored = restore
            .apply_with_transport(&mut encoder, |request| {
                device.exchange_with_blue_wheel(request)
            })
            .unwrap();
        assert_eq!(restored, baseline);
        assert_eq!(device.writes, [[1, 1, 127], [1, 1, 191]]);
        assert_eq!(device.live_brightness, ORIGINAL);
    }

    #[cfg(feature = "naga-wired-brightness-trial")]
    #[test]
    fn wired_trial_rejects_other_zones_values_and_unmeasured_context() {
        let wheel = NonZeroU8::MIN;
        let logo = NonZeroU8::new(4).unwrap();
        let mut baseline = SimulatedLighting::new(ORIGINAL).observe();
        assert_eq!(
            WiredBrightnessEdit::new_wired_wheel_trial(&baseline, logo, 50),
            Err(PlanError::UnknownRegion)
        );
        assert_eq!(
            WiredBrightnessEdit::new_wired_wheel_trial(&baseline, wheel, 101),
            Err(PlanError::PercentOutOfRange)
        );
        baseline.samples[1].region.id = NonZeroU8::new(6).unwrap();
        assert_eq!(
            WiredBrightnessEdit::new_wired_wheel_trial(&baseline, wheel, 50),
            Err(PlanError::InvalidObservation)
        );
    }

    #[cfg(feature = "naga-wired-brightness-trial")]
    #[test]
    fn wired_trial_only_allows_a_divergent_live_byte_during_exact_restore() {
        let mut device = SimulatedLighting::new([127, 191, 0]);
        device.live_brightness[0] = 191;
        let edit =
            WiredBrightnessEdit::new_wired_wheel_trial(&device.observe(), NonZeroU8::MIN, 75)
                .unwrap();
        let result = edit.apply_with_transport(&mut Protocol25Encoder::default(), |request| {
            device.exchange_with_blue_wheel(request)
        });
        assert_eq!(
            result,
            Err(ApplyError::BeforeWrite(
                ExchangeError::UnexpectedDeviceState
            ))
        );
        assert!(device.writes.is_empty());
    }

    #[cfg(feature = "naga-wired-brightness-trial")]
    #[test]
    fn wired_trial_preserves_all_zero_and_custom_untouched_baselines() {
        // Both selectors reported all zero on the connected mouse after the
        // previous physical trial. The mixed case is an authored fixture.
        for original in [[0, 0, 0], [64, 87, 201]] {
            let mut device = SimulatedLighting::new(original);
            let baseline = device.observe();
            let edit =
                WiredBrightnessEdit::new_wired_wheel_trial(&baseline, NonZeroU8::MIN, 25).unwrap();
            let mut encoder = Protocol25Encoder::default();
            let applied = edit
                .apply_with_transport(&mut encoder, |request| {
                    device.exchange_with_blue_wheel(request)
                })
                .unwrap();
            assert_eq!(device.brightness, [63, original[1], original[2]]);
            assert_eq!(device.live_brightness, [63, original[1], original[2]]);
            let restored = edit
                .restoration(&applied)
                .unwrap()
                .apply_with_transport(&mut encoder, |request| {
                    device.exchange_with_blue_wheel(request)
                })
                .unwrap();
            assert_eq!(restored, baseline);
            assert_eq!(device.brightness, original);
            assert_eq!(device.live_brightness, original);
        }
    }

    #[cfg(feature = "naga-wired-brightness-trial")]
    #[test]
    fn wired_trial_replays_every_percent_and_restores_nonrepresentable_raw_in_custom_static() {
        // The vendor conversion was replayed for every integer percentage. The
        // custom cyan effect bytes come from the physical RGB readback. The
        // other wheel brightness states are authored lab cases.
        for percent in 0..=100 {
            let mut device = SimulatedLighting::new([189, 191, 0]);
            let baseline = device.observe();
            let edit =
                WiredBrightnessEdit::new_wired_wheel_trial(&baseline, NonZeroU8::MIN, percent)
                    .unwrap();
            let mut encoder = Protocol25Encoder::default();
            let mut exchange = |request: &[u8; 90]| -> Result<Vec<u8>, ()> {
                let mut reply = device.exchange_with_blue_wheel(request)?;
                if request[6..8] == [0x0f, 0x82] && request[9] == 1 {
                    reply[14..17].copy_from_slice(&[0x5c, 0xe1, 0xe6]);
                    reply[88] = reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
                }
                Ok(reply)
            };
            let applied = edit
                .apply_with_transport(&mut encoder, &mut exchange)
                .unwrap();
            let raw = (u16::from(percent) * 255 / 100) as u8;
            assert_eq!(applied.samples[0].raw, raw);
            let restored = edit
                .restoration(&applied)
                .unwrap()
                .apply_with_transport(&mut encoder, &mut exchange)
                .unwrap();
            assert_eq!(restored, baseline);
            assert_eq!(device.writes, [[1, 1, raw], [1, 1, 189]]);
            assert_eq!(device.live_brightness, [189, 191, 0]);
        }
    }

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
        assert_eq!(edit.writes[0].raw, 63);
        assert_eq!(brightness_percent(edit.writes[0].raw), 25);

        let restore = edit.restoration(&edit.expected).unwrap();
        assert_eq!(restore.writes[0].raw, 1);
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
