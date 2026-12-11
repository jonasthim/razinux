use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum PreviewStep {
    Completed {},
    Failed { message: String },
}

/// Outcome from one static preview on the simulated wired Naga.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case", deny_unknown_fields)]
pub enum LightingPreviewOutcome {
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
        match self {
            Self::BeforeWrite { message } | Self::Unconfirmed { message } => valid_message(message),
            Self::Attempted {
                stream,
                reset,
                restored,
            } => [stream, reset, restored]
                .into_iter()
                .all(|step| match step {
                    PreviewStep::Completed {} => true,
                    PreviewStep::Failed { message } => valid_message(message),
                }),
        }
    }
}
