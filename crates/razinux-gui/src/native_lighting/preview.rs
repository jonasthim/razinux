use super::{LightingRead, ServiceConfig, UsbConnectionId};
use crate::{native_read::ConnectionRead, ui::widgets::parse_hex_rgb};
use razinux_core::{
    ipc::{
        LightingPreviewBreathing, LightingPreviewEffect, LightingPreviewOutcome,
        LightingPreviewTidal, PreviewStep,
    },
    settings::Rgb,
    workspace::{SavedEffectColor, SavedLightingEffect, SavedMouseLighting},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct Preview {
    request: ConnectionRead<LightingPreviewOutcome>,
    hex: String,
    queued: Option<LightingPreviewEffect>,
    active: Option<LightingPreviewEffect>,
    stop_request: Option<Arc<AtomicBool>>,
    completion: Option<&'static str>,
}

impl Preview {
    pub(super) fn clear(&mut self) {
        self.request.clear();
        self.hex.clear();
        self.queued = None;
        self.active = None;
        self.stop_request = None;
        self.completion = None;
    }

    pub(super) fn pending(&self) -> bool {
        self.request.pending() || self.queued.is_some()
    }

    fn stopping(&self) -> bool {
        self.stop_request
            .as_ref()
            .is_some_and(|request| request.load(Ordering::Acquire))
    }
}

impl LightingRead {
    pub fn preview_enabled(&self, handle: UsbConnectionId) -> bool {
        matches!(self.read.result(handle), Some(Ok(read)) if read.preview_enabled)
    }

    pub fn preview_hex(&mut self, handle: UsbConnectionId) -> Option<&mut String> {
        self.preview_enabled(handle)
            .then_some(&mut self.preview.hex)
    }

    pub fn preview_colour(&self) -> Option<Rgb> {
        parse_hex_rgb(&self.preview.hex)
    }

    pub fn queue_preview(&mut self, handle: UsbConnectionId) {
        let effect = self
            .preview_colour()
            .map(|colour| LightingPreviewEffect::Static { colour });
        self.queue_effect_preview(handle, effect);
    }

    pub fn queue_effect_preview(
        &mut self,
        handle: UsbConnectionId,
        effect: Option<LightingPreviewEffect>,
    ) {
        if (self.preview_enabled(handle) || self.read.pending_for(handle)) && !self.applying() {
            self.preview.queued = effect
                .filter(|effect| self.preview.stopping() || Some(*effect) != self.preview.active);
            self.preview.completion = None;
        }
    }

    pub fn stop_preview(&mut self) {
        self.preview.queued = None;
        if let Some(request) = &self.preview.stop_request {
            request.store(true, Ordering::Release);
        }
    }

    pub fn queue_saved_preview(
        &mut self,
        handle: UsbConnectionId,
        previous: SavedMouseLighting,
        edited: SavedMouseLighting,
    ) {
        let effect = saved_effect_preview(edited);
        if effect != saved_effect_preview(previous) {
            if effect.is_some() {
                self.queue_effect_preview(handle, effect);
            } else {
                self.stop_preview();
            }
        }
    }

    pub fn saved_preview_caption(
        &self,
        handle: UsbConnectionId,
        edited: SavedMouseLighting,
    ) -> &'static str {
        if self.read.pending_for(handle) {
            "Checking device preview…"
        } else if self.preview.pending()
            || self.preview.completion.is_some()
            || (self.preview_enabled(handle) && saved_effect_preview(edited).is_some())
        {
            self.preview_caption()
        } else {
            "SAVED SETTINGS · PREVIEW UNAVAILABLE"
        }
    }

    pub fn preview_caption(&self) -> &'static str {
        if self.preview.stopping() {
            "Stopping lighting preview…"
        } else if self.preview.pending() {
            "Previewing lighting…"
        } else {
            self.preview
                .completion
                .unwrap_or("Live preview · Sent to the device as you edit")
        }
    }

    pub fn poll_preview(
        &mut self,
        current: Option<UsbConnectionId>,
        config: Option<&ServiceConfig>,
    ) -> Option<LightingPreviewOutcome> {
        self.preview.request.poll(current);
        let handle = current?;
        let outcome = self.preview.request.take_result(handle).map(|result| {
            self.preview.active = None;
            self.preview.stop_request = None;
            result.unwrap_or_else(unconfirmed)
        });
        match &outcome {
            Some(LightingPreviewOutcome::Attempted {
                stream,
                reset: PreviewStep::Completed {},
                restored: PreviewStep::Completed {},
            }) => {
                self.preview.completion = match stream {
                    PreviewStep::Completed {} => {
                        Some("Preview complete · Original settings restored")
                    }
                    PreviewStep::Stopped {} => Some("Preview stopped · Original settings restored"),
                    PreviewStep::Failed { .. } => None,
                };
            }
            Some(LightingPreviewOutcome::StoppedBeforeWrite {}) => {
                self.preview.completion = Some("Preview stopped");
            }
            Some(
                LightingPreviewOutcome::Attempted { .. }
                | LightingPreviewOutcome::Unconfirmed { .. },
            ) => {
                self.clear();
                self.editor.forget_undo(handle);
                return outcome;
            }
            _ => {}
        }
        if let Some(config) = config
            && self.preview_enabled(handle)
            && !self.applying()
            && !self.preview.request.pending()
            && let Some(effect) = self.preview.queued.take()
        {
            self.preview.active = Some(effect);
            self.preview.completion = None;
            let stop_request = Arc::new(AtomicBool::new(false));
            self.preview.stop_request = Some(stop_request.clone());
            self.preview.request.start_with(
                handle,
                config,
                "lighting-preview",
                move |client, disconnected| {
                    let deadline = Instant::now() + effect.result_lifetime();
                    if stop_request.load(Ordering::Acquire) {
                        return Ok(LightingPreviewOutcome::StoppedBeforeWrite {});
                    }
                    let job = match client.start_lighting_effect_preview(handle, effect) {
                        Ok(job) => job,
                        Err(error) => return Ok(unconfirmed(error.to_string())),
                    };
                    let mut stop_sent = false;
                    while Instant::now() < deadline && !disconnected.load(Ordering::Acquire) {
                        let status = if !stop_sent && stop_request.load(Ordering::Acquire) {
                            stop_sent = true;
                            client.stop_lighting_preview(handle, job)
                        } else {
                            client.poll_lighting_preview(handle, job)
                        };
                        match status {
                            Ok(Some(outcome)) => return Ok(outcome),
                            Ok(None) => thread::sleep(Duration::from_millis(100)),
                            Err(error) => return Ok(unconfirmed(error.to_string())),
                        }
                    }
                    Ok(unconfirmed("The lighting preview was not confirmed."))
                },
            );
        }
        outcome
    }
}

