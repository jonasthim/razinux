//! Bounded evdev and hidraw observation for wired Naga Pro reference trials.
use razinux_platform::{
    hid::{UsbParentObservation, current_user_id, discover_naga_controls},
    input_capture::{CaptureRead, KeyValue, LinuxInput, SampleKind, monotonic_time_us},
    input_sources::{InputSelection, discover_input_sources},
};
use razinux_protocol::naga_pro::{AssignmentLayer, NagaButton};
use serde::{Deserialize, Serialize};
use std::{
    env, fs, io,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::ExitCode,
    thread,
    time::Duration,
};

const WINDOW_US: u64 = 8_000_000;
const BASE_KEY_WINDOW_US: u64 = 25_000_000;
const SETTLE_US: u64 = 120_000;
const NAGA_WIRED: u16 = razinux_protocol::naga_pro::WIRED_PRODUCT_ID;
const INPUT_SYSFS: &str = "/sys/class/input";
const INPUT_DEV: &str = "/dev/input";
const KEY_INTERFACES: [u8; 2] = [1, 2];
const TAP_PROMPT: &str =
    "Tap the sixth side button once now. The observation closes in eight seconds.";

#[path = "naga_side_button_input/bank.rs"]
mod bank;
#[path = "naga_side_button_input/interrupt.rs"]
mod interrupt;

#[derive(Debug, PartialEq, Eq)]
struct Endpoint {
    interface: u8,
    selection: InputSelection,
    sysfs_target: PathBuf,
}

fn supports_trial_keys(mask: &[u8]) -> bool {
    let Some(low_word) = std::str::from_utf8(mask)
        .ok()
        .and_then(|mask| mask.split_whitespace().last())
    else {
        return false;
    };
    let required = (1 << evdev::KeyCode::KEY_6.code()) | (1 << evdev::KeyCode::KEY_7.code());
    u64::from_str_radix(low_word, 16).is_ok_and(|word| word & required == required)
}

fn endpoints(parent: &UsbParentObservation) -> io::Result<Vec<Endpoint>> {
    let input_sysfs = Path::new(INPUT_SYSFS);
    let inventory = discover_input_sources(input_sysfs, Path::new(INPUT_DEV))?;
    let mut matched = Vec::new();
    for input in inventory.sources {
        let identity = input.selection.identity;
        if identity.bus != 3
            || identity.vendor != parent.vendor_id
            || identity.product != NAGA_WIRED
        {
            continue;
        }
        let path = Path::new(std::ffi::OsStr::from_bytes(&input.selection.path));
        let target = fs::canonicalize(input_sysfs.join(path.file_name().unwrap()).join("device"))?;
        let Ok(relative) = target.strip_prefix(&parent.sysfs_path) else {
            continue;
        };
        let Some(component) = relative.components().next() else {
            continue;
        };
        let interface = parent.sysfs_path.join(component.as_os_str());
        let number = fs::read_to_string(interface.join("bInterfaceNumber"))?;
        let number = u8::from_str_radix(number.trim(), 16).map_err(io::Error::other)?;
        if KEY_INTERFACES.contains(&number)
            && input
                .capabilities
                .key
                .as_deref()
                .is_some_and(supports_trial_keys)
        {
            matched.push(Endpoint {
                interface: number,
                selection: input.selection,
                sysfs_target: target,
            });
        }
    }
    matched.sort_by_key(|endpoint| endpoint.interface);
    if !matched
        .iter()
        .map(|endpoint| endpoint.interface)
        .eq(KEY_INTERFACES)
    {
        return Err(io::Error::other(
            "Expected one keyboard-capable endpoint on each of wired interfaces 01 and 02",
        ));
    }
    Ok(matched)
}

