use super::{DesktopApp, workspace_actions::AfterCommit};
use crate::{
    keyboard_geometry::{self, Position},
    ui::{
        chrome,
        overlays::{self, DockAction},
        screens::{common, keyboard, keyboard_edit::KeyboardEdit, lighting},
        state::{DeviceSection, DockState, Route},
    },
};
use eframe::egui::{Id, Rect, Ui};
use razinux_core::{
    ProfileId,
    device::{CapLevel, Capability, Connection, Device, DeviceId, DeviceKind, Limits},
    inventory::{InventoryPhase, UsbConnectionId},
    settings::{Assignment, DeviceSettings, KeyRemap, KeyboardSettings},
    synapse4::{blackwidow_v4_key_name, saved_keyboard_usage},
    workspace::{
        AnalogKeyboardModel, DigitalKeyboardModel, ImportedKeyboardProfile, Macro, ProfileBundle,
        SavedBrightnessEdit, SavedContinuousRapidTriggerEdit, SavedEffectEdit, SavedGameModeEdit,
        SavedGameModeSetting, SavedHuntsmanKeyEdit, SavedKeyboardAction, SavedKeyboardAssignment,
        SavedKeyboardLayer, SavedSnapTapEdit, SavedSnapTapSetting, SavedStageEdit, Workspace,
        WorkspaceEdit,
    },
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn saved_assignments(
    workspace: &Workspace,
    profile: ProfileId,
    device: DeviceId,
) -> Option<&ImportedKeyboardProfile> {
    let saved = workspace
        .profiles
        .iter()
        .find(|saved| saved.id == profile)?;
    saved.imported_keyboards.get(&device)
}

pub(super) struct Draft {
    base: ImportedKeyboardProfile,
    edited: ImportedKeyboardProfile,
    key_edits: Vec<SavedHuntsmanKeyEdit>,
    game_mode_edits: Vec<SavedGameModeSetting>,
    page: keyboard::PageState,
    lighting: lighting::SavedEffectControls,
}

impl Draft {
    fn new(base: &ImportedKeyboardProfile) -> Self {
        Self {
            base: base.clone(),
            edited: base.clone(),
            key_edits: Vec::new(),
            game_mode_edits: Vec::new(),
            page: keyboard::PageState::default(),
            lighting: lighting::SavedEffectControls::default(),
        }
    }

    pub(super) fn dirty(&self) -> bool {
        self.base != self.edited
    }

    pub(super) fn mark_saved(&mut self) {
        self.base.clone_from(&self.edited);
        self.key_edits.clear();
        self.game_mode_edits.clear();
    }

    fn changes(&self) -> usize {
        let (Some(base), Some(edited)) = (
            self.base.digital_assignments(),
            self.edited.digital_assignments(),
        ) else {
            if let (
                ImportedKeyboardProfile::HuntsmanV3Pro {
                    actuation: base,
                    snap_tap: base_snap_tap,
                    game_mode: base_game_mode,
                    ..
                },
                ImportedKeyboardProfile::HuntsmanV3Pro {
                    actuation: edited,
                    snap_tap: edited_snap_tap,
                    game_mode: edited_game_mode,
                    ..
                },
            ) = (&self.base, &self.edited)
            {
                let saved: BTreeMap<_, _> = base
                    .keys
                    .iter()
                    .map(|row| ((&row.input_id, row.layer), row))
                    .collect();
                let edits: BTreeMap<_, _> = edited
                    .keys
                    .iter()
                    .map(|row| ((&row.input_id, row.layer), row))
                    .collect();
                return count_changes(&saved, &edits)
                    + usize::from(base_snap_tap != edited_snap_tap)
                    + usize::from(base_game_mode != edited_game_mode)
                    + usize::from(self.base.brightness() != self.edited.brightness())
                    + usize::from(self.base.quick_effect() != self.edited.quick_effect())
                    + usize::from(
                        base.continuous_rapid_trigger != edited.continuous_rapid_trigger,
                    );
            }
            return 0;
        };
        let saved: BTreeMap<_, _> = base
            .iter()
            .map(|row| ((row.layer, row.input_usage), row))
            .collect();
        let edits: BTreeMap<_, _> = edited
            .iter()
            .map(|row| ((row.layer, row.input_usage), row))
            .collect();
        count_changes(&saved, &edits)
            + usize::from(self.base.game_mode() != self.edited.game_mode())
            + usize::from(self.base.brightness() != self.edited.brightness())
            + usize::from(self.base.quick_effect() != self.edited.quick_effect())
    }

    fn edit(&mut self, edit: KeyboardEdit) {
        let family = self.edited.digital_family();
        let Some(edited) = self.edited.digital_assignments_mut() else {
            return;
        };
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
        let row = edited
            .iter()
            .position(|row| row.layer == layer && row.input_usage == input);
        let Some(tap) = tap else {
            if let Some(row) = row {
                edited.remove(row);
            }
            return;
        };
        let Some(input_id) = blackwidow_v4_key_name(input)
            .filter(|_| family.is_none_or(|model| model.input_usages().contains(&input)))
        else {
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
                let (modifiers, repeat_per_second) = match row.map(|row| &edited[row].action) {
                    Some(SavedKeyboardAction::Key {
                        modifiers,
                        repeat_per_second,
                        ..
                    }) => (modifiers.clone(), *repeat_per_second),
                    _ => (Vec::new(), None),
                };
                if usage == input && modifiers.is_empty() && repeat_per_second.is_none() {
                    if let Some(row) = row {
                        edited.remove(row);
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
            edited[row].action = action;
        } else {
            edited.push(SavedKeyboardAssignment {
                input_id: input_id.to_owned(),
                input_usage: input,
                layer,
                action,
            });
        }
    }

    fn edit_blackwidow_assignment(
        &mut self,
        layer: SavedKeyboardLayer,
        key: &str,
        action: SavedKeyboardAction,
    ) {
        let family = self.edited.digital_family();
        let Some(assignments) = self.edited.digital_assignments_mut() else {
            return;
        };
        let Some((usage, input_id)) = key.parse::<u8>().ok().and_then(|usage| {
            blackwidow_v4_key_name(usage)
                .filter(|_| family.is_none_or(|model| model.input_usages().contains(&usage)))
                .map(|name| (usage, name))
        }) else {
            return;
        };
        if matches!(&action, SavedKeyboardAction::Key {
            usage: output,
            modifiers,
            repeat_per_second: None,
        } if *output == usage && modifiers.is_empty())
        {
            assignments.retain(|row| row.layer != layer || row.input_usage != usage);
            return;
        }
        if let Some(row) = assignments
            .iter_mut()
            .find(|row| row.layer == layer && row.input_usage == usage)
        {
            row.action = action;
        } else {
            assignments.push(SavedKeyboardAssignment {
                input_id: input_id.to_owned(),
                input_usage: usage,
                layer,
                action,
            });
        }
    }

    fn edit_huntsman_key(&mut self, edit: SavedHuntsmanKeyEdit) {
        if let (
            ImportedKeyboardProfile::HuntsmanV3Pro {
                actuation: base, ..
            },
            ImportedKeyboardProfile::HuntsmanV3Pro {
                family, actuation, ..
            },
        ) = (&self.base, &mut self.edited)
            && edit.apply_for(*family, &mut actuation.keys).is_ok()
        {
            if actuation.keys != base.keys {
                self.key_edits.push(edit);
            } else {
                self.key_edits.clear();
            }
        }
    }

    fn edit_continuous_rapid_trigger(&mut self, enabled: bool) {
        if let (
            ImportedKeyboardProfile::HuntsmanV3Pro {
                actuation: base, ..
            },
            ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. },
        ) = (&self.base, &mut self.edited)
        {
            let saved = base.continuous_rapid_trigger;
            actuation.continuous_rapid_trigger = if enabled == saved.unwrap_or_default() {
                saved
            } else {
                Some(enabled)
            };
        }
    }
    fn edit_game_mode(&mut self, change: SavedGameModeSetting) {
        if !self.edited.edit_game_mode(change.clone()) {
            return;
        }
        if self.edited.game_mode() == self.base.game_mode() {
            self.game_mode_edits.clear();
        } else {
            self.game_mode_edits.push(change);
        }
    }

    fn pending_game_mode(&self) -> Option<SavedGameModeEdit> {
        let expected = self.base.game_mode()?;
        (self.edited.game_mode().as_ref() != Some(&expected)).then(|| SavedGameModeEdit {
            expected,
            changes: self.game_mode_edits.clone(),
        })
    }

    fn edit_snap_tap(&mut self, change: SavedSnapTapSetting) {
        if let ImportedKeyboardProfile::HuntsmanV3Pro { snap_tap, .. } = &mut self.edited
            && let Some(next) = snap_tap.clone().unwrap_or_default().with_setting(change)
        {
            *snap_tap = Some(next);
        }
    }
}

fn count_changes<K: Ord, V: Eq>(saved: &BTreeMap<K, V>, edits: &BTreeMap<K, V>) -> usize {
    edits
        .iter()
        .filter(|(id, row)| saved.get(id) != Some(row))
        .count()
        + saved.keys().filter(|id| !edits.contains_key(id)).count()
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
    saved: &ImportedKeyboardProfile,
    macros: &[Macro],
) -> (Device, KeyboardSettings, keyboard::SavedKeysOptions) {
    let standard_geometry = keyboard_geometry::geometry(Position::Ansi, |usage| {
        (blackwidow_v4_key_name(usage), None)
    });
    let mut names: BTreeMap<_, _> = standard_geometry
        .iter()
        .map(|key| (key.usage, key.definition.name.clone()))
        .collect();
    let geometry = if let Some(model) = saved.digital_family() {
        keyboard_geometry::saved_digital_geometry(model)
    } else if let Some(model) = saved
        .analog_family()
        .filter(|model| *model != razinux_core::workspace::AnalogKeyboardModel::HuntsmanV3Pro)
    {
        keyboard_geometry::saved_analog_geometry(model)
    } else {
        standard_geometry
    };
    names.extend(
        geometry
            .iter()
            .map(|key| (key.usage, key.definition.name.clone())),
    );
    let inputs: BTreeSet<_> = geometry
        .iter()
        .filter(|key| {
            blackwidow_v4_key_name(key.usage).is_some()
                && saved
                    .digital_family()
                    .is_none_or(|model| model.input_usages().contains(&key.usage))
                && saved.analog_family().is_none_or(|model| {
                    model == razinux_core::workspace::AnalogKeyboardModel::HuntsmanV3Pro
                        || model.input_usages().contains(&key.usage)
                })
        })
        .map(|key| key.usage.to_string())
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
    let mut analog = None;
    match saved {
        ImportedKeyboardProfile::BlackWidowV4 { assignments, .. }
        | ImportedKeyboardProfile::Digital { assignments, .. } => {
            for row in assignments {
                let layer = usize::from(row.layer == SavedKeyboardLayer::Second);
                let code = row.input_usage.to_string();
                summaries[layer].insert(code.clone(), describe(&row.action, &names, macros));
                settings.keymap[layer].push(KeyRemap {
                    key: code,
                    on_tap: display_assignment(&row.action),
                    on_hold: None,
                });
            }
        }
        ImportedKeyboardProfile::HuntsmanV3Pro {
            family,
            actuation,
            snap_tap,
            ..
        } => {
            let mut layers = [BTreeMap::new(), BTreeMap::new()];
            for row in &actuation.keys {
                let Some(usage) = saved_keyboard_usage(&row.input_id) else {
                    continue;
                };
                let stage_views = [0, 1].map(|stage| {
                    let action = row.stage_assignments.get(stage)?.as_ref()?;
                    Some(keyboard::SavedStageView {
                        action: action.clone(),
                        summary: describe(action, &names, macros),
                        remove_deeper: (stage == 1)
                            .then(|| {
                                SavedStageEdit::remove_deeper(
                                    &actuation.keys,
                                    &row.input_id,
                                    row.layer,
                                )
                            })
                            .flatten(),
                        restore_default: (stage == 0)
                            .then(|| {
                                SavedStageEdit::restore_default(
                                    &actuation.keys,
                                    &row.input_id,
                                    row.layer,
                                )
                            })
                            .flatten(),
                    })
                });
                let Some(first) = stage_views.iter().flatten().next() else {
                    continue;
                };
                let layer = usize::from(row.layer == SavedKeyboardLayer::Second);
                let code = usage.to_string();
                let summary = stage_views
                    .iter()
                    .enumerate()
                    .filter_map(|(stage, item)| {
                        item.as_ref()
                            .map(|item| format!("Stage {} · {}", stage + 1, item.summary))
                    })
                    .collect::<Vec<_>>()
                    .join(" / ");
                summaries[layer].insert(code.clone(), summary);
                settings.keymap[layer].push(KeyRemap {
                    key: code.clone(),
                    on_tap: display_assignment(&first.action),
                    on_hold: None,
                });
                layers[layer].insert(code, stage_views);
            }
            analog = Some(keyboard::SavedAnalogOptions {
                family: *family,
                layers,
                keys: actuation.keys.clone(),
                snap_tap: snap_tap.clone(),
                continuous_rapid_trigger: actuation.continuous_rapid_trigger.unwrap_or_default(),
            });
        }
    }
    let display = Device {
        id: device,
        model: saved.name().into(),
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
        keyboard::SavedKeysOptions {
            inputs,
            summaries,
            analog,
            digital: saved.digital_assignments().map(|assignments| {
                let mut layers = [BTreeMap::new(), BTreeMap::new()];
                for row in assignments {
                    layers[usize::from(row.layer == SavedKeyboardLayer::Second)]
                        .insert(row.input_usage.to_string(), row.action.clone());
                }
                layers
            }),
        },
    )
}

fn display_assignment(action: &SavedKeyboardAction) -> Assignment {
    match action {
        SavedKeyboardAction::Key { usage, .. } => Assignment::Key(usage.to_string()),
        SavedKeyboardAction::Disabled => Assignment::Disabled,
        SavedKeyboardAction::Macro { macro_id, .. } => Assignment::Macro(*macro_id),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum GearKeyboardTarget {
    Existing(ProfileId, DeviceId),
    New,
    Choose,
}

fn gear_keyboard_target(workspace: &Workspace, product: u32) -> GearKeyboardTarget {
    let digital = DigitalKeyboardModel::from_product(product);
    let analogue = AnalogKeyboardModel::from_product(product);
    let matches: Vec<_> = workspace
        .profiles
        .iter()
        .flat_map(|profile| {
            profile
                .imported_keyboards
                .iter()
                .filter(move |(_, keyboard)| {
                    digital.is_some_and(|family| keyboard.digital_family() == Some(family))
                        || analogue.is_some_and(|family| keyboard.analog_family() == Some(family))
                })
                .map(move |(&device, _)| (profile.id, device))
        })
        .collect();
    let active: Vec<_> = matches
        .iter()
        .copied()
        .filter(|(profile, _)| Some(*profile) == workspace.active_profile)
        .collect();
    match (active.as_slice(), matches.as_slice()) {
        ([(profile, device)], _) | ([], [(profile, device)]) => {
            GearKeyboardTarget::Existing(*profile, *device)
        }
        ([], []) => GearKeyboardTarget::New,
        _ => GearKeyboardTarget::Choose,
    }
}

impl DesktopApp {
    pub(super) fn open_keyboard_from_gear(&mut self, handle: UsbConnectionId) {
        use crate::ui::screens::profiles::{Dialog, ProfileSource, Tab};
        use crate::ui::state::{NoticeKind, RailPage};
        let Some((product, name)) = self
            .backend
            .inventory()
            .filter(|view| view.status.phase == InventoryPhase::Ready)
            .and_then(|view| view.usb_connections().ok())
            .and_then(|connections| {
                connections
                    .into_iter()
                    .find(|connection| connection.handle == handle)
            })
            .and_then(|connection| {
                ProfileBundle::keyboard_stock_for_usb(
                    connection.parent.vendor_id,
                    connection.parent.product_id,
                )
            })
        else {
            return;
        };
        match gear_keyboard_target(&self.workspace, product) {
            GearKeyboardTarget::Existing(profile, device) => {
                self.navigate(Route::SavedKeyboardKeys(profile, device));
            }
            target => {
                let route = Route::Page(RailPage::Profiles);
                self.navigate(route);
                if self.route != route {
                    return;
                }
                self.profile_pages.tab = Tab::Profiles;
                if target == GearKeyboardTarget::New {
                    self.profile_pages.open(Dialog::New {
                        name: format!("{name} profile"),
                        description: String::new(),
                        source: if product == 678 {
                            ProfileSource::HuntsmanV3ProDefaults
                        } else {
                            ProfileSource::KeyboardDefaults(product)
                        },
                    });
                } else {
                    self.notices.push(
                        NoticeKind::Information,
                        "Choose a saved profile".into(),
                        format!("Several saved profiles match {name}. Choose the profile to edit."),
                        self.started.elapsed().as_millis() as u64,
                    );
                }
            }
        }
    }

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
        page.saved_keys_panel = keyboard::SavedKeysPanel::Assignments;
        page.rapid_trigger_targets.clear();
    }

    pub(super) fn saved_keyboard_side(&mut self, ui: &mut Ui, window: Rect) -> bool {
        let (profile, device, section) = match self.route {
            Route::SavedKeyboardKeys(profile, device) => (profile, device, DeviceSection::Keys),
            Route::SavedKeyboardOverview(profile, device) => {
                (profile, device, DeviceSection::Overview)
            }
            Route::SavedKeyboardLighting(profile, device) => {
                (profile, device, DeviceSection::Lighting)
            }
            _ => return false,
        };
        let Some(profile) = self
            .workspace
            .profiles
            .iter()
            .find(|saved| saved.id == profile)
        else {
            return false;
        };
        let Some(keyboard) = profile.imported_keyboards.get(&device) else {
            return false;
        };
        let mut sections = Vec::new();
        if keyboard.game_mode().is_some() {
            sections.push(DeviceSection::Overview);
        }
        if keyboard.brightness().is_some() || keyboard.quick_effect().is_some() {
            sections.push(DeviceSection::Lighting);
        }
        sections.push(DeviceSection::Keys);
        if let Some(route) = chrome::saved_keyboard_side(
            ui,
            window,
            profile,
            device,
            keyboard.name(),
            section,
            &sections,
        ) {
            self.navigate(route);
        }
        true
    }

    pub(super) fn show_saved_keyboard(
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
        if !draft.dirty() && &draft.base != assignments {
            draft.base.clone_from(assignments);
            draft.edited.clone_from(assignments);
            draft.lighting = Default::default();
        }
        let (display, settings, options) = preview(device, &draft.edited, &self.workspace.macros);
        let data = common::PageData {
            device: &display,
            settings: &DeviceSettings::Keyboard(settings),
            profile: self
                .workspace
                .profiles
                .iter()
                .find(|saved| saved.id == profile)
                .map_or("", |saved| saved.name.as_str()),
            interactive,
            macros: &self.workspace.macros,
        };
        if matches!(self.route, Route::SavedKeyboardLighting(..)) {
            ui.add_enabled_ui(interactive, |ui| {
                keyboard::show_saved_lighting(
                    ui,
                    content,
                    &data,
                    &mut draft.edited,
                    &mut draft.lighting,
                );
            });
            return;
        }
        let actions = if matches!(self.route, Route::SavedKeyboardOverview(..))
            && let Some(game_mode) = draft.edited.game_mode()
        {
            keyboard::show_saved_overview(
                ui,
                content,
                &data,
                game_mode,
                draft.edited.game_mode_is_global(),
            )
        } else {
            keyboard::show_saved_keys(ui, content, &data, &mut draft.page, &options)
        };
        let mut next_route = None;
        for action in actions {
            if interactive {
                match action {
                    common::PageAction::Keyboard(edit) => draft.edit(edit),
                    common::PageAction::SavedKeyboardStage(edit) => {
                        draft.edit_huntsman_key(SavedHuntsmanKeyEdit::Stage(edit));
                    }
                    common::PageAction::SavedKeyRapidTrigger(edit) => {
                        draft.edit_huntsman_key(SavedHuntsmanKeyEdit::RapidTrigger(edit));
                    }
                    common::PageAction::SavedRapidTriggerSync(edit) => {
                        draft.edit_huntsman_key(SavedHuntsmanKeyEdit::SyncRapidTrigger(edit));
                    }
                    common::PageAction::SavedContinuousRapidTrigger(enabled) => {
                        draft.edit_continuous_rapid_trigger(enabled);
                    }
                    common::PageAction::SavedSnapTap(change) => draft.edit_snap_tap(change),
                    common::PageAction::SavedGameMode(change) => draft.edit_game_mode(change),
                    common::PageAction::Open(DeviceSection::Keys) => {
                        next_route = Some(Route::SavedKeyboardKeys(profile, device));
                    }
                    common::PageAction::SavedDigitalKey { layer, key, action } => {
                        draft.edit_blackwidow_assignment(layer, &key, action);
                    }
                    _ => {}
                }
            }
        }
        if let Some(route) = next_route {
            self.navigate(route);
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
            Some(DockAction::Discard) => {
                draft.edited.clone_from(&draft.base);
                draft.key_edits.clear();
                draft.game_mode_edits.clear();
                draft.lighting = Default::default();
            }
            Some(DockAction::Save) => {
                let edit = match (&draft.base, &draft.edited) {
                    (
                        ImportedKeyboardProfile::BlackWidowV4 {
                            assignments: base, ..
                        }
                        | ImportedKeyboardProfile::Digital {
                            assignments: base, ..
                        },
                        ImportedKeyboardProfile::BlackWidowV4 {
                            assignments: edited,
                            ..
                        }
                        | ImportedKeyboardProfile::Digital {
                            assignments: edited,
                            ..
                        },
                    ) => WorkspaceEdit::EditBlackWidowSettings {
                        profile,
                        device,
                        expected: base.clone(),
                        assignments: edited.clone(),
                        game_mode: draft.pending_game_mode(),
                        brightness: draft
                            .base
                            .brightness()
                            .zip(draft.edited.brightness())
                            .and_then(|(expected, edited)| {
                                (expected != edited)
                                    .then_some(SavedBrightnessEdit { expected, edited })
                            }),
                        quick_effect: draft.edited.quick_effect().and_then(|edited| {
                            let expected = draft.base.quick_effect();
                            (expected != Some(edited))
                                .then_some(SavedEffectEdit { expected, edited })
                        }),
                    },
                    (
                        ImportedKeyboardProfile::HuntsmanV3Pro {
                            actuation: base,
                            snap_tap: base_snap_tap,
                            ..
                        },
                        ImportedKeyboardProfile::HuntsmanV3Pro {
                            actuation: edited,
                            snap_tap: edited_snap_tap,
                            ..
                        },
                    ) => WorkspaceEdit::EditHuntsmanSettings {
                        profile,
                        device,
                        changes: draft.key_edits.clone(),
                        game_mode: draft.pending_game_mode(),
                        brightness: draft
                            .base
                            .brightness()
                            .zip(draft.edited.brightness())
                            .and_then(|(expected, edited)| {
                                (expected != edited)
                                    .then_some(SavedBrightnessEdit { expected, edited })
                            }),
                        quick_effect: draft.edited.quick_effect().and_then(|edited| {
                            let expected = draft.base.quick_effect();
                            (expected != Some(edited))
                                .then_some(SavedEffectEdit { expected, edited })
                        }),
                        snap_tap: edited_snap_tap.as_ref().and_then(|setting| {
                            (edited_snap_tap != base_snap_tap).then(|| SavedSnapTapEdit {
                                expected: base_snap_tap.clone(),
                                setting: setting.clone(),
                            })
                        }),
                        continuous_rapid_trigger: edited.continuous_rapid_trigger.and_then(
                            |enabled| {
                                (Some(enabled) != base.continuous_rapid_trigger).then_some(
                                    SavedContinuousRapidTriggerEdit {
                                        expected: base.continuous_rapid_trigger,
                                        enabled,
                                    },
                                )
                            },
                        ),
                    },
                    _ => return,
                };
                let mut next = self.workspace.clone();
                let result = next.edit(edit).map_err(Into::into).and_then(|result| {
                    self.begin_commit(
                        next,
                        AfterCommit::SavedKeyboardSettings(profile, device),
                        result,
                    )
                });
                if let Err(error) = result {
                    self.workspace_failure("Could not save keyboard settings", &error.to_string());
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod gear_keyboard_tests {
    use super::*;
    use razinux_core::workspace::ImportConflict;

    #[test]
    fn gear_selection_prefers_a_unique_active_model_and_preserves_ambiguity() {
        let mut workspace = Workspace::default();
        let product = 590;
        assert_eq!(
            gear_keyboard_target(&workspace, product),
            GearKeyboardTarget::New
        );
        let first = ProfileBundle::keyboard_default_profile("First".into(), 590).unwrap();
        let first_id = first.profile.id;
        let first_device = *first.profile.imported_keyboards.keys().next().unwrap();
        workspace
            .import_profile(first, ImportConflict::Reject)
            .unwrap();
        assert_eq!(
            gear_keyboard_target(&workspace, product),
            GearKeyboardTarget::Existing(first_id, first_device)
        );

        let other = ProfileBundle::keyboard_default_profile("Other model".into(), 600).unwrap();
        workspace
            .import_profile(other, ImportConflict::Reject)
            .unwrap();
        let next = ProfileBundle::keyboard_default_profile("Second".into(), 590).unwrap();
        let next_id = next.profile.id;
        let next_device = *next.profile.imported_keyboards.keys().next().unwrap();
        workspace
            .import_profile(next, ImportConflict::Reject)
            .unwrap();
        workspace.active_profile = None;
        assert_eq!(
            gear_keyboard_target(&workspace, product),
            GearKeyboardTarget::Choose
        );
        workspace.active_profile = Some(next_id);
        assert_eq!(
            gear_keyboard_target(&workspace, product),
            GearKeyboardTarget::Existing(next_id, next_device)
        );

        let extra =
            ProfileBundle::keyboard_default_profile("Additional keyboard".into(), 590).unwrap();
        workspace
            .profiles
            .iter_mut()
            .find(|profile| profile.id == next_id)
            .unwrap()
            .imported_keyboards
            .extend(extra.profile.imported_keyboards);
        assert_eq!(
            gear_keyboard_target(&workspace, product),
            GearKeyboardTarget::Choose
        );
    }

    #[test]
    fn gear_selection_matches_analogue_families_independently() {
        let mut workspace = Workspace::default();
        let product = 742;
        assert_eq!(
            gear_keyboard_target(&workspace, product),
            GearKeyboardTarget::New
        );
        let digital = ProfileBundle::keyboard_default_profile("Digital".into(), 590).unwrap();
        workspace
            .import_profile(digital, ImportConflict::Reject)
            .unwrap();
        let other = ProfileBundle::keyboard_default_profile("Other analogue".into(), 719).unwrap();
        workspace
            .import_profile(other, ImportConflict::Reject)
            .unwrap();
        assert_eq!(
            gear_keyboard_target(&workspace, product),
            GearKeyboardTarget::New
        );
        let matching = ProfileBundle::keyboard_default_profile("Matching".into(), product).unwrap();
        let id = matching.profile.id;
        let device = *matching.profile.imported_keyboards.keys().next().unwrap();
        workspace
            .import_profile(matching, ImportConflict::Reject)
            .unwrap();
        assert_eq!(
            gear_keyboard_target(&workspace, product),
            GearKeyboardTarget::Existing(id, device)
        );
        let another = ProfileBundle::keyboard_default_profile("Another".into(), product).unwrap();
        workspace
            .import_profile(another, ImportConflict::Reject)
            .unwrap();
        workspace.active_profile = None;
        assert_eq!(
            gear_keyboard_target(&workspace, product),
            GearKeyboardTarget::Choose
        );
        workspace.active_profile = Some(id);
        assert_eq!(
            gear_keyboard_target(&workspace, product),
            GearKeyboardTarget::Existing(id, device)
        );
    }
}