fn unconfirmed(message: impl Into<String>) -> LightingPreviewOutcome {
    LightingPreviewOutcome::Unconfirmed {
        message: message.into(),
    }
}

fn saved_effect_preview(lighting: SavedMouseLighting) -> Option<LightingPreviewEffect> {
    if lighting
        .brightness
        .is_some_and(|brightness| !brightness.enabled)
    {
        return None;
    }
    use SavedEffectColor::{Blank, Rgb};
    Some(match lighting.quick_effect? {
        SavedLightingEffect::Static { color } => LightingPreviewEffect::Static { colour: color },
        SavedLightingEffect::Spectrum => LightingPreviewEffect::Spectrum {},
        SavedLightingEffect::Breathing {
            first,
            second,
            random,
        } => {
            let colours = match (random, first, second) {
                (true, ..) => LightingPreviewBreathing::Random {},
                (false, Rgb(first), Rgb(second)) => {
                    LightingPreviewBreathing::Dual { first, second }
                }
                (false, Rgb(colour), Blank) | (false, Blank, Rgb(colour)) => {
                    LightingPreviewBreathing::Single { colour }
                }
                (false, Blank, Blank) => return None,
            };
            LightingPreviewEffect::Breathing { colours }
        }
        SavedLightingEffect::Tidal {
            first,
            second,
            random,
            direction,
        } => {
            let colours = match (random, first, second) {
                (true, ..) => LightingPreviewTidal::Random {},
                (false, Rgb(first), Rgb(second)) => LightingPreviewTidal::Fixed { first, second },
                _ => return None,
            };
            LightingPreviewEffect::Tidal { colours, direction }
        }
        SavedLightingEffect::Reactive { .. }
        | SavedLightingEffect::Audio { .. }
        | SavedLightingEffect::Wave { .. }
        | SavedLightingEffect::Fire
        | SavedLightingEffect::Starlight { .. }
        | SavedLightingEffect::Radiate { .. }
        | SavedLightingEffect::Ripple { .. }
        | SavedLightingEffect::Ambient { .. }
        | SavedLightingEffect::Wheel { .. }
        | SavedLightingEffect::CynosaPro { .. } => return None,
    })
}