enum Mode {
    Inspect,
    Observe {
        key: bank::TrialKey,
        raw: bool,
    },
    ObserveInterrupt(u8),
    CheckNormalBank(bank::TrialKey),
    VerifyNormalTap(bank::TrialKey),
    VerifyBaseKeyTap {
        button: NagaButton,
        key: bank::TrialKey,
        second: bank::TrialKey,
    },
    ReviewNormalCycle([PathBuf; 3]),
    CheckTriggerBaseline,
    CheckTrialReady,
    VerifyLayerPair(bank::TrialKey),
    ReviewTriggerCycle([PathBuf; 5]),
}

fn args() -> Result<Mode, &'static str> {
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [mode] if mode == "--inspect" => Ok(Mode::Inspect),
        [mode, key] if mode == "--observe" || mode == "--correlate-tap" => Ok(Mode::Observe {
            key: bank::TrialKey::parse(key)?,
            raw: mode == "--correlate-tap",
        }),
        [mode, key] if mode == "--check-normal-bank" => {
            Ok(Mode::CheckNormalBank(bank::TrialKey::parse(key)?))
        }
        [mode, key] if mode == "--verify-normal-tap" => {
            Ok(Mode::VerifyNormalTap(bank::TrialKey::parse(key)?))
        }
        [mode, position, key] if mode == "--verify-base-key-tap" => {
            use bank::TrialKey::{A, Five, Seven, Six};
            let (button, key, second) = match (position.as_str(), key.as_str()) {
                ("5", "5") => (NagaButton::Side5, Five, Five),
                ("5", "A") => (NagaButton::Side5, A, Five),
                ("6", "6") => (NagaButton::Side6, Six, Six),
                ("6", "7") => (NagaButton::Side6, Seven, Six),
                _ => {
                    return Err(
                        "Expected side button 5 with key 5 or A, or side button 6 with key 6 or 7",
                    );
                }
            };
            Ok(Mode::VerifyBaseKeyTap {
                button,
                key,
                second,
            })
        }
        [mode, baseline, edited, restored] if mode == "--review-normal-cycle" => Ok(
            Mode::ReviewNormalCycle([baseline, edited, restored].map(PathBuf::from)),
        ),
        [mode] if mode == "--check-trigger-baseline" => Ok(Mode::CheckTriggerBaseline),
        [mode] if mode == "--check-trial-ready" => Ok(Mode::CheckTrialReady),
        [mode, key] if mode == "--verify-layer-pair" => {
            Ok(Mode::VerifyLayerPair(bank::TrialKey::parse(key)?))
        }
        [mode, initial, baseline, edited, restored, final_bank]
            if mode == "--review-trigger-cycle" =>
        {
            Ok(Mode::ReviewTriggerCycle(
                [initial, baseline, edited, restored, final_bank].map(PathBuf::from),
            ))
        }
        [mode, report] if mode == "--observe-interrupt" => match report.as_str() {
            "1" => Ok(Mode::ObserveInterrupt(1)),
            "4" => Ok(Mode::ObserveInterrupt(4)),
            "5" => Ok(Mode::ObserveInterrupt(5)),
            _ => Err("Expected report ID 1, 4 or 5"),
        },
        _ => Err(
            "Usage: naga_side_button_input --inspect | --observe 6|7 | --observe-interrupt 1|4|5 | --correlate-tap 6|7 | --check-normal-bank 6|7 | --verify-normal-tap 6|7 | --verify-base-key-tap SIDE KEY | --review-normal-cycle BASELINE EDITED RESTORED | --check-trigger-baseline | --check-trial-ready | --verify-layer-pair 6|7 | --review-trigger-cycle INITIAL BASELINE EDITED RESTORED FINAL",
        ),
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
enum Tap {
    #[default]
    Idle,
    Down {
        interface: u8,
        at_us: u64,
    },
    Released {
        interface: u8,
        down_us: u64,
        up_us: u64,
    },
}

impl Tap {
    fn edge(&mut self, interface: u8, at_us: u64, state: KeyValue) -> Result<(), &'static str> {
        *self = match (&*self, state) {
            (Self::Idle, KeyValue::Down) => Self::Down { interface, at_us },
            (
                Self::Down {
                    interface: source,
                    at_us: down_us,
                },
                KeyValue::Up,
            ) if *source == interface && *down_us <= at_us => Self::Released {
                interface,
                down_us: *down_us,
                up_us: at_us,
            },
            _ => {
                return Err("The input was repeated, incomplete or arrived on multiple interfaces");
            }
        };
        Ok(())
    }
}

