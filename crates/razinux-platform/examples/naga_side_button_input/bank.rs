use super::{GenerationReceipt, KEY_INTERFACES, SETTLE_US, TapReceipt, WINDOW_US};
use razinux_platform::{
    hid::{ControlDevice, DiagnosticSession},
    input_capture::monotonic_time_us,
    naga_slot_one::observe_button_banks,
    session_lock::device_runtime_directory,
};
use razinux_protocol::naga_pro::{ButtonBankRow, NagaButton};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
};

#[path = "trigger.rs"]
pub(super) mod trigger;

type Banks = [Vec<ButtonBankRow>; 2];
type TrialError = Box<dyn std::error::Error>;

#[derive(Clone, Copy)]
pub(super) enum TrialKey {
    Five,
    Six,
    Seven,
    A,
}

impl TrialKey {
    pub(super) fn parse(text: &str) -> Result<Self, &'static str> {
        match text {
            "6" => Ok(Self::Six),
            "7" => Ok(Self::Seven),
            _ => Err("Expected key 6 or 7"),
        }
    }

    pub(super) fn linux_code(self) -> evdev::KeyCode {
        match self {
            Self::Five => evdev::KeyCode::KEY_5,
            Self::Six => evdev::KeyCode::KEY_6,
            Self::Seven => evdev::KeyCode::KEY_7,
            Self::A => evdev::KeyCode::KEY_A,
        }
    }

    fn usage(self) -> u8 {
        match self {
            Self::Five => 34,
            Self::Six => 35,
            Self::Seven => 36,
            Self::A => 4,
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Snapshot {
    observed_us: u64,
    normal: Vec<ButtonBankRow>,
    hypershift: Vec<ButtonBankRow>,
}

impl Snapshot {
    fn new([normal, hypershift]: Banks) -> Result<Self, TrialError> {
        Ok(Self {
            observed_us: monotonic_time_us()?,
            normal,
            hypershift,
        })
    }

    fn same_assignments(&self, other: &Self) -> bool {
        self.normal == other.normal && self.hypershift == other.hypershift
    }

    fn validate_layout(&self) -> Result<(), TrialError> {
        let mut selectors = [false; 256];
        if self.normal.len() != 30
            || self.hypershift.len() != 30
            || self
                .normal
                .iter()
                .zip(&self.hypershift)
                .any(|(normal, hypershift)| {
                    let seen = &mut selectors[usize::from(normal.selector)];
                    normal.selector == 0
                        || normal.selector != hypershift.selector
                        || normal.data_size > 5
                        || hypershift.data_size > 5
                        || std::mem::replace(seen, true)
                })
        {
            return Err("Expected two complete, aligned button banks".into());
        }
        Ok(())
    }

    fn check(&self, key: TrialKey) -> Result<(), TrialError> {
        self.check_button(NagaButton::Side6, key, TrialKey::Six)
    }

    fn check_button(
        &self,
        button: NagaButton,
        key: TrialKey,
        second: TrialKey,
    ) -> Result<(), TrialError> {
        let matches_key = |bank: &[ButtonBankRow], expected: TrialKey| {
            bank.iter().any(|row| {
                row.selector == button.selector()
                    && row.function_id == 2
                    && row.data_size == 2
                    && row.data == [0, expected.usage(), 0, 0, 0]
            })
        };
        if !matches_key(&self.normal, key) || !matches_key(&self.hypershift, second) {
            return Err(
                "Both banks must match the expected Normal trial and original Hypershift key"
                    .into(),
            );
        }
        Ok(())
    }
}

#[derive(Deserialize, Serialize)]
pub(super) struct Checkpoint {
    bank_before: Snapshot,
    bank_after: Snapshot,
    input: TapReceipt,
}

#[derive(Serialize)]
pub(super) struct CycleReview {
    boot_id: String,
    control_generation: String,
    edit_selector: u8,
    restored_bank_rows: usize,
    observed_linux_codes: [u16; 3],
    observed_interfaces: [u8; 3],
}

fn read_receipt<T: DeserializeOwned>(path: &Path) -> Result<GenerationReceipt<T>, TrialError> {
    let read = || -> Result<_, TrialError> {
        Ok(serde_json::from_reader(BufReader::new(File::open(path)?))?)
    };
    read().map_err(|error| format!("Cannot read checkpoint {}: {error}", path.display()).into())
}

pub(super) fn review(
    [baseline, edited, restored]: &[PathBuf; 3],
) -> Result<CycleReview, TrialError> {
    review_cycle([
        read_receipt(baseline)?,
        read_receipt(edited)?,
        read_receipt(restored)?,
    ])
}

fn review_cycle(
    [baseline, edited, restored]: [GenerationReceipt<Checkpoint>; 3],
) -> Result<CycleReview, TrialError> {
    let phases = [&baseline, &edited, &restored];
    for ((name, key), phase) in [
        ("Baseline", TrialKey::Six),
        ("Edited", TrialKey::Seven),
        ("Restored", TrialKey::Six),
    ]
    .into_iter()
    .zip(phases)
    {
        if baseline.boot_id.is_empty() || phase.boot_id != baseline.boot_id {
            return Err(format!("{name} has a different or missing Linux boot ID").into());
        }
        if baseline.control_generation.is_empty()
            || phase.control_generation != baseline.control_generation
        {
            return Err(format!("{name} has a different or missing Naga generation").into());
        }
        let checkpoint = &phase.observation;
        checkpoint
            .bank_before
            .check(key)
            .map_err(|error| format!("{name}: {error}"))?;
        if !checkpoint
            .bank_before
            .same_assignments(&checkpoint.bank_after)
        {
            return Err(format!("{name} assignments changed during the tap").into());
        }
        if !valid_tap(
            &checkpoint.input,
            key,
            checkpoint.bank_before.observed_us,
            checkpoint.bank_after.observed_us,
        ) {
            return Err(format!("{name} has invalid or unexpected input evidence").into());
        }
    }
    if phases.windows(2).any(|pair| {
        pair[0].observation.bank_after.observed_us >= pair[1].observation.bank_before.observed_us
    }) {
        return Err("The checkpoints overlap or are out of order".into());
    }
    let baseline_banks = &baseline.observation.bank_before;
    let edited_banks = &edited.observation.bank_before;
    let restored_banks = &restored.observation.bank_before;
    baseline_banks.validate_layout()?;
    let edit_selector = NagaButton::Side6.selector();
    let mut expected = baseline_banks.normal.clone();
    expected
        .iter_mut()
        .find(|row| row.selector == edit_selector)
        .ok_or("Baseline is missing side button 6")?
        .data[1] = TrialKey::Seven.usage();
    if edited_banks.normal != expected || edited_banks.hypershift != baseline_banks.hypershift {
        return Err(
            "The edited checkpoint changed assignments outside Normal side button 6".into(),
        );
    }
    if !restored_banks.same_assignments(baseline_banks) {
        return Err("The restored checkpoint differs from the original button banks".into());
    }

    Ok(CycleReview {
        edit_selector,
        restored_bank_rows: baseline_banks.normal.len() + baseline_banks.hypershift.len(),
        observed_linux_codes: phases.map(|phase| phase.observation.input.expected_linux_code),
        observed_interfaces: phases.map(|phase| phase.observation.input.interface),
        boot_id: baseline.boot_id,
        control_generation: baseline.control_generation,
    })
}

fn valid_tap(tap: &TapReceipt, key: TrialKey, before_us: u64, after_us: u64) -> bool {
    before_us <= tap.started_us
        && tap.started_us <= tap.down_us
        && tap.down_us <= tap.up_us
        && tap.up_us <= tap.finished_us
        && tap.finished_us <= after_us
        && tap.finished_us - tap.started_us < WINDOW_US
        && tap.finished_us - tap.up_us >= SETTLE_US
        && KEY_INTERFACES.contains(&tap.interface)
        && tap.expected_linux_code == key.linux_code().code()
        && tap
            .hidraw
            .as_ref()
            .is_some_and(|trace| trace.matches_window(tap.started_us, tap.finished_us))
}

pub(super) fn open(device: &ControlDevice) -> Result<DiagnosticSession, TrialError> {
    DiagnosticSession::open(device, &device_runtime_directory())
        .map_err(|error| format!("Cannot open the Naga control session: {error:?}").into())
}

pub(super) fn read(session: &mut DiagnosticSession) -> Result<Snapshot, TrialError> {
    Snapshot::new(observe_button_banks(|query| {
        session.query(query).map_err(|error| format!("{error:?}"))
    })?)
}

pub(super) fn inspect(
    read: impl FnOnce() -> Result<Snapshot, TrialError>,
    key: TrialKey,
) -> Result<Snapshot, TrialError> {
    let snapshot = read()?;
    snapshot.check(key)?;
    Ok(snapshot)
}

pub(super) fn verify(
    read: impl FnMut() -> Result<Snapshot, TrialError>,
    key: TrialKey,
    capture: impl FnOnce() -> Result<TapReceipt, TrialError>,
) -> Result<Checkpoint, TrialError> {
    verify_button(read, NagaButton::Side6, key, TrialKey::Six, capture)
}

pub(super) fn verify_button(
    mut read: impl FnMut() -> Result<Snapshot, TrialError>,
    button: NagaButton,
    key: TrialKey,
    second: TrialKey,
    capture: impl FnOnce() -> Result<TapReceipt, TrialError>,
) -> Result<Checkpoint, TrialError> {
    let before = read()?;
    before.check_button(button, key, second)?;
    let input = capture()?;
    let after = read()?;
    if !before.same_assignments(&after) {
        return Err("A stored Naga button assignment changed during the tap".into());
    }
    if before.observed_us > input.started_us || input.finished_us > after.observed_us {
        return Err("The bank readbacks do not bracket the input observation".into());
    }
    Ok(Checkpoint {
        bank_before: before,
        bank_after: after,
        input,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn snapshot(normal: u8, hypershift: u8, observed_us: u64) -> Snapshot {
        let row = |usage| ButtonBankRow {
            selector: NagaButton::Side6.selector(),
            function_id: 2,
            data_size: 2,
            data: [0, usage, 0, 0, 0],
        };
        Snapshot {
            observed_us,
            normal: vec![row(normal)],
            hypershift: vec![row(hypershift)],
        }
    }

    fn input() -> Result<TapReceipt, TrialError> {
        Ok(TapReceipt {
            expected_linux_code: evdev::KeyCode::KEY_7.code(),
            interface: 1,
            started_us: 2,
            down_us: 3,
            up_us: 4,
            finished_us: 5,
            hidraw: None,
        })
    }

    fn cycle() -> [GenerationReceipt<Checkpoint>; 3] {
        let keys = [TrialKey::Six, TrialKey::Seven, TrialKey::Six];
        std::array::from_fn(|index| {
            let key = keys[index];
            let t = index as u64 * 300_000;
            let mut bank_before = snapshot(key.usage(), TrialKey::Six.usage(), t);
            let other_rows = (1..=29).map(|selector| ButtonBankRow {
                selector,
                function_id: 0,
                data_size: 0,
                data: [0; 5],
            });
            bank_before.normal.extend(other_rows.clone());
            bank_before.hypershift.extend(other_rows);
            GenerationReceipt {
                boot_id: "simulated Linux boot".into(),
                control_generation: "simulated wired generation".into(),
                observation: Checkpoint {
                    bank_after: Snapshot {
                        observed_us: t + 130_000,
                        normal: bank_before.normal.clone(),
                        hypershift: bank_before.hypershift.clone(),
                    },
                    bank_before,
                    input: TapReceipt {
                        expected_linux_code: key.linux_code().code(),
                        interface: if index == 1 { 2 } else { 1 },
                        started_us: t + 10,
                        down_us: t + 20,
                        up_us: t + 30,
                        finished_us: t + 120_030,
                        hidraw: Some(super::super::interrupt::Trace::new()),
                    },
                },
            }
        })
    }

    #[test]
    fn reviews_press_release_and_both_banks_across_the_three_checkpoints() {
        let receipts = cycle()
            .map(|phase| serde_json::from_slice(&serde_json::to_vec(&phase).unwrap()).unwrap());
        let result = review_cycle(receipts).unwrap();
        assert_eq!(result.edit_selector, NagaButton::Side6.selector());
        assert_eq!(result.restored_bank_rows, 60);
        assert_eq!(result.observed_linux_codes, [7, 8, 7]);
        assert_eq!(result.observed_interfaces, [1, 2, 1]);
    }

    #[test]
    fn refuses_edited_readback_with_stale_input_or_mismatched_generation() {
        let mut receipts = cycle();
        receipts[1].observation.input.expected_linux_code = TrialKey::Six.linux_code().code();
        assert!(review_cycle(receipts).is_err());

        let mut receipts = cycle();
        receipts[1].control_generation.push_str(" after reconnect");
        assert!(review_cycle(receipts).is_err());

        let mut receipts = cycle();
        receipts[1].boot_id.push_str(" after reboot");
        assert!(review_cycle(receipts).is_err());

        let mut receipts = cycle();
        receipts[0].observation.bank_after.observed_us =
            receipts[1].observation.bank_before.observed_us;
        assert!(review_cycle(receipts).is_err());

        let mut receipts = cycle();
        receipts[1].observation.input.hidraw = None;
        assert!(review_cycle(receipts).is_err());
    }

    #[test]
    fn refuses_missing_rows_collateral_changes_and_incomplete_restoration() {
        let mut receipts = cycle();
        receipts[0].observation.bank_before.normal.pop();
        assert!(review_cycle(receipts).is_err());

        let mut receipts = cycle();
        receipts[0].observation.bank_before.normal[1].selector = NagaButton::Side6.selector();
        receipts[0].observation.bank_before.hypershift[1].selector = NagaButton::Side6.selector();
        assert!(review_cycle(receipts).is_err());

        let mut receipts = cycle();
        receipts[1].observation.bank_after.hypershift[1].function_id = 1;
        assert!(review_cycle(receipts).is_err());

        for index in 1..=2 {
            let mut receipts = cycle();
            receipts[index].observation.bank_before.hypershift[1].function_id = 1;
            receipts[index].observation.bank_after.hypershift[1].function_id = 1;
            assert!(review_cycle(receipts).is_err());
        }
    }

    #[test]
    fn refuses_tap_when_the_selected_or_adjacent_bank_has_the_wrong_key() {
        let captured = Cell::new(false);
        for (normal, hypershift) in [(35, 35), (36, 36)] {
            let failure = verify(
                || Ok(snapshot(normal, hypershift, 1)),
                TrialKey::Seven,
                || {
                    captured.set(true);
                    input()
                },
            );
            assert!(failure.is_err());
            assert!(!captured.get());
        }
    }

    #[test]
    fn reports_only_a_tap_bracketed_by_equal_complete_bank_reads() {
        for (changed, after_us, succeeds) in [(false, 6, true), (true, 6, false), (false, 4, false)]
        {
            let mut after = snapshot(36, 35, after_us);
            if changed {
                let mut other_button = after.normal[0].clone();
                other_button.selector -= 1;
                after.normal.push(other_button);
            }
            let mut samples = [snapshot(36, 35, 1), after].into_iter();
            let verified = verify(|| Ok(samples.next().unwrap()), TrialKey::Seven, input);
            assert_eq!(verified.is_ok(), succeeds);
            assert_eq!(samples.len(), 0);
        }
    }
}
