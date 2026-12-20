use crate::{
    native_read::ConnectionRead,
    ui::widgets::parse_hex_rgb,
    workspace_connection::{ServiceConfig, check_cancel},
};
use razinux_core::{
    inventory::UsbConnectionId,
    ipc::wheel_lighting_trial::{
        Outcome, Request, WheelTrialEffect, WiredEffectSnapshot, WiredWheelEffectTrial,
    },
};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub(crate) struct WheelDraft {
    pub static_enabled: bool,
    pub hex: String,
}

impl From<WheelTrialEffect> for WheelDraft {
    fn from(effect: WheelTrialEffect) -> Self {
        let [red, green, blue] = effect.colour().unwrap_or([0x24, 0x68, 0xac]);
        Self {
            static_enabled: effect.colour().is_some(),
            hex: format!("{red:02X}{green:02X}{blue:02X}"),
        }
    }
}

impl WheelDraft {
    fn effect(&self) -> Option<WheelTrialEffect> {
        if self.static_enabled {
            parse_hex_rgb(&self.hex).map(WheelTrialEffect::Static)
        } else {
            Some(WheelTrialEffect::Off)
        }
    }
}

#[derive(Default)]
pub(crate) struct WheelTrial {
    operation: ConnectionRead<Outcome>,
    handle: Option<UsbConnectionId>,
    snapshot: Option<WiredEffectSnapshot>,
    draft: Option<WheelDraft>,
    applying: bool,
    status: Option<String>,
}

impl WheelTrial {
    pub fn pending(&self) -> bool {
        self.operation.pending()
    }

    pub fn applying(&self) -> bool {
        self.applying
    }

    fn stored_effect(&self) -> Option<WheelTrialEffect> {
        WiredWheelEffectTrial::current(self.snapshot.as_ref()?).ok()
    }

    pub fn has_readback(&self, handle: UsbConnectionId) -> bool {
        self.handle == Some(handle) && self.stored_effect().is_some()
    }

    pub fn controls(&self) -> Option<WheelDraft> {
        self.draft
            .clone()
            .or_else(|| self.stored_effect().map(Into::into))
    }

    pub fn selected(&self) -> Option<WheelTrialEffect> {
        match &self.draft {
            Some(draft) => draft.effect(),
            None => self.stored_effect(),
        }
    }

    pub fn has_draft(&self) -> bool {
        self.draft.is_some()
    }

    pub fn can_apply(&self) -> bool {
        self.draft.as_ref().and_then(WheelDraft::effect).is_some()
    }

    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    pub fn select(&mut self, draft: WheelDraft) {
        if let Some(stored) = self.stored_effect()
            && !self.pending()
        {
            self.draft = (draft.effect() != Some(stored)).then_some(draft);
            self.status = None;
        }
    }

    pub fn discard(&mut self) {
        if !self.pending() {
            self.draft = None;
        }
    }

    pub fn clear(&mut self) {
        self.operation.clear();
        self.handle = None;
        self.snapshot = None;
        self.draft = None;
        self.applying = false;
        self.status = None;
    }

    pub fn read(&mut self, handle: UsbConnectionId, config: &ServiceConfig) {
        if !self.pending() {
            self.clear();
            self.start(handle, config, Request::Read {});
        }
    }

    pub fn apply(&mut self, handle: UsbConnectionId, config: &ServiceConfig) {
        if self.handle == Some(handle)
            && !self.pending()
            && let (Some(baseline), Some(effect)) = (
                self.snapshot.clone(),
                self.draft.as_ref().and_then(WheelDraft::effect),
            )
        {
            self.start(handle, config, Request::Apply { baseline, effect });
        }
    }

    fn start(&mut self, handle: UsbConnectionId, config: &ServiceConfig, request: Request) {
        self.handle = Some(handle);
        self.status = None;
        self.applying = matches!(request, Request::Apply { .. });
        self.operation.start_with(
            handle,
            config,
            "wheel lighting",
            move |client, cancelled| {
                let job = client
                    .start_wheel_lighting_trial(handle, request.clone())
                    .map_err(|error| error.to_string())?;
                let deadline = Instant::now() + Duration::from_secs(12);
                while Instant::now() < deadline {
                    check_cancel(Some(cancelled))?;
                    if let Some(outcome) = client
                        .poll_wheel_lighting_trial(handle, job, &request)
                        .map_err(|error| error.to_string())?
                    {
                        return Ok(outcome);
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err("Wheel lighting confirmation timed out".into())
            },
        );
    }

    pub fn poll(&mut self, current: Option<UsbConnectionId>) {
        if self.handle.is_some() && self.handle != current {
            self.clear();
        }
        self.operation.poll(current);
        let Some(handle) = self.handle else {
            return;
        };
        let Some(result) = self.operation.take_result(handle) else {
            return;
        };
        self.applying = false;
        self.draft = None;
        self.snapshot = None;
        self.status = match result {
            Ok(Outcome::Observed { snapshot }) => {
                self.snapshot = Some(snapshot);
                None
            }
            Ok(Outcome::Verified { snapshot }) => {
                self.snapshot = Some(snapshot);
                Some("Device readback confirmed the wheel effect.".into())
            }
            Ok(Outcome::BaselineChanged {}) => {
                Some("The stored lighting changed. Read the wheel effect again.".into())
            }
            Ok(Outcome::BeforeWrite { message } | Outcome::Unconfirmed { message })
            | Err(message) => Some(crate::ui::screens::home::native::escaped(&message)),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_static_hex_cannot_apply_a_previous_colour() {
        let mut trial = WheelTrial {
            draft: Some(WheelDraft {
                static_enabled: true,
                hex: "F".into(),
            }),
            ..Default::default()
        };
        assert!(trial.has_draft());
        assert!(!trial.can_apply());
        assert_eq!(trial.selected(), None);

        trial.draft.as_mut().unwrap().hex = "000000".into();
        assert!(trial.can_apply());
        assert_eq!(trial.selected(), Some(WheelTrialEffect::Static([0, 0, 0])));
    }
}