#[derive(Deserialize, Serialize)]
struct TapReceipt {
    expected_linux_code: u16,
    interface: u8,
    started_us: u64,
    down_us: u64,
    up_us: u64,
    finished_us: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    hidraw: Option<interrupt::Trace>,
}

fn open_input(sources: &[Endpoint]) -> io::Result<Vec<(u8, LinuxInput)>> {
    sources
        .iter()
        .map(|endpoint| {
            LinuxInput::open(&endpoint.selection)
                .map(|input| (endpoint.interface, input))
                .map_err(|error| {
                    io::Error::new(
                        error.kind(),
                        format!(
                            "Open Naga evdev interface {:02x}: {error}",
                            endpoint.interface
                        ),
                    )
                })
        })
        .collect()
}

fn require_released(inputs: &[(u8, LinuxInput)]) -> io::Result<()> {
    for (interface, input) in inputs {
        if !input.observe()?.codes.is_empty() {
            return Err(io::Error::other(format!(
                "Release all Naga buttons on interface {interface:02x} before starting the observation"
            )));
        }
    }
    Ok(())
}

fn observe(
    inputs: &mut [(u8, LinuxInput)],
    expected: evdev::KeyCode,
    raw: Option<&interrupt::Endpoint>,
    prompt: &str,
    window_us: u64,
) -> Result<TapReceipt, Box<dyn std::error::Error>> {
    require_released(inputs)?;
    let mut raw = raw.map(interrupt::Endpoint::open).transpose()?;
    let mut trace = raw.as_ref().map(|_| interrupt::Trace::new());
    let start = monotonic_time_us()?;
    let mut tap = Tap::default();
    eprintln!("{prompt}");
    loop {
        let now = monotonic_time_us()?;
        if now - start >= window_us {
            return Err(
                "No single matching press and release was confirmed before the deadline".into(),
            );
        }
        let mut idle = true;
        if let (Some(raw), Some(trace)) = (&mut raw, &mut trace)
            && let Some(report) = raw.packet()?
        {
            idle = false;
            if matches!(report[0], 1 | 4 | 5) {
                trace.record(report)?;
            }
        }
        for (interface, input) in &mut *inputs {
            match input.read_frame()? {
                CaptureRead::Pending { partial_frame } => idle &= !partial_frame,
                CaptureRead::Frame(frame) => {
                    idle = false;
                    for event in frame.events {
                        if let SampleKind::Key(key, state) = event.kind() {
                            if event.at_us < start || key.code() != expected.code() {
                                return Err(
                                    "The observation received an unexpected input event".into()
                                );
                            }
                            tap.edge(*interface, event.at_us, state)?;
                        }
                    }
                }
                _ => return Err("The selected input stream ended or lost events".into()),
            }
        }
        if idle {
            if let Tap::Released {
                interface,
                down_us,
                up_us,
            } = tap
                && now.saturating_sub(up_us) >= SETTLE_US
                && trace.as_ref().is_none_or(|trace| trace.settled(now))
            {
                return Ok(TapReceipt {
                    expected_linux_code: expected.code(),
                    interface,
                    started_us: start,
                    down_us,
                    up_us,
                    finished_us: now,
                    hidraw: trace,
                });
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mode = args()?;
    if let Mode::ReviewNormalCycle(paths) = mode {
        let verification = bank::review(&paths)?;
        println!("{}", serde_json::to_string_pretty(&verification)?);
        return Ok(());
    }
    if let Mode::ReviewTriggerCycle(paths) = mode {
        let verification = bank::trigger::review(&paths)?;
        println!("{}", serde_json::to_string_pretty(&verification)?);
        return Ok(());
    }
    if current_user_id() == 0 {
        return Err("Run the observation as the desktop user".into());
    }
    let devices = discover_naga_controls()?;
    let wired: Vec<_> = devices
        .iter()
        .filter(|device| device.product_id() == NAGA_WIRED)
        .collect();
    let [device] = wired.as_slice() else {
        return Err("Connect exactly one cabled Naga Pro (1532:008f)".into());
    };
    let parent = device.usb_parent()?;
    if let Mode::ObserveInterrupt(report) = mode {
        let endpoint = interrupt::Endpoint::discover(&parent)?;
        let receipt = endpoint.observe(report)?;
        if device.usb_parent()? != parent || interrupt::Endpoint::discover(&parent)? != endpoint {
            return Err("The Naga USB or HID generation changed during the observation".into());
        }
        println!("{}", serde_json::to_string_pretty(&receipt)?);
        return Ok(());
    }
    if let Mode::CheckNormalBank(key) = mode {
        let mut session = bank::open(device)?;
        let checkpoint = bank::inspect(|| bank::read(&mut session), key)?;
        if device.usb_parent()? != parent {
            return Err("The Naga USB generation changed during bank inspection".into());
        }
        return print_checkpoint(device, &checkpoint);
    }

    if matches!(mode, Mode::CheckTriggerBaseline) {
        let mut session = bank::open(device)?;
        let snapshot = bank::trigger::inspect(|| bank::read(&mut session))?;
        if device.usb_parent()? != parent {
            return Err("The Naga USB generation changed during bank inspection".into());
        }
        return print_checkpoint(device, &snapshot);
    }

    let sources = endpoints(&parent)?;
    let input_endpoint = || interrupt::Endpoint::discover(&parent);
    let window_us = if matches!(mode, Mode::VerifyBaseKeyTap { .. }) {
        BASE_KEY_WINDOW_US
    } else {
        WINDOW_US
    };
    let capture = |key: bank::TrialKey, raw: Option<&interrupt::Endpoint>, prompt: &str| {
        let mut input = open_input(&sources)?;
        let receipt = observe(&mut input, key.linux_code(), raw, prompt, window_us)?;
        if let Some(raw) = raw
            && input_endpoint()? != *raw
        {
            return Err("The Naga HID generation changed during the observation".into());
        }
        Ok(receipt)
    };
    let revalidate = || -> Result<(), Box<dyn std::error::Error>> {
        if device.usb_parent()? != parent || endpoints(&parent)? != sources {
            return Err("The Naga USB or input generation changed during the observation".into());
        }
        Ok(())
    };
    match mode {
        Mode::Inspect => {
            revalidate()?;
            for endpoint in sources {
                let path = Path::new(std::ffi::OsStr::from_bytes(&endpoint.selection.path));
                println!(
                    "1532:008f interface {:02x} {}",
                    endpoint.interface,
                    path.display()
                );
            }
        }
        Mode::Observe { key, raw } => {
            let raw = raw.then(input_endpoint).transpose()?;
            let receipt = capture(key, raw.as_ref(), TAP_PROMPT)?;
            revalidate()?;
            println!("{}", serde_json::to_string_pretty(&receipt)?);
        }
        Mode::CheckTrialReady => {
            let mut session = bank::open(device)?;
            let raw = input_endpoint()?;
            let _raw_handle = raw.open_handle()?;
            let inputs = open_input(&sources)?;
            let baseline = bank::trigger::inspect(|| bank::read(&mut session))?;
            require_released(&inputs)?;
            if input_endpoint()? != raw {
                return Err("The Naga HID generation changed during the preflight".into());
            }
            revalidate()?;
            print_checkpoint(
                device,
                &TrialReadiness {
                    baseline,
                    evdev_interfaces: KEY_INTERFACES,
                    interrupt_interface: interrupt::INTERFACE,
                },
            )?;
        }
        Mode::VerifyNormalTap(key) => {
            let mut session = bank::open(device)?;
            let raw = input_endpoint()?;
            let receipt = bank::verify(
                || bank::read(&mut session),
                key,
                || capture(key, Some(&raw), TAP_PROMPT),
            )?;
            revalidate()?;
            print_checkpoint(device, &receipt)?;
        }
        Mode::VerifyBaseKeyTap {
            button,
            key,
            second,
        } => {
            let mut session = bank::open(device)?;
            let raw = input_endpoint()?;
            let prompt = format!(
                "Tap {} once now. The observation closes in 25 seconds.",
                button.label()
            );
            let checkpoint = bank::verify_button(
                || bank::read(&mut session),
                button,
                key,
                second,
                || capture(key, Some(&raw), &prompt),
            )?;
            revalidate()?;
            print_checkpoint(
                device,
                &BaseKeyTap {
                    button,
                    window_us,
                    checkpoint,
                },
            )?;
        }
        Mode::VerifyLayerPair(key) => {
            let mut session = bank::open(device)?;
            let raw = input_endpoint()?;
            let receipt = bank::trigger::verify(
                || bank::read(&mut session),
                key,
                |layer, key| {
                    revalidate()?;
                    let prompt = match layer {
                        AssignmentLayer::Normal => {
                            "Normal layer. Leave side button 5 released and tap side button 6 once now. The observation closes in eight seconds."
                        }
                        AssignmentLayer::Hypershift => {
                            "Hypershift. Hold side button 5 now, tap side button 6 once, then release side button 5. The observation closes in eight seconds."
                        }
                    };
                    capture(key, Some(&raw), prompt)
                },
            )?;
            revalidate()?;
            print_checkpoint(device, &receipt)?;
        }
        Mode::ObserveInterrupt(_)
        | Mode::CheckNormalBank(_)
        | Mode::ReviewNormalCycle(_)
        | Mode::CheckTriggerBaseline
        | Mode::ReviewTriggerCycle(_) => {
            unreachable!()
        }
    }
    Ok(())
}

#[derive(Serialize)]
struct BaseKeyTap {
    button: NagaButton,
    window_us: u64,
    #[serde(flatten)]
    checkpoint: bank::Checkpoint,
}

#[derive(Serialize)]
struct TrialReadiness {
    baseline: bank::Snapshot,
    evdev_interfaces: [u8; 2],
    interrupt_interface: i32,
}

#[derive(Deserialize, Serialize)]
struct GenerationReceipt<T> {
    boot_id: String,
    control_generation: String,
    #[serde(flatten)]
    observation: T,
}

fn print_checkpoint(
    device: &razinux_platform::hid::ControlDevice,
    observation: &impl Serialize,
) -> Result<(), Box<dyn std::error::Error>> {
    let boot_id = fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
    let receipt = GenerationReceipt {
        boot_id: boot_id.trim().into(),
        control_generation: device.token().generation_key(),
        observation,
    };
    println!("{}", serde_json::to_string_pretty(&receipt)?);
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_collections_without_both_trial_keys() {
        assert!(supports_trial_keys(b"1 fffffffffffffffe"));
        assert!(supports_trial_keys(b"180"));
        assert!(!supports_trial_keys(b"180 0"));
        assert!(!supports_trial_keys(b"80"));
        assert!(!supports_trial_keys(b""));
    }

    #[test]
    fn accepts_one_paired_tap_on_either_interface_and_rejects_repeated_or_mixed_edges() {
        for interface in KEY_INTERFACES {
            let mut tap = Tap::default();
            assert!(tap.edge(interface, 1, KeyValue::Up).is_err());
            tap.edge(interface, 2, KeyValue::Down).unwrap();
            assert!(tap.edge(interface, 3, KeyValue::Repeat).is_err());
            assert!(tap.edge(3 - interface, 4, KeyValue::Up).is_err());
            assert!(tap.edge(interface, 1, KeyValue::Up).is_err());
            tap.edge(interface, 5, KeyValue::Up).unwrap();
            assert_eq!(
                tap,
                Tap::Released {
                    interface,
                    down_us: 2,
                    up_us: 5
                }
            );
            assert!(tap.edge(interface, 6, KeyValue::Down).is_err());
        }
    }
}
