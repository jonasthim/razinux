//! Read-only checkpoints for the wired side-button Hold trial.
use super::{Snapshot, TrialError, TrialKey, read_receipt, valid_tap};
use crate::{GenerationReceipt, TapReceipt};
use razinux_protocol::naga_pro::{AssignmentLayer, ButtonBankRow, NagaButton};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// Wired Naga firmware 2.1.0.0, slot 1 and six-button plate. See
// docs/research/naga-side-button-linux-input.md#checking-temporary-hypershift-provisioning.
const ORIGINAL_TRIGGER: ButtonBankRow = ButtonBankRow {
    selector: NagaButton::Side5.selector(),
    function_id: 2,
    data_size: 2,
    data: [0, 34, 0, 0, 0],
};
const TRIAL_TRIGGER: ButtonBankRow = ButtonBankRow {
    selector: NagaButton::Side5.selector(),
    function_id: 12,
    data_size: 1,
    data: [1, 0, 0, 0, 0],
};

fn hold_count(snapshot: &Snapshot) -> usize {
    snapshot
        .normal
        .iter()
        .chain(&snapshot.hypershift)
        .filter(|row| row.function_id == TRIAL_TRIGGER.function_id)
        .count()
}

fn check_original(snapshot: &Snapshot) -> Result<(), TrialError> {
    snapshot.validate_layout()?;
    snapshot.check(TrialKey::Six)?;
    if !snapshot.normal.contains(&ORIGINAL_TRIGGER) || hold_count(snapshot) != 0 {
        return Err("Expected key 5 on Normal side button 5 and no stored Hold assignment".into());
    }
    Ok(())
}

pub(in super::super) fn inspect(
    read: impl FnOnce() -> Result<Snapshot, TrialError>,
) -> Result<Snapshot, TrialError> {
    let snapshot = read()?;
    check_original(&snapshot)?;
    Ok(snapshot)
}

#[derive(Deserialize, Serialize)]
pub(in super::super) struct LayerPair {
    bank_before: Snapshot,
    bank_after: Snapshot,
    normal: TapReceipt,
    hypershift: TapReceipt,
}

impl LayerPair {
    fn validate(&self, normal_key: TrialKey) -> Result<(), TrialError> {
        if !self.bank_before.same_assignments(&self.bank_after) {
            return Err("A stored Naga assignment changed during the layer pair".into());
        }
        if !valid_tap(
            &self.normal,
            normal_key,
            self.bank_before.observed_us,
            self.hypershift.started_us,
        ) || self.normal.finished_us >= self.hypershift.started_us
            || !valid_tap(
                &self.hypershift,
                TrialKey::Six,
                self.normal.finished_us,
                self.bank_after.observed_us,
            )
        {
            return Err(
                "The Normal and Hypershift taps must be in order and between the bank reads".into(),
            );
        }
        Ok(())
    }
}

pub(in super::super) fn verify(
    mut read: impl FnMut() -> Result<Snapshot, TrialError>,
    normal_key: TrialKey,
    mut tap: impl FnMut(AssignmentLayer, TrialKey) -> Result<TapReceipt, TrialError>,
) -> Result<LayerPair, TrialError> {
    let bank_before = read()?;
    bank_before.validate_layout()?;
    bank_before.check(normal_key)?;
    if !bank_before.normal.contains(&TRIAL_TRIGGER) || hold_count(&bank_before) != 1 {
        return Err(
            "Expected exactly one Hold on Normal side button 5 before capturing the taps".into(),
        );
    }
    let normal = tap(AssignmentLayer::Normal, normal_key)?;
    let hypershift = tap(AssignmentLayer::Hypershift, TrialKey::Six)?;
    let bank_after = read()?;
    let pair = LayerPair {
        bank_before,
        bank_after,
        normal,
        hypershift,
    };
    pair.validate(normal_key)?;
    Ok(pair)
}

#[derive(Serialize)]
pub(in super::super) struct TriggerReview {
    boot_id: String,
    control_generation: String,
    trigger_selector: u8,
    edit_selector: u8,
    restored_bank_rows: usize,
    normal_linux_codes: [u16; 3],
    hypershift_linux_codes: [u16; 3],
}

pub(in super::super) fn review(
    [initial, baseline, edited, restored, final_bank]: &[PathBuf; 5],
) -> Result<TriggerReview, TrialError> {
    review_cycle(
        read_receipt(initial)?,
        [
            read_receipt(baseline)?,
            read_receipt(edited)?,
            read_receipt(restored)?,
        ],
        read_receipt(final_bank)?,
    )
}

