use super::ButtonAssignmentReport;
pub use razinux_protocol::viper_buttons::edit::ViperButtonEdit;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum ViperButtonApplyOutcome {
    Verified { report: ButtonAssignmentReport },
    BeforeWrite { message: String },
    BaselineChanged {},
    Unconfirmed { message: String },
}

impl ViperButtonApplyOutcome {
    pub fn is_valid_for(&self, edit: ViperButtonEdit) -> bool {
        match self {
            Self::Verified { report } => edit.verifies(report),
            Self::BaselineChanged {} => true,
            Self::BeforeWrite { message } | Self::Unconfirmed { message } => {
                !message.is_empty() && message.chars().count() <= 256
            }
        }
    }
}
