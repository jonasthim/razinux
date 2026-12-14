use super::{DesktopApp, workspace_actions::AfterCommit};
use crate::{
    keyboard_geometry::{self, Position},
    ui::{
        chrome,
        overlays::{self, DockAction},
        screens::{common, keyboard, keyboard_edit::KeyboardEdit},
        state::{DockState, Route},
    },
};
use eframe::egui::{Id, Rect, Ui};
use razinux_core::{
    ProfileId,
    device::{CapLevel, Capability, Connection, Device, DeviceId, DeviceKind, Limits},
    settings::{Assignment, DeviceSettings, KeyRemap, KeyboardSettings},
    synapse4::blackwidow_v4_key_name,
    workspace::{
        ImportedKeyboardProfile, Macro, SavedKeyboardAction, SavedKeyboardAssignment,
        SavedKeyboardLayer, Workspace, WorkspaceEdit,
    },
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn saved_assignments(
    workspace: &Workspace,
    profile: ProfileId,
    device: DeviceId,
) -> Option<&[SavedKeyboardAssignment]> {
    let saved = workspace
        .profiles
        .iter()
        .find(|saved| saved.id == profile)?;
    match saved.imported_keyboards.get(&device)? {
        ImportedKeyboardProfile::BlackWidowV4 { assignments } => Some(assignments),
        _ => None,
    }
}

pub(super) struct Draft {
    base: Vec<SavedKeyboardAssignment>,
    edited: Vec<SavedKeyboardAssignment>,
    page: keyboard::PageState,
}

impl Draft {
    fn new(base: &[SavedKeyboardAssignment]) -> Self {
        Self {
            base: base.to_vec(),
            edited: base.to_vec(),
            page: keyboard::PageState::default(),
        }
    }

    pub(super) fn dirty(&self) -> bool {
        self.base != self.edited
    }

    pub(super) fn mark_saved(&mut self) {
        self.base.clone_from(&self.edited);
    }

    fn changes(&self) -> usize {
        let saved: BTreeMap<_, _> = self
            .base
            .iter()
            .map(|row| ((row.layer, row.input_usage), row))
            .collect();
        let edits: BTreeMap<_, _> = self
            .edited
            .iter()
            .map(|row| ((row.layer, row.input_usage), row))
            .collect();
        edits
            .iter()
            .filter(|(id, row)| saved.get(id) != Some(row))
            .count()
            + saved.keys().filter(|id| !edits.contains_key(id)).count()
    }

    fn edit(&mut self, edit: KeyboardEdit) {
        let (layer, code, tap) = match edit {
            KeyboardEdit::Reset { layer, key } => (layer, key, None),
            KeyboardEdit::Remap {
                layer,
                key,
                tap,
                hold: None,
            } => (layer, key, Some(tap)),
            _ => return,
        };
        let Some((layer, input)) = [SavedKeyboardLayer::Base, SavedKeyboardLayer::Second]
            .get(layer)
            .copied()
            .zip(code.parse::<u8>().ok())
        else {
            return;
        };
        let row = self
            .edited
            .iter()
            .position(|row| row.layer == layer && row.input_usage == input);
        let Some(tap) = tap else {
            if let Some(row) = row {
                self.edited.remove(row);
            }
            return;
        };
        let Some(input_id) = blackwidow_v4_key_name(input) else {
            return;
        };
        let action = match tap {
            Assignment::Key(code) => {
                let Ok(usage) = code.parse::<u8>() else {
                    return;
                };
                if blackwidow_v4_key_name(usage).is_none() {
                    return;
                }
                let (modifiers, repeat_per_second) = match row.map(|row| &self.edited[row].action) {
                    Some(SavedKeyboardAction::Key {
                        modifiers,
                        repeat_per_second,
                        ..
                    }) => (modifiers.clone(), *repeat_per_second),
                    _ => (Vec::new(), None),
                };
                if usage == input && modifiers.is_empty() && repeat_per_second.is_none() {
                    if let Some(row) = row {
                        self.edited.remove(row);
                    }
                    return;
                }
                SavedKeyboardAction::Key {
                    usage,
                    modifiers,
                    repeat_per_second,
                }
            }
            Assignment::Disabled => SavedKeyboardAction::Disabled,
            _ => return,
        };
        if let Some(row) = row {
            self.edited[row].action = action;
        } else {
            self.edited.push(SavedKeyboardAssignment {
                input_id: input_id.to_owned(),
                input_usage: input,
                layer,
                action,
            });
        }
    }
}

fn describe(
    action: &SavedKeyboardAction,
    names: &BTreeMap<u8, String>,
    macros: &[Macro],
) -> String {
    let (usage, modifiers, repeat_per_second) = match action {
        SavedKeyboardAction::Disabled => return "Disabled".into(),
        SavedKeyboardAction::Macro { macro_id, playback } => {
            let name = macros
                .iter()
                .find(|item| item.id == *macro_id)
                .map_or("Unavailable", |item| item.name.as_str());
            return format!(
                "Macro: {name} · {}",
                common::macro_playback_label(*playback)
            );
        }
        SavedKeyboardAction::Key {
            usage,
            modifiers,
            repeat_per_second,
        } => (usage, modifiers, repeat_per_second),
    };
    let chord = modifiers
        .iter()
        .chain(std::iter::once(usage))
        .map(|code| {
            names
                .get(code)
                .cloned()
                .unwrap_or_else(|| format!("HID {code}"))
        })
        .collect::<Vec<_>>()
        .join(" + ");
    if let Some(rate) = repeat_per_second {
        format!("{chord} · {rate}/s")
    } else {
        chord
    }
}

fn preview(
    device: DeviceId,
    saved: &[SavedKeyboardAssignment],
    macros: &[Macro],
) -> (Device, KeyboardSettings, keyboard::SavedKeysOptions) {
    let geometry = keyboard_geometry::geometry(Position::Ansi, |usage| {
        (blackwidow_v4_key_name(usage), None)
    });
    let inputs: BTreeSet<_> = geometry
        .iter()
        .filter(|key| blackwidow_v4_key_name(key.usage).is_some())
        .map(|key| key.usage.to_string())
        .collect();
    let names = geometry
        .iter()
        .map(|key| (key.usage, key.definition.name.clone()))
        .collect();
    let keys = geometry
        .into_iter()
        .map(|key| {
            let mut definition = key.definition;
            definition.code = key.usage.to_string();
            definition
        })
        .collect();
    let mut settings = KeyboardSettings {
        lighting: Default::default(),
        keymap: Default::default(),
        game_mode: false,
        polling_hz: 0,
        layout: String::new(),
    };
    let mut summaries = [BTreeMap::new(), BTreeMap::new()];
    for row in saved {
        let layer = usize::from(row.layer == SavedKeyboardLayer::Second);
        let code = row.input_usage.to_string();
        summaries[layer].insert(code.clone(), describe(&row.action, &names, macros));
        let on_tap = match row.action {
            SavedKeyboardAction::Key { usage, .. } => Assignment::Key(usage.to_string()),
            SavedKeyboardAction::Disabled => Assignment::Disabled,
            SavedKeyboardAction::Macro { macro_id, .. } => Assignment::Macro(macro_id),
        };
        settings.keymap[layer].push(KeyRemap {
            key: code,
            on_tap,
            on_hold: None,
        });
    }
    let display = Device {
        id: device,
        model: "Razer BlackWidow V4".into(),
        kind: DeviceKind::Keyboard,
        connection: Connection::Usb,
        connected: false,
        battery_pct: None,
        firmware: None,
        receiver_firmware: None,
        capabilities: [
            (Capability::Keys, CapLevel::Full),
            (Capability::FnLayer, CapLevel::Full),
        ]
        .into(),
        gaps: Default::default(),
        limits: Limits {
            keys,
            ..Default::default()
        },
    };
    (
        display,
        settings,
        keyboard::SavedKeysOptions { inputs, summaries },
    )
}

impl DesktopApp {
    pub(super) fn focus_saved_keyboard_key(
        &mut self,
        profile: ProfileId,
        device: DeviceId,
        layer: usize,
        key: Option<String>,
    ) {
        let Some(assignments) = saved_assignments(&self.workspace, profile, device) else {
            return;
        };
        let page = &mut self
            .saved_keyboard_keys
            .entry((profile, device))
            .or_insert_with(|| Draft::new(assignments))
            .page;
        page.layer = layer;
        page.selected_key = key;
    }

    pub(super) fn saved_keyboard_side(&mut self, ui: &mut Ui, window: Rect) -> bool {
        let Route::SavedKeyboardKeys(profile, device) = self.route else {
            return false;
        };
        let Some(profile) = self
            .workspace
            .profiles
            .iter()
            .find(|saved| saved.id == profile)
        else {
            return false;
        };
        let Some(keyboard @ ImportedKeyboardProfile::BlackWidowV4 { .. }) =
            profile.imported_keyboards.get(&device)
        else {
            return false;
        };
        let model = keyboard.name();
        if let Some(route) = chrome::saved_keyboard_side(ui, window, profile, device, model) {
            self.navigate(route);
        }
        true
    }

    pub(super) fn show_saved_keyboard_keys(
        &mut self,
        ui: &mut Ui,
        content: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        let Some(assignments) = saved_assignments(&self.workspace, profile, device) else {
            common::not_mapped_card(
                ui,
                common::body_rect(content),
                Id::unique("saved-keyboard-missing"),
                "Saved settings unavailable",
            );
            return;
        };
        let interactive = !self.workspace_busy() && !self.search_open;
        let draft = self
            .saved_keyboard_keys
            .entry((profile, device))
            .or_insert_with(|| Draft::new(assignments));
        if !draft.dirty() && draft.base != assignments {
            draft.base = assignments.to_vec();
            draft.edited = assignments.to_vec();
        }
        let (display, settings, options) = preview(device, &draft.edited, &self.workspace.macros);
        let data = common::PageData {
            device: &display,
            settings: &DeviceSettings::Keyboard(settings),
            profile: "",
            interactive,
            macros: &self.workspace.macros,
        };
        for action in keyboard::show_saved_keys(ui, content, &data, &mut draft.page, &options) {
            if interactive && let common::PageAction::Keyboard(edit) = action {
                draft.edit(edit);
            }
        }
    }

    pub(super) fn saved_keyboard_dock(
        &mut self,
        ui: &Ui,
        bounds: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        if self.workspace_busy() {
            return;
        }
        let Some(draft) = self.saved_keyboard_keys.get_mut(&(profile, device)) else {
            return;
        };
        let changes = draft.changes();
        if changes == 0 {
            return;
        }
        match overlays::dock(
            ui,
            bounds,
            DockState::Unsaved {
                changes,
                can_apply: false,
            },
            "",
        ) {
            Some(DockAction::Discard) => draft.edited.clone_from(&draft.base),
            Some(DockAction::Save) => {
                let mut next = self.workspace.clone();
                let result = next
                    .edit(WorkspaceEdit::EditBlackWidowAssignments {
                        profile,
                        device,
                        expected: draft.base.clone(),
                        assignments: draft.edited.clone(),
                    })
                    .map_err(Into::into)
                    .and_then(|result| {
                        self.begin_commit(
                            next,
                            AfterCommit::SavedKeyboardAssignments(profile, device),
                            result,
                        )
                    });
                if let Err(error) = result {
                    self.workspace_failure("Could not save assignments", &error.to_string());
                }
            }
            _ => {}
        }
    }
}
