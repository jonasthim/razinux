use super::*;
use razinux_core::{ProfileId, workspace::Macro};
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

pub(crate) struct SavedMacroEditor {
    layer: SavedKeyboardLayer,
    key: String,
    macro_id: ProfileId,
    mode: Playback,
    count: u16,
}

impl SavedMacroEditor {
    pub(super) fn new(
        layer: usize,
        key: &str,
        tap: &Assignment,
        playback: Option<MacroBindingPlayback>,
        macros: &[Macro],
    ) -> Option<Self> {
        let layer = [SavedKeyboardLayer::Base, SavedKeyboardLayer::Second]
            .get(layer)
            .copied()?;
        let macro_id = match tap {
            Assignment::Macro(id) if macros.iter().any(|item| item.id == *id) => *id,
            _ => macros.first()?.id,
        };
        let (mode, count) = match playback {
            Some(MacroBindingPlayback::Repeat(count)) => (Playback::Repeat, count.get() as u16),
            Some(MacroBindingPlayback::WhileHeld) => (Playback::WhileHeld, DEFAULT_REPEAT_COUNT),
            Some(MacroBindingPlayback::Toggle) => (Playback::Toggle, DEFAULT_REPEAT_COUNT),
            Some(MacroBindingPlayback::Queue) => (Playback::Queue, DEFAULT_REPEAT_COUNT),
            _ => (Playback::Once, DEFAULT_REPEAT_COUNT),
        };
        Some(Self {
            layer,
            key: key.to_owned(),
            macro_id,
            mode,
            count,
        })
    }

    fn playback(&self) -> MacroBindingPlayback {
        match self.mode {
            Playback::Once => MacroBindingPlayback::Once,
            Playback::Repeat => MacroBindingPlayback::Repeat(
                NonZeroU32::new(u32::from(self.count)).unwrap_or(NonZeroU32::MIN),
            ),
            Playback::WhileHeld => MacroBindingPlayback::WhileHeld,
            Playback::Toggle => MacroBindingPlayback::Toggle,
            Playback::Queue => MacroBindingPlayback::Queue,
        }
    }
}

pub(super) fn show(
    ui: &Ui,
    id: Id,
    data: &PageData<'_>,
    draft: &mut Option<SavedMacroEditor>,
) -> Option<PageAction> {
    let editor = draft.as_mut()?;
    let macro_choices: Vec<_> = data
        .macros
        .iter()
        .map(|item| (item.id, item.name.as_str()))
        .collect();
    let modal = assignment_dialog(ui.ctx(), id, "Macro", |ui| {
        let width = ui.available_width();
        w::dropdown(
            ui,
            id.with("macro"),
            "Macro",
            &mut editor.macro_id,
            &macro_choices,
            width,
        );
        ui.add_space(m::CARD_GAP);
        w::dropdown(
            ui,
            id.with("playback"),
            "Playback",
            &mut editor.mode,
            &[
                (Playback::Once, "Once"),
                (Playback::Repeat, "Repeat"),
                (Playback::WhileHeld, "While held"),
                (Playback::Toggle, "Toggle"),
                (Playback::Queue, "Queue"),
            ],
            width,
        );
        if editor.mode == Playback::Repeat {
            ui.add_space(m::CARD_GAP);
            ui.label("Repeat count");
            w::number_field(
                ui,
                id.with("repeat"),
                "Repeat count",
                &mut editor.count,
                Range {
                    min: 1,
                    max: 99,
                    step: 1,
                },
                "",
                width,
            );
        }
        let valid = data.interactive && macro_choices.iter().any(|(id, _)| *id == editor.macro_id);
        assignment_dialog_actions(ui, id, "Done", valid)
    });
    match modal.inner {
        Some(KeyboardKeyAction::Choose) => {
            let editor = draft.take()?;
            let playback = editor.playback();
            Some(PageAction::SavedDigitalKey {
                layer: editor.layer,
                key: editor.key,
                action: SavedKeyboardAction::Macro {
                    macro_id: editor.macro_id,
                    playback,
                },
            })
        }
        Some(KeyboardKeyAction::Cancel) => {
            *draft = None;
            None
        }
        None => {
            if modal.should_close() {
                *draft = None;
            }
            None
        }
    }
}
