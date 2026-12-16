use super::{dropdown, number_field};
use crate::ui::theme::metrics as m;
use eframe::egui::{Id, Ui};
use razinux_core::workspace::MacroBindingPlayback;
use std::num::NonZeroU32;

const DEFAULT_REPEAT_COUNT: u16 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Playback {
    Once,
    Repeat,
    WhileHeld,
    Toggle,
    Queue,
}

pub(crate) struct MacroPlaybackDraft {
    mode: Playback,
    count: u16,
}

impl MacroPlaybackDraft {
    pub(crate) fn new(playback: MacroBindingPlayback) -> Self {
        let mode = match playback {
            MacroBindingPlayback::Repeat(_) => Playback::Repeat,
            MacroBindingPlayback::WhileHeld => Playback::WhileHeld,
            MacroBindingPlayback::Toggle => Playback::Toggle,
            MacroBindingPlayback::Queue => Playback::Queue,
            _ => Playback::Once,
        };
        let count = match playback {
            MacroBindingPlayback::Repeat(count) => count.get() as u16,
            _ => DEFAULT_REPEAT_COUNT,
        };
        Self { mode, count }
    }

    fn binding_for(&self, mode: Playback) -> MacroBindingPlayback {
        match mode {
            Playback::Once => MacroBindingPlayback::Once,
            Playback::Repeat => MacroBindingPlayback::Repeat(
                NonZeroU32::new(u32::from(self.count)).unwrap_or(NonZeroU32::MIN),
            ),
            Playback::WhileHeld => MacroBindingPlayback::WhileHeld,
            Playback::Toggle => MacroBindingPlayback::Toggle,
            Playback::Queue => MacroBindingPlayback::Queue,
        }
    }

    pub(crate) fn playback(&self) -> MacroBindingPlayback {
        self.binding_for(self.mode)
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        id: Id,
        supports: impl Fn(MacroBindingPlayback) -> bool,
    ) {
        let width = ui.available_width();
        let choices: Vec<_> = [
            (Playback::Once, "Once"),
            (Playback::Repeat, "Repeat"),
            (Playback::WhileHeld, "While held"),
            (Playback::Toggle, "Toggle"),
            (Playback::Queue, "Queue"),
        ]
        .into_iter()
        .filter(|&(mode, _)| supports(self.binding_for(mode)))
        .collect();
        dropdown(
            ui,
            id.with("playback"),
            "Playback",
            &mut self.mode,
            &choices,
            width,
        );
        if self.mode == Playback::Repeat {
            ui.add_space(m::CARD_GAP);
            ui.label("Repeat count");
            number_field(
                ui,
                id.with("repeat"),
                "Repeat count",
                &mut self.count,
                MacroBindingPlayback::REPEAT_COUNT_RANGE,
                "",
                width,
            );
        }
    }
}
