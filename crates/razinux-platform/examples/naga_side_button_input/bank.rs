use super::TapReceipt;
use razinux_platform::{
    hid::{ControlDevice, DiagnosticSession},
    input_capture::monotonic_time_us,
    naga_slot_one::observe_button_banks,
    session_lock::device_runtime_directory,
};
use razinux_protocol::naga_pro::{ButtonBankRow, NagaButton};
use serde::Serialize;

type Banks = [Vec<ButtonBankRow>; 2];
type TrialError = Box<dyn std::error::Error>;

#[derive(Clone, Copy)]
pub(super) enum TrialKey {
    Six,
    Seven,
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
            Self::Six => evdev::KeyCode::KEY_6,
            Self::Seven => evdev::KeyCode::KEY_7,
        }
    }

    fn usage(self) -> u8 {
        match self {
            Self::Six => 35,
            Self::Seven => 36,
        }
    }
}

#[derive(Serialize)]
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

    fn check(&self, key: TrialKey) -> Result<(), TrialError> {
        let matches_key = |bank: &[ButtonBankRow], expected: TrialKey| {
            bank.iter().any(|row| {
                row.selector == NagaButton::Side6.selector()
                    && row.function_id == 2
                    && row.data_size == 2
                    && row.data == [0, expected.usage(), 0, 0, 0]
            })
        };
        if !matches_key(&self.normal, key) || !matches_key(&self.hypershift, TrialKey::Six) {
            return Err(
                "Both banks must match the expected Normal trial and original Hypershift key"
                    .into(),
            );
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub(super) struct Checkpoint {
    bank_before: Snapshot,
    bank_confirmed_us: u64,
    input: TapReceipt,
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
    mut read: impl FnMut() -> Result<Snapshot, TrialError>,
    key: TrialKey,
    capture: impl FnOnce() -> Result<TapReceipt, TrialError>,
) -> Result<Checkpoint, TrialError> {
    let before = inspect(&mut read, key)?;
    let input = capture()?;
    let after = read()?;
    if before.normal != after.normal || before.hypershift != after.hypershift {
        return Err("A stored Naga button assignment changed during the tap".into());
    }
    if before.observed_us > input.started_us || input.finished_us > after.observed_us {
        return Err("The bank readbacks do not bracket the input observation".into());
    }
    Ok(Checkpoint {
        bank_before: before,
        bank_confirmed_us: after.observed_us,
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
