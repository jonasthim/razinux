#![cfg(any(
    feature = "naga-lighting-write-lab",
    feature = "naga-wired-wheel-lighting-trial"
))]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::{
        wired_edit::{ApplyError, ExchangeError},
        wired_effect_edit::{FirmwareEffect, PlanError, WiredEffectEdit, WiredEffectSnapshot},
    },
    protocol25::CommandStatus,
};
use serde::Deserialize;
use std::num::NonZeroU8;

#[derive(Deserialize)]
struct CapturedExchange {
    request: String,
    reply: String,
}

#[derive(Deserialize)]
struct SetTrace {
    region: NonZeroU8,
    writes: Vec<String>,
}

fn decode(hex: &str) -> [u8; 90] {
    let mut bytes = [0; 90];
    assert_eq!(hex.len(), bytes.len() * 2);
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * index..2 * index + 2], 16).unwrap();
    }
    bytes
}

#[derive(Clone, Copy)]
enum Fault {
    None,
    Unchanged,
    CollateralBrightness,
    CollateralEffect,
    WrongSelector,
    Refused,
}

struct LightingLab {
    effects: Vec<([u8; 90], [u8; 90])>,
    brightness: [u8; 3],
    live_brightness: [u8; 3],
    extended_firmware: [u8; 4],
    writes: Vec<[u8; 90]>,
    fault: Fault,
}

impl LightingLab {
    fn new(fault: Fault) -> Self {
        // Getter replies were captured on the physical wired mouse. Changes and
        // write acknowledgements below are deliberately supplied by the lab.
        let captured: Vec<CapturedExchange> =
            serde_json::from_str(include_str!("fixtures/naga-wired-effects.json")).unwrap();
        Self {
            effects: captured
                .iter()
                .map(|exchange| (decode(&exchange.request), decode(&exchange.reply)))
                .collect(),
            brightness: [191, 191, 0],
            live_brightness: [191, 191, 0],
            extended_firmware: [2, 1, 0, 0],
            writes: Vec::new(),
            fault,
        }
    }

    fn exchange(&mut self, request: &[u8; 90]) -> Result<Vec<u8>, ()> {
        let region_index = |region| [1, 4, 5].into_iter().position(|id| id == region).unwrap();
        let mut status = 2;
        let payload = match (request[6], request[7]) {
            (0, 0x81) => vec![2, 1],
            (0, 0x87) => self.extended_firmware.to_vec(),
            (0, 0x84) => vec![0, 0],
            (0, 0xb9) => vec![4],
            (5, 0x84) => vec![1],
            (0x0f, 0x80..=0x82) => {
                let (_, reply) = self
                    .effects
                    .iter()
                    .find(|(sent, _)| sent[5..88] == request[5..88])
                    .unwrap();
                reply[8..8 + usize::from(reply[5])].to_vec()
            }
            (0x0f, 0x84) => {
                let bank = match request[8] {
                    0 => self.live_brightness,
                    1 => self.brightness,
                    selector => panic!("Unexpected brightness selector {selector}"),
                };
                vec![request[8], request[9], bank[region_index(request[9])]]
            }
            (0x0f, 0x02) => {
                assert_eq!(request[8], 1);
                assert!([6, 9].contains(&request[5]));
                self.writes.push(*request);
                if matches!(self.fault, Fault::Refused) {
                    status = 5;
                } else if !matches!(self.fault, Fault::Unchanged) {
                    for (sent, reply) in self.effects.iter_mut() {
                        if sent[7] == 0x82
                            && sent[9] == request[9]
                            && !(matches!(self.fault, Fault::WrongSelector) && sent[8] == 1)
                        {
                            reply[10..20].fill(0);
                            let changes = &request[10..8 + usize::from(request[5])];
                            reply[10..10 + changes.len()].copy_from_slice(changes);
                        }
                    }
                    if matches!(self.fault, Fault::CollateralBrightness) {
                        self.brightness[1] = 0;
                    }
                    if matches!(self.fault, Fault::CollateralEffect) {
                        self.effects
                            .iter_mut()
                            .filter(|(sent, _)| sent[7] == 0x82 && sent[9] == 4)
                            .for_each(|(_, reply)| reply[10] = 3);
                    }
                }
                request[8..8 + usize::from(request[5])].to_vec()
            }
            _ => panic!("Unexpected lighting command {:02x?}", &request[5..11]),
        };
        let mut reply = *request;
        reply[0] = status;
        reply[5] = payload.len().try_into().unwrap();
        reply[8..88].fill(0);
        reply[8..8 + payload.len()].copy_from_slice(&payload);
        reply[88] = reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
        Ok(reply.to_vec())
    }
}

