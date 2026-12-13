use super::{Record, Synapse4File};
use crate::workspace::{
    MAX_DURATION_US, MAX_STEPS, Macro, MacroKey, MacroStep, RunMode, StepAction,
};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeSet, io};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MacroPayload {
    macro_playback_option: String,
    macro_events: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct KeyRow {
    key_event: KeyEvent,
    scan_code: Option<u16>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct KeyEvent {
    makecode: u16,
    state: u8,
    #[serde(rename = "Type")]
    key_type: Option<KeyType>,
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
enum KeyType {
    Alphanumeric,
    Function,
    Modifiers,
    Navigation,
    Numpad,
}

impl Synapse4File {
    pub fn draft_keyboard_macro(&self, index: usize) -> io::Result<Macro> {
        let record = self
            .macros
            .get(index)
            .ok_or_else(|| invalid("Macro number is outside this file"))?;
        let Record::Decoded { name, payload, .. } = record else {
            return Err(invalid("Selected macro failed file validation"));
        };
        let payload = MacroPayload::deserialize(payload)?;
        if !payload.macro_playback_option.is_empty() {
            return Err(invalid("Select a standard keyboard macro"));
        }
        if payload.macro_events.len() > MAX_STEPS {
            return Err(invalid("Macro has too many events"));
        }
        let mut steps = Vec::new();
        let mut held = BTreeSet::new();
        let mut at_us = 0u64;
        let mut saw_key = false;
        for (index, row) in payload.macro_events.iter().enumerate() {
            let kind = &row["Type"];
            let action = match kind.as_u64() {
                Some(0) => {
                    let delay = delay_us(&row["Number"])?;
                    if delay == 0 {
                        continue;
                    }
                    StepAction::DelayUs(delay)
                }
                Some(1) => {
                    saw_key = true;
                    keyboard_edge(row, &mut held)?
                }
                _ if index == 0 && kind == "actionBar" => continue,
                _ => return Err(invalid(format!("Unsupported event on row {}", index + 1))),
            };
            let next = match action {
                StepAction::DelayUs(delay) => at_us
                    .checked_add(delay)
                    .filter(|value| *value <= MAX_DURATION_US)
                    .ok_or_else(|| invalid("Macro exceeds the duration limit"))?,
                _ => at_us,
            };
            steps.push(MacroStep { at_us, action });
            at_us = next;
        }
        if !saw_key || !held.is_empty() {
            return Err(invalid(
                "Macro must contain complete key presses and releases",
            ));
        }
        let draft = Macro {
            id: uuid::Uuid::new_v4(),
            name: name.clone(),
            steps,
            run: RunMode::Once,
            speed_pct: 100,
            keep_delays: true,
        };
        draft.validate().map_err(io::Error::other)?;
        Ok(draft)
    }
}

fn keyboard_edge(row: &Value, held: &mut BTreeSet<u16>) -> io::Result<StepAction> {
    let KeyRow {
        key_event,
        scan_code,
    } = KeyRow::deserialize(row)?;
    let KeyEvent {
        makecode,
        state,
        key_type,
    } = key_event;
    if state > 3 {
        return Err(invalid("Unsupported keyboard event state"));
    }
    let extended = state & 2 != 0;
    let (_, _, vendor_scan, linux, vendor_type) = KEYS
        .iter()
        .copied()
        .find(|&(key, is_extended, _, _, _)| makecode == key && extended == is_extended)
        .ok_or_else(|| {
            invalid(format!(
                "Keyboard key {makecode}, state {state} is not mapped"
            ))
        })?;
    if scan_code.is_some_and(|observed| observed != vendor_scan) {
        return Err(invalid("Keyboard scan code differs from the mapped key"));
    }
    if key_type.is_some_and(|observed| observed != vendor_type) {
        return Err(invalid("Keyboard key type differs from the mapped key"));
    }
    let code = MacroKey::LinuxEvdev(linux);
    if state & 1 == 0 && held.insert(linux) {
        Ok(StepAction::KeyDown(code))
    } else if state & 1 != 0 && held.remove(&linux) {
        Ok(StepAction::KeyUp(code))
    } else {
        Err(invalid("Keyboard presses and releases do not match"))
    }
}

fn delay_us(value: &Value) -> io::Result<u64> {
    let seconds = value
        .as_f64()
        .or_else(|| value.as_str()?.trim().parse().ok())
        .filter(|value| value.is_finite() && *value >= 0.0)
        .ok_or_else(|| invalid("Only fixed, nonnegative macro delays are supported"))?;
    let millis = (seconds * 1000.0).round();
    if millis > (MAX_DURATION_US / 1000) as f64 {
        return Err(invalid("Macro exceeds the duration limit"));
    }
    Ok(millis as u64 * 1000)
}

fn invalid(message: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

// Synapse makecode, extended state, Windows scan code, Linux evdev code and
// editor key type. The extra fields check the identity when the export includes them.
use KeyType::{Alphanumeric, Function, Modifiers, Navigation, Numpad};
const KEYS: &[(u16, bool, u16, u16, KeyType)] = &[
    (65, false, 30, 30, Alphanumeric), // KEY_A
    (66, false, 48, 48, Alphanumeric), // KEY_B
    (67, false, 46, 46, Alphanumeric), // KEY_C
    (68, false, 32, 32, Alphanumeric), // KEY_D
    (69, false, 18, 18, Alphanumeric), // KEY_E
    (70, false, 33, 33, Alphanumeric), // KEY_F
    (71, false, 34, 34, Alphanumeric), // KEY_G
    (72, false, 35, 35, Alphanumeric), // KEY_H
    (73, false, 23, 23, Alphanumeric), // KEY_I
    (74, false, 36, 36, Alphanumeric), // KEY_J
    (75, false, 37, 37, Alphanumeric), // KEY_K
    (76, false, 38, 38, Alphanumeric), // KEY_L
    (77, false, 50, 50, Alphanumeric), // KEY_M
    (78, false, 49, 49, Alphanumeric), // KEY_N
    (79, false, 24, 24, Alphanumeric), // KEY_O
    (80, false, 25, 25, Alphanumeric), // KEY_P
    (81, false, 16, 16, Alphanumeric), // KEY_Q
    (82, false, 19, 19, Alphanumeric), // KEY_R
    (83, false, 31, 31, Alphanumeric), // KEY_S
    (84, false, 20, 20, Alphanumeric), // KEY_T
    (85, false, 22, 22, Alphanumeric), // KEY_U
    (86, false, 47, 47, Alphanumeric), // KEY_V
    (87, false, 17, 17, Alphanumeric), // KEY_W
    (88, false, 45, 45, Alphanumeric), // KEY_X
    (89, false, 21, 21, Alphanumeric), // KEY_Y
    (90, false, 44, 44, Alphanumeric), // KEY_Z
    (48, false, 11, 11, Alphanumeric), // KEY_0
    (49, false, 2, 2, Alphanumeric),   // KEY_1
    (50, false, 3, 3, Alphanumeric),   // KEY_2
    (51, false, 4, 4, Alphanumeric),   // KEY_3
    (52, false, 5, 5, Alphanumeric),   // KEY_4
    (53, false, 6, 6, Alphanumeric),   // KEY_5
    (54, false, 7, 7, Alphanumeric),   // KEY_6
    (55, false, 8, 8, Alphanumeric),   // KEY_7
    (56, false, 9, 9, Alphanumeric),   // KEY_8
    (57, false, 10, 10, Alphanumeric), // KEY_9
    (112, false, 59, 59, Function),    // KEY_F1
    (113, false, 60, 60, Function),    // KEY_F2
    (114, false, 61, 61, Function),    // KEY_F3
    (115, false, 62, 62, Function),    // KEY_F4
    (116, false, 63, 63, Function),    // KEY_F5
    (117, false, 64, 64, Function),    // KEY_F6
    (118, false, 65, 65, Function),    // KEY_F7
    (119, false, 66, 66, Function),    // KEY_F8
    (120, false, 67, 67, Function),    // KEY_F9
    (121, false, 68, 68, Function),    // KEY_F10
    (122, false, 87, 87, Function),    // KEY_F11
    (123, false, 88, 88, Function),    // KEY_F12
    (13, false, 28, 28, Navigation),   // KEY_ENTER
    (13, true, 28, 96, Numpad),        // KEY_KPENTER
    (27, false, 1, 1, Navigation),     // KEY_ESC
    (32, false, 57, 57, Navigation),   // KEY_SPACE
    (9, false, 15, 15, Navigation),    // KEY_TAB
    (8, false, 14, 14, Navigation),    // KEY_BACKSPACE
    (37, true, 75, 105, Navigation),   // KEY_LEFT
    (39, true, 77, 106, Navigation),   // KEY_RIGHT
    (38, true, 72, 103, Navigation),   // KEY_UP
    (40, true, 80, 108, Navigation),   // KEY_DOWN
    (36, true, 71, 102, Navigation),   // KEY_HOME
    (35, true, 79, 107, Navigation),   // KEY_END
    (45, true, 82, 110, Navigation),   // KEY_INSERT
    (46, true, 83, 111, Navigation),   // KEY_DELETE
    (33, true, 73, 104, Navigation),   // KEY_PAGEUP
    (34, true, 81, 109, Navigation),   // KEY_PAGEDOWN
    (16, false, 42, 42, Modifiers),    // KEY_LEFTSHIFT
    (310, true, 54, 54, Modifiers),    // KEY_RIGHTSHIFT
    (17, false, 29, 29, Modifiers),    // KEY_LEFTCTRL
    (285, true, 29, 97, Modifiers),    // KEY_RIGHTCTRL
    (18, false, 56, 56, Modifiers),    // KEY_LEFTALT
    (312, true, 56, 100, Modifiers),   // KEY_RIGHTALT
];
