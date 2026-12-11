use super::{AssignmentLayer, NagaButton, NagaButtonObservation};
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
    pub const BUTTON: NagaButton = NagaButton::Side6;

    pub fn from_observation(observation: &NagaButtonObservation) -> Option<Self> {
        if observation.sideplate_status != 4 {
            return None;
        }
        let report = |layer| {
            observation
                .rows(layer)
                .iter()
                .find(|sample| sample.button == Self::BUTTON)
                .map(|sample| &sample.report)
        };
        let normal = report(AssignmentLayer::Normal)?;
        let alternate = report(AssignmentLayer::Hypershift)?;
        [Self::AssignKeySeven, Self::RestoreKeySix]
            .into_iter()
            .find(|draft| draft.plan().matches_readback(normal, alternate))
    }

    pub fn baseline(self) -> SideButtonKey {
        match self {
            Self::AssignKeySeven => SideButtonKey::Six,
            Self::RestoreKeySix => SideButtonKey::Seven,
        }
    }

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
