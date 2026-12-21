//! Read and inspect the file envelope emitted by the pinned Synapse 4 exporter.
use crate::workspace::{SavedGameMode, SavedGameModeState};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io;

mod advanced_mouse_performance;
mod basilisk_v3;
mod blackwidow_v4;
mod cobra_pro;
mod deathadder_v3_hyperspeed;
mod deathadder_v3_pro;
mod headset;
mod huntsman_actuation;
mod hyperspeed_mouse;
mod keyboard_output;
mod legacy_pro_mouse;
mod macro_links;
mod mouse_macro_links;
mod mouse_performance;
mod mousemat;
mod naga;
mod naga_bindings;
mod naga_effect;
mod naga_v2_pro;
mod standard_macro;
mod viper_mini;
mod viper_v3_pro;

pub use basilisk_v3::BASILISK_V3_PROFILE_PRODUCT;
pub use blackwidow_v4::{
    BLACKWIDOW_V4_PROFILE_PRODUCT, DigitalKeyboardProfileImport, blackwidow_v4_key_name,
};
pub use cobra_pro::COBRA_PRO_PROFILE_PRODUCT;
pub use deathadder_v3_hyperspeed::{
    DEATHADDER_V3_HYPERSPEED_PROFILE_PRODUCT, DeathAdderV3HyperSpeedProfileImport,
};
pub use deathadder_v3_pro::{
    DEATHADDER_V3_PRO_HYPERPOLLING_PROFILE_PRODUCT, DEATHADDER_V3_PRO_PROFILE_PRODUCT,
};
pub use huntsman_actuation::{
    HUNTSMAN_V3_PRO_PROFILE_PRODUCT, HuntsmanActuationInspection, HuntsmanProfileImport,
};
pub use hyperspeed_mouse::{
    HyperSpeedMouseProfileImport, NAGA_V2_HYPERSPEED_PROFILE_PRODUCT, OROCHI_V2_PROFILE_PRODUCTS,
};
pub use keyboard_output::{saved_keyboard_name, saved_keyboard_usage};
pub use legacy_pro_mouse::{LEGACY_PRO_MOUSE_PROFILE_PRODUCTS, LegacyProMouseProfileImport};
pub use mouse_macro_links::MouseProfileImport;
pub use naga_v2_pro::{NAGA_V2_PRO_PROFILE_PRODUCT, NagaV2ProProfileImport};
pub use viper_mini::VIPER_MINI_PROFILE_PRODUCT;
pub use viper_v3_pro::VIPER_V3_PRO_PROFILE_PRODUCT;

pub const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;

fn saved_game_mode(value: &Value) -> Option<SavedGameMode> {
    let state = match value.get("state")?.as_u64()? {
        0 => SavedGameModeState::Off,
        1 => SavedGameModeState::On,
        2 => SavedGameModeState::InGame,
        _ => return None,
    };
    let flag = |name| value.get(name).and_then(Value::as_bool);
    Some(SavedGameMode {
        state,
        focus_only: flag("enableInGame"),
        super_key_disabled: flag("isWindowsKeyDisabled"),
        alt_tab_disabled: flag("isAltTabDisabled"),
        alt_f4_disabled: flag("isAltF4Disabled"),
        alt_space_disabled: None,
        custom_combinations: None,
    })
}

#[derive(Debug, Serialize)]
pub struct Synapse4File {
    pub product_id: u32,
    pub device_name: String,
    pub category: String,
    pub profiles: Vec<Record>,
    pub macros: Vec<Record>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Record {
    Decoded {
        name: String,
        checksum: ChecksumStyle,
        payload: Value,
    },
    Rejected {
        name: Option<String>,
        reason: Rejection,
    },
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChecksumStyle {
    SortedJson,
    EscapedLessThan,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Rejection {
    InvalidFields,
    InvalidBase64,
    InvalidPayload,
    ChecksumMismatch,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Envelope {
    product_id: u32,
    device_name: String,
    category: String,
    profiles: Vec<Value>,
    #[serde(default)]
    macros: Vec<Value>,
}

#[derive(Deserialize)]
struct RecordFields<'a> {
    name: &'a str,
    payload: &'a str,
    hash: &'a str,
}

impl Synapse4File {
    pub fn from_bytes(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > MAX_FILE_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Synapse 4 profile file exceeds 16 MiB",
            ));
        }
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let envelope: Envelope = serde_json::from_slice(bytes)?;
        Ok(Self {
            product_id: envelope.product_id,
            device_name: envelope.device_name,
            category: envelope.category,
            profiles: envelope.profiles.iter().map(Record::decode).collect(),
            macros: envelope.macros.iter().map(Record::decode).collect(),
        })
    }
}

impl Record {
    fn decode(value: &Value) -> Self {
        let rejected = |reason| Self::Rejected {
            name: value.get("name").and_then(Value::as_str).map(str::to_owned),
            reason,
        };
        let Ok(fields) = RecordFields::deserialize(value) else {
            return rejected(Rejection::InvalidFields);
        };
        let Ok(raw) = STANDARD.decode(fields.payload) else {
            return rejected(Rejection::InvalidBase64);
        };
        let Ok(payload @ Value::Object(_)) = serde_json::from_slice(&raw) else {
            return rejected(Rejection::InvalidPayload);
        };
        let Some(checksum) = compare_checksum(&payload, fields.hash) else {
            return rejected(Rejection::ChecksumMismatch);
        };
        Self::Decoded {
            name: fields.name.into(),
            checksum,
            payload,
        }
    }
}

fn compare_checksum(payload: &Value, expected: &str) -> Option<ChecksumStyle> {
    let mut sorted = String::new();
    append_sorted_json(&mut sorted, payload, true);
    if format!("{:x}", Md5::digest(sorted.as_bytes())) == expected {
        Some(ChecksumStyle::SortedJson)
    } else if sorted.contains('<')
        && format!(
            "{:x}",
            Md5::digest(sorted.replace('<', "\\u003C").as_bytes())
        ) == expected
    {
        Some(ChecksumStyle::EscapedLessThan)
    } else {
        None
    }
}

fn append_sorted_json(output: &mut String, value: &Value, root: bool) {
    match value {
        Value::Object(fields) => {
            let mut fields: Vec<_> = fields
                .iter()
                .filter(|(key, _)| !root || !matches!(key.as_str(), "hash" | "gamemode"))
                .collect();
            fields.sort_unstable_by(|(left, _), (right, _)| {
                left.encode_utf16().cmp(right.encode_utf16())
            });
            output.push('{');
            for (index, (key, value)) in fields.into_iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                output.push_str(&serde_json::to_string(key).expect("JSON string serialisation"));
                output.push(':');
                append_sorted_json(output, value, false);
            }
            output.push('}');
        }
        Value::Array(values) => {
            output.push('[');
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                append_sorted_json(output, value, false);
            }
            output.push(']');
        }
        Value::Number(number) => {
            let number = number.as_f64().expect("finite JSON number");
            output.push_str(ryu_js::Buffer::new().format_finite(number));
        }
        _ => output.push_str(&value.to_string()),
    }
}