#[test]
fn each_region_matches_the_reference_and_restores_its_original_effect() {
    let traces: Vec<SetTrace> =
        serde_json::from_str(include_str!("fixtures/naga-wired-firmware-effect-set.json")).unwrap();
    for trace in traces {
        let mut lab = LightingLab::new(Fault::None);
        let mut encoder = Protocol25Encoder::default();
        let mut send = |request: &[u8; 90]| lab.exchange(request);
        let baseline = WiredEffectSnapshot::read(&mut encoder, &mut send).unwrap();
        let edit = WiredEffectEdit::new(
            &baseline,
            trace.region,
            FirmwareEffect::Static([36, 104, 172]),
        )
        .unwrap();
        let applied = edit.apply_with_transport(&mut encoder, &mut send).unwrap();
        assert_ne!(applied, baseline);
        let restore = edit.restoration(&applied).unwrap();
        let restored = restore.apply_with_transport(&mut encoder, send).unwrap();
        assert_eq!(restored, baseline);
        assert_eq!(lab.writes.len(), trace.writes.len());
        for (request, captured) in lab.writes.iter().zip(trace.writes) {
            let mut reference = decode(&captured);
            reference[1] = request[1];
            assert_eq!(request, &reference);
        }
    }
}

#[test]
fn no_write_follows_a_stale_baseline_or_unsupported_restore() {
    let mut lab = LightingLab::new(Fault::None);
    let mut encoder = Protocol25Encoder::default();
    let baseline =
        WiredEffectSnapshot::read(&mut encoder, |request| lab.exchange(request)).unwrap();
    assert_eq!(
        WiredEffectEdit::new(&baseline, NonZeroU8::MIN, FirmwareEffect::Off),
        Err(PlanError::Unchanged)
    );
    let edit = WiredEffectEdit::new(
        &baseline,
        NonZeroU8::MIN,
        FirmwareEffect::Static([36, 104, 172]),
    )
    .unwrap();
    lab.brightness[0] = 0;
    assert_eq!(
        edit.apply_with_transport(&mut encoder, |request| lab.exchange(request)),
        Err(ApplyError::BaselineChanged)
    );
    assert_eq!(
        edit.restoration(&baseline),
        Err(PlanError::ChangedAfterApply)
    );
    assert!(lab.writes.is_empty());
}

