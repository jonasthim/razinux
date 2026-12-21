use serde::{Deserialize, Serialize};

// Input names accepted by the current product 741 reference recorder.
const INPUTS: &[&str] = &[
    "KEY_A",
    "KEY_B",
    "KEY_C",
    "KEY_D",
    "KEY_E",
    "KEY_F",
    "KEY_G",
    "KEY_H",
    "KEY_I",
    "KEY_J",
    "KEY_K",
    "KEY_L",
    "KEY_M",
    "KEY_N",
    "KEY_O",
    "KEY_P",
    "KEY_Q",
    "KEY_R",
    "KEY_S",
    "KEY_T",
    "KEY_U",
    "KEY_V",
    "KEY_W",
    "KEY_X",
    "KEY_Y",
    "KEY_Z",
    "KEY_0",
    "KEY_1",
    "KEY_2",
    "KEY_3",
    "KEY_4",
    "KEY_5",
    "KEY_6",
    "KEY_7",
    "KEY_8",
    "KEY_9",
    "KEY_APOSTROPHE",
    "KEY_APPLICATION",
    "KEY_BACKSLASH",
    "KEY_BACKSPACE",
    "KEY_CANCEL",
    "KEY_CAPS_LOCK",
    "KEY_CLOSE_SQUARE_BRACKET",
    "KEY_COMMA",
    "KEY_DELETE",
    "KEY_DOWN_ARROW",
    "KEY_END",
    "KEY_ENTER",
    "KEY_EQUAL",
    "KEY_ESC",
    "KEY_F1",
    "KEY_F10",
    "KEY_F11",
    "KEY_F12",
    "KEY_F13",
    "KEY_F14",
    "KEY_F15",
    "KEY_F16",
    "KEY_F17",
    "KEY_F18",
    "KEY_F19",
    "KEY_F2",
    "KEY_F20",
    "KEY_F21",
    "KEY_F22",
    "KEY_F23",
    "KEY_F24",
    "KEY_F3",
    "KEY_F4",
    "KEY_F5",
    "KEY_F6",
    "KEY_F7",
    "KEY_F8",
    "KEY_F9",
    "KEY_HENKAN",
    "KEY_HOME",
    "KEY_HYPEN",
    "KEY_INSERT",
    "KEY_KATAKANA_HIRAGANA",
    "KEY_LEFT_ALT",
    "KEY_LEFT_ARROW",
    "KEY_LEFT_CTRL",
    "KEY_LEFT_GUI",
    "KEY_LEFT_SHIFT",
    "KEY_MUHENKAN",
    "KEY_NON_US_BACKSLASH",
    "KEY_NON_US_POUND",
    "KEY_NUMPAD_0",
    "KEY_NUMPAD_1",
    "KEY_NUMPAD_2",
    "KEY_NUMPAD_3",
    "KEY_NUMPAD_4",
    "KEY_NUMPAD_5",
    "KEY_NUMPAD_6",
    "KEY_NUMPAD_7",
    "KEY_NUMPAD_8",
    "KEY_NUMPAD_9",
    "KEY_NUMPAD_ASTERISK",
    "KEY_NUMPAD_DASH",
    "KEY_NUMPAD_ENTER",
    "KEY_NUMPAD_NUM_LOCK",
    "KEY_NUMPAD_PERIOD",
    "KEY_NUMPAD_PLUS",
    "KEY_NUMPAD_SLASH",
    "KEY_OPEN_SQUARE_BRACKET",
    "KEY_PAGE_DOWN",
    "KEY_PAGE_UP",
    "KEY_PAUSE",
    "KEY_PERIOD",
    "KEY_PRINT_SCREEN",
    "KEY_RIGHT_ALT",
    "KEY_RIGHT_ARROW",
    "KEY_RIGHT_CTRL",
    "KEY_RIGHT_SHIFT",
    "KEY_RO",
    "KEY_SCROLL_LOCK",
    "KEY_SEMICOLON",
    "KEY_SLASH",
    "KEY_SPACEBAR",
    "KEY_TAB",
    "KEY_TILDE",
    "KEY_UP_ARROW",
    "KEY_YEN",
    "DKM_KBMK_01",
    "DKM_KBMK_02",
    "DKM_KBMK_03",
    "DKM_KBMK_04",
    "DKM_KB_SIDE2",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedGameModeCombo {
    pub enabled: bool,
    pub first_key: Option<String>,
    pub second_key: Option<String>,
}

impl SavedGameModeCombo {
    pub fn choices() -> &'static [&'static str] {
        INPUTS
    }

    pub(super) fn valid(&self) -> bool {
        self.first_key
            .as_deref()
            .is_none_or(|key| INPUTS.contains(&key))
            && self
                .second_key
                .as_deref()
                .is_none_or(|key| INPUTS.contains(&key))
            && (self.second_key.is_none() || self.first_key.is_some())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavedGameModeComboSetting {
    Enabled(bool),
    FirstKey(String),
    SecondKey(String),
    Clear,
}

fn normalise(key: &str) -> &str {
    match key {
        "KEY_LEFT_ALT" | "KEY_RIGHT_ALT" => "KEY_ALT",
        _ => key,
    }
}

fn pair<'a>(first: &'a str, second: &'a str) -> [&'a str; 2] {
    let mut keys = [normalise(first), normalise(second)];
    keys.sort_unstable();
    keys
}

fn reserved(first: &str, second: &str, focus_only: bool) -> bool {
    (!focus_only && (first == "KEY_LEFT_GUI" || second == "KEY_LEFT_GUI"))
        || first == "KEY_APPLICATION"
        || second == "KEY_APPLICATION"
        || (first == "KEY_FN" && second == "KEY_F10")
        || (matches!(first, "KEY_LEFT_ALT" | "KEY_RIGHT_ALT")
            && matches!(second, "KEY_TAB" | "KEY_F4" | "KEY_SPACEBAR"))
}

pub(super) fn edit(
    combos: &mut [SavedGameModeCombo; 3],
    index: usize,
    change: SavedGameModeComboSetting,
    focus_only: bool,
) -> Option<()> {
    let current = combos.get(index)?;
    let mut next = current.clone();
    let first_field =
        matches!(&change, SavedGameModeComboSetting::FirstKey(_)) || current.first_key.is_none();
    match change {
        SavedGameModeComboSetting::Enabled(enabled) => next.enabled = enabled,
        SavedGameModeComboSetting::Clear => {
            next.enabled = false;
            next.first_key = None;
            next.second_key = None;
        }
        SavedGameModeComboSetting::FirstKey(key) | SavedGameModeComboSetting::SecondKey(key)
            if current.enabled && INPUTS.contains(&key.as_str()) =>
        {
            if first_field {
                next.first_key = Some(key);
            } else {
                next.second_key = Some(key);
            }
            let first = next.first_key.as_deref().unwrap_or_default();
            let second = next.second_key.as_deref().unwrap_or_default();
            if first == second || reserved(first, second, focus_only) {
                return None;
            }
            if combos.iter().enumerate().any(|(other_index, other)| {
                if index == other_index {
                    return false;
                }
                match (other.first_key.as_deref(), other.second_key.as_deref()) {
                    (Some(other_first), None) if second.is_empty() => {
                        normalise(first) == normalise(other_first)
                    }
                    (Some(other_first), Some(other_second)) if !second.is_empty() => {
                        pair(first, second) == pair(other_first, other_second)
                    }
                    _ => false,
                }
            }) {
                return None;
            }
        }
        _ => return None,
    }
    if next == *current {
        return None;
    }
    combos[index] = next;
    Some(())
}
