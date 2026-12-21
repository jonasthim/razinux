use crate::{native_read::ConnectionRead, workspace_connection::ServiceConfig};
use razinux_core::{
    inventory::UsbConnectionId,
    ipc::{NagaEffectsObservation, NagaLightingObservation},
};
use razinux_service::session::Client;
use std::io;

#[cfg(feature = "naga-lighting-editor")]
mod apply;
#[cfg(feature = "naga-lighting-editor")]
mod preview;
#[cfg(feature = "naga-lighting-editor")]
pub(crate) use apply::LightingDock;

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
mod wheel_trial;

#[derive(Default)]
pub(crate) struct LightingRead {
    read: ConnectionRead<Readout>,
    effects: ConnectionRead<NagaEffectsObservation>,
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    pub wheel_trial: wheel_trial::WheelTrial,
    #[cfg(feature = "naga-lighting-editor")]
    editor: apply::Editor,
    #[cfg(feature = "naga-lighting-editor")]
    preview: preview::Preview,
}

struct Readout {
    observation: NagaLightingObservation,
    #[cfg(feature = "naga-lighting-editor")]
    lab_enabled: bool,
    #[cfg(feature = "naga-lighting-editor")]
    preview_enabled: bool,
}

impl LightingRead {
    pub fn pending(&self) -> bool {
        #[cfg(feature = "naga-wired-wheel-lighting-trial")]
        if self.wheel_trial.pending() {
            return true;
        }
        #[cfg(feature = "naga-lighting-editor")]
        if self.applying() || self.preview.pending() {
            return true;
        }
        self.read.pending() || self.effects.pending()
    }

    /// Saved-profile editing may be opened during a read-only observation,
    /// but a physical apply or lighting preview must finish first.
    pub fn writing(&self) -> bool {
        #[cfg(feature = "naga-wired-wheel-lighting-trial")]
        if self.wheel_trial.applying() {
            return true;
        }
        #[cfg(feature = "naga-lighting-editor")]
        if self.applying() || self.preview.pending() {
            return true;
        }
        false
    }

    pub fn reading(&self) -> bool {
        self.read.pending()
    }

    pub fn result(
        &self,
        handle: UsbConnectionId,
    ) -> Option<Result<&NagaLightingObservation, &str>> {
        self.read
            .result(handle)
            .map(|result| result.map(|reading| &reading.observation))
    }

    pub fn effects_reading(&self) -> bool {
        self.effects.pending()
    }

    pub fn effect_result(
        &self,
        handle: UsbConnectionId,
    ) -> Option<Result<&NagaEffectsObservation, &str>> {
        self.effects.result(handle)
    }

    pub fn editing(&self) -> bool {
        #[cfg(feature = "naga-wired-wheel-lighting-trial")]
        if self.wheel_trial.has_draft() {
            return true;
        }
        #[cfg(feature = "naga-lighting-editor")]
        if self.editor.has_draft() {
            return true;
        }
        false
    }

    pub fn leave_view(&mut self) {
        if self.writing() {
            self.clear();
            return;
        }
        #[cfg(feature = "naga-wired-wheel-lighting-trial")]
        self.wheel_trial.discard();
        #[cfg(feature = "naga-lighting-editor")]
        {
            self.editor.clear_draft();
            self.preview.clear();
        }
    }

    pub fn clear(&mut self) {
        self.read.clear();
        self.effects.clear();
        #[cfg(feature = "naga-wired-wheel-lighting-trial")]
        self.wheel_trial.clear();
        #[cfg(feature = "naga-lighting-editor")]
        {
            self.editor.clear_draft();
            self.preview.clear();
        }
    }

    pub fn start(&mut self, handle: UsbConnectionId, config: &ServiceConfig) {
        if self.pending() {
            return;
        }
        #[cfg(feature = "naga-lighting-editor")]
        {
            self.editor.clear_draft();
            self.preview.clear();
        }
        self.read.start(
            handle,
            config,
            "lighting",
            razinux_service::session::Client::start_naga_lighting_read,
            |client, handle, job| -> io::Result<Option<Readout>> {
                let Some(observation) = client.poll_naga_lighting_read(handle, job)? else {
                    return Ok(None);
                };
                Ok(Some(Readout {
                    observation,
                    #[cfg(feature = "naga-lighting-editor")]
                    lab_enabled: client.lighting_apply_enabled(handle).unwrap_or(false),
                    #[cfg(feature = "naga-lighting-editor")]
                    preview_enabled: client.lighting_preview_enabled(handle).unwrap_or(false),
                }))
            },
        );
    }

    pub fn poll(&mut self, current: Option<UsbConnectionId>) {
        self.read.poll(current);
        self.effects.poll(current);
        #[cfg(feature = "naga-wired-wheel-lighting-trial")]
        self.wheel_trial.poll(current);
        #[cfg(feature = "naga-lighting-editor")]
        {
            self.recheck_editor(current);
            if current.is_none_or(|handle| {
                !self.preview_enabled(handle) && !self.read.pending_for(handle)
            }) {
                self.preview.clear();
            }
        }
    }

    pub fn start_effects(&mut self, handle: UsbConnectionId, config: &ServiceConfig) {
        if self.pending() {
            return;
        }
        self.effects.start(
            handle,
            config,
            "lighting effects",
            Client::start_naga_effects_read,
            Client::poll_naga_effects_read,
        );
    }
}