fn review_cycle(
    initial: GenerationReceipt<Snapshot>,
    phases: [GenerationReceipt<LayerPair>; 3],
    final_bank: GenerationReceipt<Snapshot>,
) -> Result<TriggerReview, TrialError> {
    check_original(&initial.observation)?;
    if initial.boot_id.is_empty() || initial.control_generation.is_empty() {
        return Err("Initial checkpoint has a missing Linux boot ID or USB generation".into());
    }
    let same_generation = |boot: &str, generation: &str| {
        boot == initial.boot_id && generation == initial.control_generation
    };
    let mut expected = initial.observation.clone();
    let trigger = expected
        .normal
        .iter_mut()
        .find(|row| row.selector == TRIAL_TRIGGER.selector)
        .ok_or("Missing Normal side button 5")?;
    *trigger = TRIAL_TRIGGER;
    let mut previous = initial.observation.observed_us;
    for ((name, key), phase) in [
        ("Baseline with Hold", TrialKey::Six),
        ("Edited with Hold", TrialKey::Seven),
        ("Restored with Hold", TrialKey::Six),
    ]
    .into_iter()
    .zip(&phases)
    {
        if !same_generation(&phase.boot_id, &phase.control_generation) {
            return Err(format!("{name} has a different Linux boot ID or USB generation").into());
        }
        let pair = &phase.observation;
        let edited = expected
            .normal
            .iter_mut()
            .find(|row| row.selector == NagaButton::Side6.selector())
            .ok_or("Missing Normal side button 6")?;
        edited.data[1] = key.usage();
        if !pair.bank_before.same_assignments(&expected) {
            return Err(
                format!("{name} assignments differ from the expected trigger and edit").into(),
            );
        }
        if previous >= pair.bank_before.observed_us {
            return Err(format!("{name} overlaps the previous checkpoint").into());
        }
        pair.validate(key)
            .map_err(|error| format!("{name}: {error}"))?;
        previous = pair.bank_after.observed_us;
    }
    if !same_generation(&final_bank.boot_id, &final_bank.control_generation)
        || previous >= final_bank.observation.observed_us
        || !final_bank
            .observation
            .same_assignments(&initial.observation)
    {
        return Err("Final readback must restore both original banks on the same connection after the last pair".into());
    }
    Ok(TriggerReview {
        boot_id: initial.boot_id,
        control_generation: initial.control_generation,
        trigger_selector: TRIAL_TRIGGER.selector,
        edit_selector: NagaButton::Side6.selector(),
        restored_bank_rows: initial.observation.normal.len() + initial.observation.hypershift.len(),
        normal_linux_codes: phases
            .each_ref()
            .map(|phase| phase.observation.normal.expected_linux_code),
        hypershift_linux_codes: phases
            .each_ref()
            .map(|phase| phase.observation.hypershift.expected_linux_code),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn initial_bank() -> Snapshot {
        let simple = |selector| ButtonBankRow {
            selector,
            function_id: 0,
            data_size: 0,
            data: [0; 5],
        };
        let mut normal: Vec<_> = (1..=28).map(simple).collect();
        normal.extend([
            ORIGINAL_TRIGGER,
            ButtonBankRow {
                selector: NagaButton::Side6.selector(),
                function_id: 2,
                data_size: 2,
                data: [0, TrialKey::Six.usage(), 0, 0, 0],
            },
        ]);
        Snapshot {
            observed_us: 1,
            hypershift: normal.clone(),
            normal,
        }
    }

    fn armed_bank(normal_key: TrialKey, observed_us: u64) -> Snapshot {
        let mut snapshot = initial_bank();
        snapshot.observed_us = observed_us;
        snapshot.normal[28] = TRIAL_TRIGGER;
        snapshot.normal[29].data[1] = normal_key.usage();
        snapshot
    }

    fn input(key: TrialKey, start: u64, interface: u8) -> TapReceipt {
        TapReceipt {
            expected_linux_code: key.linux_code().code(),
            interface,
            started_us: start,
            down_us: start + 1,
            up_us: start + 2,
            finished_us: start + 130_000,
            hidraw: Some(crate::interrupt::Trace::new()),
        }
    }

    fn receipt<T>(observation: T) -> GenerationReceipt<T> {
        GenerationReceipt {
            boot_id: "simulated boot".into(),
            control_generation: "simulated control generation".into(),
            observation,
        }
    }

    type Cycle = (
        GenerationReceipt<Snapshot>,
        [GenerationReceipt<LayerPair>; 3],
        GenerationReceipt<Snapshot>,
    );

    fn cycle() -> Cycle {
        let initial = initial_bank();
        let mut final_bank = initial.clone();
        final_bank.observed_us = 2_000_000;
        let keys = [TrialKey::Six, TrialKey::Seven, TrialKey::Six];
        let phases = std::array::from_fn(|index| {
            let key = keys[index];
            let t = (index as u64 + 1) * 400_000;
            receipt(LayerPair {
                bank_before: armed_bank(key, t),
                bank_after: armed_bank(key, t + 300_000),
                normal: input(key, t + 10, 1),
                hypershift: input(TrialKey::Six, t + 150_000, 2),
            })
        });
        (receipt(initial), phases, receipt(final_bank))
    }

    #[test]
    fn accepts_the_full_cycle_with_a_normal_edit_and_independent_hypershift_taps() {
        let (initial, phases, final_bank) = cycle();
        let reviewed = review_cycle(initial, phases, final_bank).unwrap();
        assert_eq!(reviewed.normal_linux_codes, [7, 8, 7]);
        assert_eq!(reviewed.hypershift_linux_codes, [7, 7, 7]);
        assert_eq!(reviewed.restored_bank_rows, 60);
    }

    #[test]
    fn arms_only_with_one_measured_hold_and_preserves_layer_separation() {
        let before = armed_bank(TrialKey::Seven, 1);
        let after = armed_bank(TrialKey::Seven, 300_000);
        let mut banks = [before.clone(), after].into_iter();
        let mut observed = Vec::new();
        verify(
            || Ok(banks.next().unwrap()),
            TrialKey::Seven,
            |layer, key| {
                observed.push((layer, key.linux_code().code()));
                let start = if layer == AssignmentLayer::Normal {
                    10
                } else {
                    150_000
                };
                Ok(input(key, start, 1))
            },
        )
        .unwrap();
        assert_eq!(
            observed,
            [
                (AssignmentLayer::Normal, 8),
                (AssignmentLayer::Hypershift, 7)
            ]
        );
        for extra in [false, true] {
            let mut snapshot = before.clone();
            if extra {
                snapshot.hypershift[28].function_id = TRIAL_TRIGGER.function_id;
            } else {
                snapshot.normal[28] = ORIGINAL_TRIGGER;
            }
            assert!(
                verify(
                    || Ok(snapshot.clone()),
                    TrialKey::Seven,
                    |_, _| { panic!("a wrong or ambiguous trigger must stop before capture") }
                )
                .is_err()
            );
        }
    }

    #[test]
    fn rejects_wrong_keys_overlap_and_a_change_to_the_other_layer() {
        let (initial, mut phases, final_bank) = cycle();
        phases[1].observation.hypershift.expected_linux_code = TrialKey::Seven.linux_code().code();
        assert!(review_cycle(initial, phases, final_bank).is_err());
        let (initial, mut phases, final_bank) = cycle();
        phases[1].observation.hypershift.started_us = phases[1].observation.normal.finished_us;
        assert!(review_cycle(initial, phases, final_bank).is_err());
        let (initial, mut phases, final_bank) = cycle();
        phases[1].observation.bank_before.hypershift[29].data[1] = TrialKey::Seven.usage();
        phases[1].observation.bank_after.hypershift[29].data[1] = TrialKey::Seven.usage();
        assert!(review_cycle(initial, phases, final_bank).is_err());
        let (initial, mut phases, final_bank) = cycle();
        phases[1].observation.bank_after.hypershift[0].function_id = 1;
        assert!(review_cycle(initial, phases, final_bank).is_err());
    }

    #[test]
    fn rejects_another_generation_or_an_unrestored_trigger() {
        let (initial, mut phases, final_bank) = cycle();
        phases[2].control_generation.push_str("after reconnect");
        assert!(review_cycle(initial, phases, final_bank).is_err());
        let (initial, phases, mut final_bank) = cycle();
        final_bank.observation.normal[28] = TRIAL_TRIGGER;
        assert!(review_cycle(initial, phases, final_bank).is_err());
    }
}
