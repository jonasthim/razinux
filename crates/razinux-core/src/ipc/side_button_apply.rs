use razinux_protocol::naga_pro::wired_side_button_edit::WiredSideButtonEdit;
use serde::{Deserialize, Serialize};

/// The only two staged operations exercised by the isolated wired remap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SideButtonApplyDraft {
    AssignKeySeven,
    RestoreKeySix,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SideButtonKey {
    Six,
    Seven,
}

impl SideButtonApplyDraft {
    pub fn plan(self) -> WiredSideButtonEdit {
        let edit = WiredSideButtonEdit::key_six_to_seven();
        match self {
            Self::AssignKeySeven => edit,
            Self::RestoreKeySix => edit.restoration(),
        }
    }

    pub fn target(self) -> SideButtonKey {
        match self {
            Self::AssignKeySeven => SideButtonKey::Seven,
            Self::RestoreKeySix => SideButtonKey::Six,
        }
    }

    pub fn accepts_outcome(self, outcome: &SideButtonApplyOutcome) -> bool {
        match outcome {
            SideButtonApplyOutcome::Verified { key } => self.target() == *key,
            SideButtonApplyOutcome::BeforeWrite { message }
            | SideButtonApplyOutcome::Unconfirmed { message } => {
                !message.is_empty() && message.chars().count() <= 256
            }
            SideButtonApplyOutcome::BaselineChanged {} => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum SideButtonApplyOutcome {
    Verified { key: SideButtonKey },
    BeforeWrite { message: String },
    BaselineChanged {},
    Unconfirmed { message: String },
}