#[test]
fn acknowledgements_cannot_confirm_unchanged_or_collateral_state() {
    for fault in [
        Fault::Unchanged,
        Fault::CollateralBrightness,
        Fault::CollateralEffect,
        Fault::WrongSelector,
        Fault::Refused,
    ] {
        let mut lab = LightingLab::new(fault);
        let mut encoder = Protocol25Encoder::default();
        let baseline =
            WiredEffectSnapshot::read(&mut encoder, |request| lab.exchange(request)).unwrap();
        let edit = WiredEffectEdit::new(
            &baseline,
            NonZeroU8::MIN,
            FirmwareEffect::Static([36, 104, 172]),
        )
        .unwrap();
        let expected = if matches!(fault, Fault::Refused) {
            ExchangeError::Rejected(CommandStatus::NotSupported)
        } else {
            ExchangeError::UnexpectedDeviceState
        };
        assert_eq!(
            edit.apply_with_transport(&mut encoder, |request| lab.exchange(request)),
            Err(ApplyError::Unconfirmed(expected))
        );
        assert_eq!(lab.writes.len(), 1);
    }
}

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
#[test]
fn wired_wheel_trial_replays_only_the_pinned_static_and_off_reports() {
    use razinux_protocol::naga_pro::wired_effect_edit::{WheelTrialEffect, WiredWheelEffectTrial};

    let mut lab = LightingLab::new(Fault::None);
    let mut encoder = Protocol25Encoder::default();
    let mut send = |request: &[u8; 90]| lab.exchange(request);
    let baseline = WiredWheelEffectTrial::read(&mut encoder, &mut send).unwrap();
    assert_eq!(
        WiredWheelEffectTrial::current(&baseline),
        Ok(WheelTrialEffect::Off)
    );
    let edit = WiredWheelEffectTrial::new(&baseline, WheelTrialEffect::Static([0x24, 0x68, 0xac]))
        .unwrap();
    let applied = edit.apply_with_transport(&mut encoder, &mut send).unwrap();
    assert_eq!(
        WiredWheelEffectTrial::current(&applied),
        Ok(WheelTrialEffect::Static([0x24, 0x68, 0xac]))
    );
    let restore = WiredWheelEffectTrial::new(&applied, WheelTrialEffect::Off).unwrap();
    assert_eq!(
        restore.apply_with_transport(&mut encoder, send).unwrap(),
        baseline
    );

    let traces: Vec<SetTrace> =
        serde_json::from_str(include_str!("fixtures/naga-wired-firmware-effect-set.json")).unwrap();
    let reference = traces
        .iter()
        .find(|trace| trace.region == NonZeroU8::MIN)
        .unwrap();
    assert_eq!(lab.writes.len(), reference.writes.len());
    for (request, captured) in lab.writes.iter().zip(&reference.writes) {
        let mut reference = decode(captured);
        reference[1] = request[1];
        assert_eq!(request, &reference);
    }
}

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
#[test]
fn wired_wheel_colours_match_synapse_and_restore_off() {
    use razinux_protocol::naga_pro::wired_effect_edit::{WheelTrialEffect, WiredWheelEffectTrial};

    #[derive(Deserialize)]
    struct ColourTrace {
        colour: [u8; 3],
        request: String,
    }

    let traces: Vec<ColourTrace> =
        serde_json::from_str(include_str!("fixtures/naga-wired-wheel-colours.json")).unwrap();
    let mut lab = LightingLab::new(Fault::None);
    let mut encoder = Protocol25Encoder::default();
    let mut send = |request: &[u8; 90]| lab.exchange(request);
    let baseline = WiredWheelEffectTrial::read(&mut encoder, &mut send).unwrap();
    let mut snapshot = baseline.clone();
    for trace in &traces {
        let selected = WheelTrialEffect::Static(trace.colour);
        let change = WiredWheelEffectTrial::new(&snapshot, selected).unwrap();
        snapshot = change
            .apply_with_transport(&mut encoder, &mut send)
            .unwrap();
        assert_eq!(WiredWheelEffectTrial::current(&snapshot), Ok(selected));
    }
    let off = WiredWheelEffectTrial::new(&snapshot, WheelTrialEffect::Off).unwrap();
    assert_eq!(
        off.apply_with_transport(&mut encoder, send).unwrap(),
        baseline
    );
    assert_eq!(lab.writes.len(), traces.len() + 1);
    for (request, trace) in lab.writes.iter().zip(traces) {
        let mut reference = decode(&trace.request);
        reference[1] = request[1];
        assert_eq!(request, &reference);
    }
}

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
#[test]
fn wired_wheel_trial_checks_firmware_and_the_same_light_state_at_apply() {
    use razinux_protocol::naga_pro::wired_effect_edit::{WheelTrialEffect, WiredWheelEffectTrial};

    let mut lab = LightingLab::new(Fault::None);
    let mut encoder = Protocol25Encoder::default();
    let baseline =
        WiredWheelEffectTrial::read(&mut encoder, |request| lab.exchange(request)).unwrap();
    let edit = WiredWheelEffectTrial::new(&baseline, WheelTrialEffect::Static([0x24, 0x68, 0xac]))
        .unwrap();
    lab.brightness[2] = 50;
    lab.live_brightness[2] = 50;
    let changed =
        WiredWheelEffectTrial::read(&mut encoder, |request| lab.exchange(request)).unwrap();
    assert!(
        WiredWheelEffectTrial::new(&changed, WheelTrialEffect::Static([0x24, 0x68, 0xac])).is_ok()
    );
    assert_eq!(
        edit.apply_with_transport(&mut encoder, |request| lab.exchange(request)),
        Err(ApplyError::BaselineChanged)
    );
    lab.brightness[2] = 0;
    lab.live_brightness[2] = 0;
    lab.extended_firmware[2] = 1;
    assert_eq!(
        edit.apply_with_transport(&mut encoder, |request| lab.exchange(request)),
        Err(ApplyError::BeforeWrite(
            ExchangeError::UnexpectedDeviceState
        ))
    );
    assert!(lab.writes.is_empty());

    lab.extended_firmware[2] = 0;
    let resulting_status = edit.apply_with_transport(&mut encoder, |request| {
        let response = lab.exchange(request);
        if (request[6], request[7]) == (0x0f, 0x02) {
            lab.extended_firmware[2] = 1;
        }
        response
    });
    assert_eq!(
        resulting_status,
        Err(ApplyError::Unconfirmed(
            ExchangeError::UnexpectedDeviceState
        ))
    );
    assert_eq!(lab.writes.len(), 1);
}

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
#[test]
fn wired_wheel_effect_preserves_measured_nondefault_brightness_and_rejects_live_drift() {
    use razinux_protocol::naga_pro::wired_effect_edit::{WheelTrialEffect, WiredWheelEffectTrial};
    let mut lab = LightingLab::new(Fault::None);
    // Raw 127 was measured during the physical brightness trial. The colour
    // values and other getter fields use the pinned reference fixtures.
    lab.brightness[0] = 127;
    lab.live_brightness[0] = 127;
    let mut encoder = Protocol25Encoder::default();
    let baseline =
        WiredWheelEffectTrial::read(&mut encoder, |request| lab.exchange(request)).unwrap();
    let edit = WiredWheelEffectTrial::new(&baseline, WheelTrialEffect::Static([0x5c, 0xe1, 0xe6]))
        .unwrap();
    lab.live_brightness[0] = 191;
    assert_eq!(
        edit.apply_with_transport(&mut encoder, |request| lab.exchange(request)),
        Err(ApplyError::BeforeWrite(
            ExchangeError::UnexpectedDeviceState
        ))
    );
    assert!(lab.writes.is_empty());
    lab.live_brightness[0] = 127;
    let applied = edit
        .apply_with_transport(&mut encoder, |request| lab.exchange(request))
        .unwrap();
    let off = WiredWheelEffectTrial::new(&applied, WheelTrialEffect::Off).unwrap();
    assert_eq!(
        off.apply_with_transport(&mut encoder, |request| lab.exchange(request))
            .unwrap(),
        baseline
    );
    assert_eq!(lab.brightness, [127, 191, 0]);
    assert_eq!(lab.live_brightness, [127, 191, 0]);
}

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
#[test]
fn wired_wheel_effect_accepts_the_measured_all_zero_brightness_baseline() {
    use razinux_protocol::naga_pro::wired_effect_edit::{WheelTrialEffect, WiredWheelEffectTrial};
    let mut lab = LightingLab::new(Fault::None);
    lab.brightness = [0; 3];
    lab.live_brightness = [0; 3];
    let mut encoder = Protocol25Encoder::default();
    let baseline =
        WiredWheelEffectTrial::read(&mut encoder, |request| lab.exchange(request)).unwrap();
    let edit = WiredWheelEffectTrial::new(&baseline, WheelTrialEffect::Static([0x24, 0x68, 0xac]))
        .unwrap();
    let applied = edit
        .apply_with_transport(&mut encoder, |request| lab.exchange(request))
        .unwrap();
    let off = WiredWheelEffectTrial::new(&applied, WheelTrialEffect::Off).unwrap();
    assert_eq!(
        off.apply_with_transport(&mut encoder, |request| lab.exchange(request))
            .unwrap(),
        baseline
    );
    assert_eq!(lab.brightness, [0; 3]);
    assert_eq!(lab.live_brightness, [0; 3]);
}
