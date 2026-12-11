use super::{LightingRead, ServiceConfig, UsbConnectionId};
use crate::{native_read::ConnectionRead, ui::widgets::parse_hex_rgb};
use razinux_core::{
    ipc::{LightingPreviewOutcome, PreviewStep},
    settings::Rgb,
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
    queued: Option<Rgb>,
    active: Option<Rgb>,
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
        if self.preview_enabled(handle) && !self.applying() {
            self.preview.queued = self
                .preview_colour()
                .filter(|colour| Some(*colour) != self.preview.active);
            self.preview.restored = false;
        }
    }

    pub fn preview_caption(&self) -> &'static str {
        if self.preview.pending() {
            "Previewing colour…"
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
            && let Some(colour) = self.preview.queued.take()
        {
            self.preview.active = Some(colour);
            self.preview.restored = false;
            self.preview.request.start_with(
                handle,
                config,
                "lighting-preview",
                move |client, stop| {
                    let job = match client.start_lighting_preview(handle, colour) {
                        Ok(job) => job,
                        Err(error) => return Ok(unconfirmed(error.to_string())),
                    };
                    let deadline = Instant::now() + Duration::from_secs(15);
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
