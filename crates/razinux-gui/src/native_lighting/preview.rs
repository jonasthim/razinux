use super::{LightingRead, ServiceConfig, UsbConnectionId};
use crate::{native_read::ConnectionRead, ui::widgets::parse_hex_rgb};
use razinux_core::{
    ipc::{
        LightingPreviewBreathing, LightingPreviewEffect, LightingPreviewOutcome,
        LightingPreviewTidal, PreviewStep,
    },
    settings::Rgb,
    workspace::{SavedEffectColor, SavedMouseEffect, SavedMouseLighting},
};
use std::{
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct Preview {
    request: ConnectionRead<LightingPreviewOutcome>,
    hex: String,
    queued: Option<LightingPreviewEffect>,
    active: Option<LightingPreviewEffect>,
    restored: bool,
}

impl Preview {
    pub(super) fn clear(&mut self) {
        self.request.clear();
        self.hex.clear();
        self.queued = None;
        self.active = None;
        self.restored = false;
    }

    pub(super) fn pending(&self) -> bool {
        self.request.pending() || self.queued.is_some()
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
            self.preview.queued = effect.filter(|effect| Some(*effect) != self.preview.active);
            self.preview.restored = false;
        }
    }

    pub fn discard_queued_preview(&mut self) {
        self.preview.queued = None;
    }

    pub fn queue_saved_preview(
        &mut self,
        handle: UsbConnectionId,
        previous: SavedMouseLighting,
        edited: SavedMouseLighting,
    ) {
        let effect = saved_effect_preview(edited);
        if effect != saved_effect_preview(previous) {
            self.queue_effect_preview(handle, effect);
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
            || (self.preview_enabled(handle) && saved_effect_preview(edited).is_some())
        {
            self.preview_caption()
        } else {
            "SAVED SETTINGS · PREVIEW UNAVAILABLE"
        }
    }

    pub fn preview_caption(&self) -> &'static str {
        if self.preview.pending() {
            "Previewing lighting…"
        } else if self.preview.restored {
            "Preview complete · Original settings restored"
        } else {
            "Live preview · Sent to the device as you edit"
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
            result.unwrap_or_else(unconfirmed)
        });
        match &outcome {
            Some(LightingPreviewOutcome::Attempted {
                stream,
                reset: PreviewStep::Completed {},
                restored: PreviewStep::Completed {},
            }) => {
                self.preview.restored = matches!(stream, PreviewStep::Completed {});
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
            self.preview.restored = false;
            self.preview.request.start_with(
                handle,
                config,
                "lighting-preview",
                move |client, stop| {
                    let deadline = Instant::now() + effect.result_lifetime();
                    let job = match client.start_lighting_effect_preview(handle, effect) {
                        Ok(job) => job,
                        Err(error) => return Ok(unconfirmed(error.to_string())),
                    };
                    while Instant::now() < deadline && !stop.load(Ordering::Acquire) {
                        match client.poll_lighting_preview(handle, job) {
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
        SavedMouseEffect::Static { color } => LightingPreviewEffect::Static { colour: color },
        SavedMouseEffect::Spectrum => LightingPreviewEffect::Spectrum {},
        SavedMouseEffect::Breathing {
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
        SavedMouseEffect::Tidal {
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
        SavedMouseEffect::Reactive { .. } | SavedMouseEffect::Audio { .. } => return None,
    })
}
