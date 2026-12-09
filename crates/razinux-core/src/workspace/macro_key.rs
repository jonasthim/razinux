use super::WorkspaceError;
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{self, MapAccess, Visitor},
};
use std::fmt;

/// A source-qualified key identity. Desktop toolkit labels are not native Linux
/// codes, Windows scan codes or HID usages, even when their spelling resembles one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(
    tag = "namespace",
    content = "code",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum MacroKey {
    LinuxEvdev(u16),
    DesktopPhysical(String),
    DesktopLogical(String),
    /// Toolkit aggregate state; left/right identity was not observed.
    DesktopModifier(ModifierKey),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum ModifierKey {
    Control,
    Shift,
    Alt,
    Meta,
}
fn modifier(label: &str) -> Option<ModifierKey> {
    match label {
        "Control" => Some(ModifierKey::Control),
        "Shift" => Some(ModifierKey::Shift),
        "Alt" => Some(ModifierKey::Alt),
        "Meta" => Some(ModifierKey::Meta),
        _ => None,
    }
}
impl<'de> Deserialize<'de> for ModifierKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let label = String::deserialize(deserializer)?;
        modifier(&label).ok_or_else(|| de::Error::custom("Unknown aggregate modifier"))
    }
}
impl<'de> Deserialize<'de> for MacroKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Code {
            Number(u16),
            Label(String),
        }
        struct Object;
        impl<'de> Visitor<'de> for Object {
            type Value = MacroKey;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a key object with namespace and code fields")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<MacroKey, A::Error> {
                let mut namespace = None;
                let mut code = None;
                while let Some(field) = map.next_key::<String>()? {
                    match field.as_str() {
                        "namespace" => {
                            if namespace.is_some() {
                                return Err(de::Error::duplicate_field("namespace"));
                            }
                            namespace = Some(map.next_value::<String>()?);
                        }
                        "code" => {
                            if code.is_some() {
                                return Err(de::Error::duplicate_field("code"));
                            }
                            code = Some(map.next_value::<Code>()?);
                        }
                        _ => return Err(de::Error::unknown_field(&field, &["namespace", "code"])),
                    }
                }
                let namespace = namespace.ok_or_else(|| de::Error::missing_field("namespace"))?;
                let code = code.ok_or_else(|| de::Error::missing_field("code"))?;
                let key = match (namespace.as_str(), code) {
                    ("linux_evdev", Code::Number(value)) => MacroKey::LinuxEvdev(value),
                    ("desktop_physical", Code::Label(value)) => MacroKey::DesktopPhysical(value),
                    ("desktop_logical", Code::Label(value)) => MacroKey::DesktopLogical(value),
                    ("desktop_modifier", Code::Label(value)) => MacroKey::DesktopModifier(
                        modifier(&value)
                            .ok_or_else(|| de::Error::custom("Unknown aggregate modifier"))?,
                    ),
                    _ => {
                        return Err(de::Error::custom(
                            "Unknown key namespace or wrong code representation",
                        ));
                    }
                };
                key.validate().map_err(de::Error::custom)?;
                Ok(key)
            }
        }
        // deserialize_map deliberately rejects positional arrays; derived
        // adjacent-tag enum deserialization also accepts a sequence shape.
        deserializer.deserialize_map(Object)
    }
}
impl MacroKey {
    pub fn validate(&self) -> Result<(), WorkspaceError> {
        let valid = match self {
            // Inspected Linux UAPI KEY_MAX. EV_KEY includes keyboard and buttons.
            Self::LinuxEvdev(code) => (1..=0x2ff).contains(code),
            Self::DesktopPhysical(label) | Self::DesktopLogical(label) => {
                super::validation::text(label, 64, false)
            }
            Self::DesktopModifier(_) => true,
        };
        if valid {
            Ok(())
        } else {
            Err(WorkspaceError::Invalid("Invalid macro key identity".into()))
        }
    }
}
