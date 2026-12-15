use crate::{settings::Rgb, workspace::SavedTidalDirection};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// One autonomous effect cycle on the simulated wired Naga.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "effect", rename_all = "snake_case", deny_unknown_fields)]
pub enum LightingPreviewEffect {
    Static {
        colour: Rgb,
    },
    Breathing {
        colours: LightingPreviewBreathing,
    },
    Spectrum {},
    Tidal {
        colours: LightingPreviewTidal,
        direction: SavedTidalDirection,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum LightingPreviewBreathing {
    Single { colour: Rgb },
    Dual { first: Rgb, second: Rgb },
    Random {},
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum LightingPreviewTidal {
    Fixed { first: Rgb, second: Rgb },
    Random {},
}

impl LightingPreviewEffect {
    pub fn worker_budget(self) -> Duration {
        // Round up the measured cycle lengths, including the startup frame.
        let render = match self {
            Self::Static { .. } => return Duration::from_secs(20),
            Self::Breathing {
                colours: LightingPreviewBreathing::Dual { .. },
            } => 15,
            Self::Breathing { .. } => 8,
            Self::Spectrum {} => 38,
            Self::Tidal { .. } => 6,
        };
        // The extra time covers bounded setup and independent restoration checks.
        Duration::from_secs(render + 20)
    }

    pub fn result_lifetime(self) -> Duration {
        match self {
            Self::Static { .. } => Duration::from_secs(15),
            _ => self.worker_budget() + Duration::from_secs(5),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum PreviewStep {
    Completed {},
    Stopped {},
    Failed { message: String },
}

/// Outcome from a bounded preview on the simulated wired Naga.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case", deny_unknown_fields)]
pub enum LightingPreviewOutcome {
    StoppedBeforeWrite {},
    BeforeWrite {
        message: String,
    },
    Attempted {
        stream: PreviewStep,
        reset: PreviewStep,
        restored: PreviewStep,
    },
    Unconfirmed {
        message: String,
    },
}

impl LightingPreviewOutcome {
    pub fn is_valid(&self) -> bool {
        let valid_message = |message: &str| !message.is_empty() && message.chars().count() <= 256;
        let valid_step = |step: &PreviewStep| match step {
            PreviewStep::Completed {} => true,
            PreviewStep::Failed { message } => valid_message(message),
            PreviewStep::Stopped {} => false,
        };
        match self {
            Self::StoppedBeforeWrite {} => true,
            Self::BeforeWrite { message } | Self::Unconfirmed { message } => valid_message(message),
            Self::Attempted {
                stream,
                reset,
                restored,
            } => {
                (matches!(stream, PreviewStep::Stopped {}) || valid_step(stream))
                    && valid_step(reset)
                    && valid_step(restored)
            }
        }
    }
}
