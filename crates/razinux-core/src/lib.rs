#![forbid(unsafe_code)]
//! Internal profile intent. This format is not a Synapse import/export format.
pub mod recording;
use serde::{Deserialize, Serialize};
pub use uuid::Uuid as ProfileId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceFamily {
    NagaPro,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaSettings {
    pub dpi_x: u16,
    pub dpi_y: u16,
    pub polling_hz: u16,
}
impl Default for NagaSettings {
    fn default() -> Self {
        Self {
            dpi_x: 1600,
            dpi_y: 1600,
            polling_hz: 1000,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: ProfileId,
    pub name: String,
    pub family: DeviceFamily,
    pub settings: NagaSettings,
    pub revision: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    Name,
    Dpi(u16),
    Polling(u16),
    Revision,
    Id,
}
impl Profile {
    pub fn new(name: String, settings: NagaSettings) -> Result<Self, ValidationError> {
        let profile = Self {
            id: ProfileId::new_v4(),
            name,
            family: DeviceFamily::NagaPro,
            settings,
            revision: 1,
        };
        profile.validate()?;
        Ok(profile)
    }
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.name.trim().is_empty()
            || self.name.chars().count() > 128
            || self.name.chars().any(char::is_control)
        {
            return Err(ValidationError::Name);
        }
        if self.id.is_nil() {
            return Err(ValidationError::Id);
        }
        if self.revision == 0 || self.revision > i64::MAX as u64 {
            return Err(ValidationError::Revision);
        }
        for value in [self.settings.dpi_x, self.settings.dpi_y] {
            if !(100..=20000).contains(&value) || value % 50 != 0 {
                return Err(ValidationError::Dpi(value));
            }
        }
        if ![125, 500, 1000].contains(&self.settings.polling_hz) {
            return Err(ValidationError::Polling(self.settings.polling_hz));
        }
        Ok(())
    }
}

pub mod ipc;

pub mod backend;
pub mod device;
pub mod macro_runtime;
pub mod mock;
pub mod settings;
pub mod synapse4;
pub mod workspace;

pub mod catalogue;

pub mod capture;

pub mod audio_inventory;
pub mod inventory;
