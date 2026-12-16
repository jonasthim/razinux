use super::*;
use razinux_core::workspace::MAX_KEYBOARD_REPEAT_RATE;

const DEFAULT_REPEAT_RATE: u16 = 7;
const RIGHT_SUPER: u8 = 0xe7;
const MODIFIER_GROUPS: [&[(Option<u8>, &str)]; 4] = [
    &[
        (None, "No Shift"),
        (Some(0xe1), "Left Shift"),
        (Some(0xe5), "Right Shift"),
    ],
    &[
        (None, "No Control"),
        (Some(0xe0), "Left Control"),
        (Some(0xe4), "Right Control"),
    ],
    &[
        (None, "No Alt"),
        (Some(0xe2), "Left Alt"),
        (Some(0xe6), "Right Alt"),
    ],
    &[
        (None, "No Super"),
        (Some(0xe3), "Left Super"),
        (Some(RIGHT_SUPER), "Right Super"),
    ],
];

pub(crate) struct SavedChordEditor {
    layer: SavedKeyboardLayer,
    input: String,
    output: u8,
    use_modifiers: bool,
    modifiers: Vec<u8>,
    repeat: bool,
    repeat_rate: u16,
}

impl SavedChordEditor {
    pub(super) fn new(
        layer: usize,
        input: &str,
        tap: &Assignment,
        saved: Option<&SavedKeyboardAction>,
    ) -> Option<Self> {
        let layer = [SavedKeyboardLayer::Base, SavedKeyboardLayer::Second]
            .get(layer)
            .copied()?;
        let Assignment::Key(output) = tap else {
            return None;
        };
        let output = output.parse().ok()?;
        let (modifiers, repeat) = match saved {
            Some(SavedKeyboardAction::Key {
                modifiers,
                repeat_per_second,
                ..
            }) => (modifiers.clone(), *repeat_per_second),
            _ => (Vec::new(), None),
        };
        Some(Self {
            layer,
            input: input.to_owned(),
            output,
            use_modifiers: !modifiers.is_empty(),
            modifiers,
            repeat: repeat.is_some(),
            repeat_rate: repeat.map_or(DEFAULT_REPEAT_RATE, u16::from),
        })
    }

    fn selected_side(&self, group: usize) -> Option<u8> {
        MODIFIER_GROUPS[group]
            .iter()
            .filter_map(|(usage, _)| *usage)
            .find(|usage| self.modifiers.contains(usage))
    }

    fn select_side(&mut self, group: usize, side: Option<u8>) {
        self.modifiers = (0..MODIFIER_GROUPS.len())
            .filter_map(|index| {
                if index == group {
                    side
                } else {
                    self.selected_side(index)
                }
            })
            .collect();
    }
}

pub(super) fn show(
    ui: &Ui,
    id: Id,
    interactive: bool,
    draft: &mut Option<SavedChordEditor>,
) -> Option<PageAction> {
    let editor = draft.as_mut()?;
    let modal = assignment_dialog(ui.ctx(), id, "Modifiers and repeat", |ui| {
        if w::toggle(
            ui,
            id.with("modifiers"),
            "Use modifiers",
            &mut editor.use_modifiers,
        )
        .changed()
            && !editor.use_modifiers
        {
            editor.modifiers.clear();
        }
        if editor.use_modifiers {
            for (group, choices) in MODIFIER_GROUPS.into_iter().enumerate() {
                ui.add_space(m::CARD_GAP);
                let mut side = editor.selected_side(group);
                let choices: Vec<_> = choices
                    .iter()
                    .copied()
                    .filter(|(usage, _)| *usage != Some(RIGHT_SUPER) || *usage == side)
                    .collect();
                if w::segmented(ui, id.with(("modifier", group)), &mut side, &choices).changed() {
                    editor.select_side(group, side);
                }
            }
        }
        ui.add_space(m::CARD_GAP);
        w::toggle(ui, id.with("repeat"), "Repeat", &mut editor.repeat);
        if editor.repeat {
            ui.add_space(m::CARD_GAP);
            ui.label("Repeat rate");
            w::number_field(
                ui,
                id.with("repeat-rate"),
                "Repeat rate",
                &mut editor.repeat_rate,
                Range {
                    min: 1,
                    max: u16::from(MAX_KEYBOARD_REPEAT_RATE),
                    step: 1,
                },
                "/s",
                ui.available_width(),
            );
        }
        assignment_dialog_actions(ui, id, "Done", interactive)
    });
    match modal.inner {
        Some(KeyboardKeyAction::Choose) => {
            let editor = draft.take()?;
            Some(PageAction::SavedDigitalKey {
                layer: editor.layer,
                key: editor.input,
                action: SavedKeyboardAction::Key {
                    usage: editor.output,
                    modifiers: editor.modifiers,
                    repeat_per_second: editor.repeat.then_some(editor.repeat_rate as u8),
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
