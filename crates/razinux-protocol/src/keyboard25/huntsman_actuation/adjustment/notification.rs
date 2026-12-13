//! Adjustment notifications at the Synapse Protocol 2.5 event-parser boundary.

const NOTIFICATION_RECORD: u8 = 5;
const ADJUSTMENT_EVENT: u8 = 66;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Actuation,
    RapidTrigger,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Notification {
    Active(Setting),
    Idle,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    Truncated,
    InvalidFlags([u8; 2]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transition {
    Entered(Setting),
    Finished(Setting),
}

/// This decodes the observed vendor bridge record. The caller must separately
/// identify the endpoint and obtain that record from its transport.
pub fn decode(bytes: &[u8]) -> Result<Option<Notification>, DecodeError> {
    let [NOTIFICATION_RECORD, ADJUSTMENT_EVENT, fields @ ..] = bytes else {
        return Ok(None);
    };
    let [actuation, rapid_trigger, ..] = fields else {
        return Err(DecodeError::Truncated);
    };
    let notification = match [*actuation, *rapid_trigger] {
        [0, 0] => Notification::Idle,
        [1, 0 | 1] => Notification::Active(Setting::Actuation),
        [0, 1] => Notification::Active(Setting::RapidTrigger),
        unknown => return Err(DecodeError::InvalidFlags(unknown)),
    };
    Ok(Some(notification))
}

/// Keep one tracker per admitted source. Feed it notifications in arrival order.
#[derive(Debug, Default)]
pub struct Tracker {
    active: Option<Setting>,
}

impl Tracker {
    pub fn observe(
        &mut self,
        notification: Notification,
        factory_preset: bool,
    ) -> Option<Transition> {
        match notification {
            Notification::Active(_) if factory_preset => None,
            Notification::Active(setting) => {
                self.active = Some(setting);
                Some(Transition::Entered(setting))
            }
            Notification::Idle => self.active.take().map(Transition::Finished),
        }
    }
}
