use super::*;
use razinux_core::{ProfileId, workspace::Macro};

pub(crate) struct SavedMacroEditor {
    layer: SavedKeyboardLayer,
    key: String,
    macro_id: ProfileId,
    playback: w::MacroPlaybackDraft,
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
        Some(Self {
            layer,
            key: key.to_owned(),
            macro_id,
            playback: w::MacroPlaybackDraft::new(playback.unwrap_or(MacroBindingPlayback::Once)),
        })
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
        editor.playback.show(ui, id, |_| true);
        let valid = data.interactive && macro_choices.iter().any(|(id, _)| *id == editor.macro_id);
        assignment_dialog_actions(ui, id, "Done", valid)
    });
    match modal.inner {
        Some(KeyboardKeyAction::Choose) => {
            let editor = draft.take()?;
            let playback = editor.playback.playback();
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
