//! Profile views emit intents. Storage and device application stay in the app.
use super::common::*;
use crate::{
    app::ProfileApplication,
    ui::{
        icons::Icon,
        state::Route,
        theme::{self, FontRole, home as h, metrics as m, profiles as p, shell as s},
        widgets as w,
    },
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{device::*, settings::*, workspace::*};
use std::collections::BTreeSet;

pub(crate) const EDIT_SAVED_SETTINGS: &str = "Edit saved settings";

pub(crate) fn saved_mouse_route(profile: &SavedProfile, device: DeviceId) -> Route {
    let has_buttons = profile
        .mouse_keys
        .get(&device)
        .is_some_and(|rows| !rows.is_empty())
        || profile
            .mouse_buttons
            .get(&device)
            .is_some_and(|rows| !rows.is_empty())
        || profile
            .mouse_macros
            .get(&device)
            .is_some_and(|rows| !rows.is_empty())
        || profile
            .mouse_layer_triggers
            .get(&device)
            .is_some_and(|rows| !rows.is_empty());
    if has_buttons {
        Route::SavedMouseButtons(profile.id, device)
    } else if profile
        .imported_mice
        .get(&device)
        .is_some_and(|mouse| mouse.editable_performance().is_some())
    {
        Route::SavedMousePerformance(profile.id, device)
    } else {
        Route::SavedMouseLighting(profile.id, device)
    }
}

pub(crate) fn saved_mouse_choices(profile: &SavedProfile) -> Vec<(DeviceId, String)> {
    let candidates: Vec<_> = profile
        .mouse_keys
        .iter()
        .filter_map(|(&device, bindings)| (!bindings.is_empty()).then_some(device))
        .chain(
            profile
                .mouse_macros
                .iter()
                .filter_map(|(&device, bindings)| (!bindings.is_empty()).then_some(device)),
        )
        .chain(
            profile
                .mouse_layer_triggers
                .iter()
                .filter_map(|(&device, bindings)| (!bindings.is_empty()).then_some(device)),
        )
        .chain(
            profile
                .mouse_buttons
                .iter()
                .filter_map(|(&device, bindings)| (!bindings.is_empty()).then_some(device)),
        )
        .chain(profile.imported_mice.iter().filter_map(|(&device, mouse)| {
            (mouse.editable_performance().is_some() || mouse.editable_lighting().is_some())
                .then_some(device)
        }))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|device| Some((device, profile.saved_mouse_name(device)?)))
        .collect();
    candidates
        .iter()
        .enumerate()
        .map(|(index, &(device, model))| {
            let duplicate = candidates
                .iter()
                .filter(|(_, other_model)| *other_model == model)
                .count()
                > 1;
            let label = if duplicate {
                format!("{model} · {}", index + 1)
            } else {
                model.to_owned()
            };
            (device, label)
        })
        .collect()
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Profiles,
    Rules,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProfileSource {
    #[default]
    CurrentSettings,
    NagaDefaults,
    ViperMiniDefaults,
    BasiliskV3Defaults,
    CobraProDefaults,
    DeathAdderV3ProDefaults,
    DeathAdderV3ProHyperPollingDefaults,
    HuntsmanV3ProDefaults,
    KeyboardDefaults(u32),
    MouseDefaults(u32),
    AudioDefaults(SavedHeadsetModel),
    MatDefaults(SavedMatModel),
}

#[derive(Debug, Clone)]
pub enum Dialog {
    New {
        name: String,
        description: String,
        source: ProfileSource,
    },
    Rename {
        id: razinux_core::ProfileId,
        name: String,
        description: String,
    },
    Duplicate {
        id: razinux_core::ProfileId,
        name: String,
    },
    Delete(razinux_core::ProfileId),
    Rule(AppRule),
    Import {
        path: String,
        bundle: Option<ProfileBundle>,
        policy: ImportConflict,
    },
    Export {
        path: String,
        bundle: ProfileBundle,
        replace: bool,
    },
}
#[derive(Default)]
pub struct PageState {
    pub focus_profile: Option<razinux_core::ProfileId>,
    pub loading: bool,
    pub tab: Tab,
    pub dialog: Option<Dialog>,
    pub error: Option<String>,
    pub waiting: bool,
    pub focus_cancel: bool,
    pub epoch: u64,
    pub picking: bool,
    pub writing: bool,
    pub(crate) synapse_import: Option<crate::profile_files::SynapseImport>,
}
impl PageState {
    pub fn new_rule(&mut self, profile: razinux_core::ProfileId, window_class: String) {
        self.open(Dialog::Rule(AppRule {
            id: razinux_core::ProfileId::new_v4(),
            label: window_class.chars().take(128).collect(),
            window_class,
            profile,
            enabled: true,
        }));
    }

    pub fn open(&mut self, dialog: Dialog) {
        self.dialog = Some(dialog);
        self.loading = false;
        self.picking = false;
        self.synapse_import = None;
        self.error = None;
        self.waiting = false;
        self.focus_cancel = true;
        self.epoch = self.epoch.wrapping_add(1);
    }
}
pub enum Action {
    Activate(razinux_core::ProfileId),
    EditSavedMouse(razinux_core::ProfileId, DeviceId),
    EditSavedKeyboard(razinux_core::ProfileId, DeviceId),
    EditSavedHeadset(razinux_core::ProfileId, DeviceId),
    EditSavedMat(razinux_core::ProfileId, DeviceId),
    AssignNaga(
        razinux_core::ProfileId,
        DeviceId,
        razinux_core::inventory::UsbConnectionId,
    ),
    Create {
        name: String,
        description: String,
        source: ProfileSource,
    },
    Edit(WorkspaceEdit),
    Import(ProfileBundle, ImportConflict),
    Load(String),
    SelectSynapseRecord(usize),
    ChooseFile,
    PickWindow,
    BeginExport(razinux_core::ProfileId),
    Write(String, ProfileBundle, bool),
}
pub struct Data<'a> {
    pub workspace: &'a Workspace,
    pub devices: &'a [Device],
    pub wired_naga: &'a [razinux_core::inventory::UsbConnection],
    pub application: Option<&'a ProfileApplication>,
    pub busy: bool,
    pub picking_window: bool,
    pub foreground_note: Option<&'a str>,
    pub interactive: bool,
}
pub fn show(ui: &mut Ui, content: Rect, data: &Data<'_>, state: &mut PageState) -> Vec<Action> {
    let rect = Rect::from_min_max(
        content.min + Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y),
        content.max - Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y),
    );
    if data.workspace.profiles.is_empty() {
        state.tab = Tab::Profiles;
    }
    let id = Id::unique("profiles");
    label(
        ui,
        id.with("title"),
        rect.min,
        "Profiles",
        FontRole::PageTitle,
    );
    hint(
        ui,
        id.with("subtitle"),
        rect.min + Vec2::new(s::ZERO, theme::mouse::SUBTITLE_Y),
        "A profile holds settings for every device. Razinux can switch by focused app.",
    );
    let mut actions = vec![];
    let locked = state.dialog.is_some() || data.busy || !data.interactive;
    let top = rect.top() + p::HEADER_BUTTON_Y;
    let primary = if state.tab == Tab::Profiles {
        "New profile"
    } else {
        "New rule"
    };
    let secondary = if state.tab == Tab::Profiles {
        "Import"
    } else {
        "Pick a window"
    };
    let a = w::icon_text_width(ui, primary);
    let b = w::button_width(ui, secondary);
    let ar = Rect::from_min_size(
        Pos2::new(rect.right() - a, top),
        Vec2::new(a, theme::CONTROL_HEIGHT),
    );
    if !data.workspace.profiles.is_empty()
        && w::icon_text_button(
            ui,
            id.with("new"),
            ar,
            Icon::Plus,
            primary,
            w::ButtonKind::Primary,
            !locked,
        )
        .clicked()
    {
        if state.tab == Tab::Profiles {
            state.open(Dialog::New {
                name: "New profile".into(),
                description: String::new(),
                source: ProfileSource::default(),
            });
        } else if let Some(profile) = data.workspace.fallback_profile {
            state.new_rule(profile, String::new());
        }
    }
    let br = Rect::from_min_size(
        Pos2::new(
            if data.workspace.profiles.is_empty() {
                rect.right() - b
            } else {
                ar.left() - p::BUTTON_GAP - b
            },
            top,
        ),
        Vec2::new(b, theme::CONTROL_HEIGHT),
    );
    if w::button(
        ui,
        id.with("secondary"),
        br,
        secondary,
        w::ButtonKind::Normal,
        !locked
            && (state.tab == Tab::Profiles
                || (!data.picking_window && data.workspace.fallback_profile.is_some())),
    )
    .on_hover_text(if state.tab == Tab::Rules {
        "Select a window to fill its class in a new rule"
    } else {
        "Import a profile or macro"
    })
    .clicked()
    {
        if state.tab == Tab::Rules {
            actions.push(Action::PickWindow);
        } else {
            state.open(Dialog::Import {
                path: String::new(),
                bundle: None,
                policy: ImportConflict::KeepBoth,
            });
        }
    }
    if !data.workspace.profiles.is_empty() {
        let tabs = Rect::from_min_size(
            Pos2::new(br.left() - p::BUTTON_GAP - p::TABS_WIDTH, top),
            Vec2::new(p::TABS_WIDTH, theme::CONTROL_HEIGHT),
        );
        scope(ui, tabs, id.with("tabs-scope"), |ui| {
            if locked {
                ui.disable();
            }
            w::segmented(
                ui,
                id.with("tabs"),
                &mut state.tab,
                &[(Tab::Profiles, "Profiles"), (Tab::Rules, "App switching")],
            );
        });
    }
    let body = Rect::from_min_max(rect.min + Vec2::new(s::ZERO, p::HEADER), rect.max);
    scope(ui, body, id.with("body"), |ui| {
        if locked {
            ui.disable();
        }
        if data.workspace.profiles.is_empty() {
            empty(ui, body, state);
        } else {
            egui::ScrollArea::vertical()
                .id_salt(id.with("scroll"))
                .show(ui, |ui| {
                    if state.tab == Tab::Profiles {
                        cards::show(ui, body.width(), data, state, &mut actions);
                    } else {
                        rules::show(ui, body.width(), data, state, &mut actions);
                    }
                });
        }
    });
    if state.dialog.is_some() {
        dialogs::show(ui, data, state, &mut actions);
    }
    actions
}
fn empty(ui: &mut Ui, body: Rect, state: &mut PageState) {
    let id = Id::unique("profiles-empty");
    let group = Rect::from_center_size(body.center(), Vec2::new(h::EMPTY_WIDTH, h::EMPTY_HEIGHT));
    let icon = Rect::from_min_size(
        Pos2::new(group.center().x - h::EMPTY_ICON / 2., group.top()),
        Vec2::splat(h::EMPTY_ICON),
    );
    w::dashed_panel_at(ui, icon, h::EMPTY_RADIUS, theme::KEY_STROKE);
    Icon::Profiles.paint(
        ui,
        Rect::from_center_size(icon.center(), Vec2::splat(h::EMPTY_ICON_SIZE)),
        theme::MUTED,
    );
    let title = w::galley(
        ui,
        "Save your first profile",
        FontRole::EmptyTitle,
        theme::TEXT,
    );
    w::accessible_galley(
        ui,
        id.with("title"),
        Pos2::new(
            group.center().x - title.size().x / 2.,
            group.top() + h::EMPTY_TITLE,
        ),
        title,
        theme::TEXT,
    );
    let copy = Rect::from_min_size(
        group.min + Vec2::new(s::ZERO, h::EMPTY_COPY),
        Vec2::new(h::EMPTY_WIDTH, p::FORM_ERROR),
    );
    let g = w::centred_wrapped_galley(
        ui,
        "Your devices are using their current settings. Save them as a profile to switch between setups, or to restore them later.",
        FontRole::Body,
        theme::MUTED,
        copy.width(),
    );
    let pos = Pos2::new(group.center().x - g.size().x / 2., copy.top());
    w::accessible_galley(ui, id.with("copy"), pos, g, theme::MUTED);
    let text = "Save current settings as a profile";
    let width = w::icon_text_width(ui, text);
    let r = Rect::from_center_size(
        Pos2::new(
            group.center().x,
            group.top() + h::EMPTY_ACTIONS + theme::CONTROL_HEIGHT / 2.,
        ),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    if w::icon_text_button(
        ui,
        id.with("create"),
        r,
        Icon::Plus,
        text,
        w::ButtonKind::Primary,
        true,
    )
    .clicked()
    {
        state.open(Dialog::New {
            name: "New profile".into(),
            description: String::new(),
            source: ProfileSource::default(),
        });
    }
}
fn kind(settings: &DeviceSettings) -> &'static str {
    match settings {
        DeviceSettings::Mouse(_) => "Mouse",
        DeviceSettings::Keyboard(_) => "Keyboard",
        DeviceSettings::Headset(_) => "Headset",
        DeviceSettings::Lighting(_) => "Lighting device",
    }
}
fn mouse_summary(sensitivity: &razinux_core::settings::Sensitivity, polling_hz: u16) -> String {
    let dpi = sensitivity
        .stages
        .get(sensitivity.active)
        .copied()
        .unwrap_or_default();
    let dpi = if dpi[0] == dpi[1] {
        dpi[0].to_string()
    } else {
        format!("{} × {}", dpi[0], dpi[1])
    };
    format!("{dpi} DPI · {polling_hz} Hz")
}

fn summary(settings: &DeviceSettings) -> String {
    match settings {
        DeviceSettings::Mouse(s) => mouse_summary(&s.sensitivity, s.polling_hz),
        DeviceSettings::Keyboard(s) => format!(
            "{} layers · {} remaps",
            s.lighting.layers.iter().filter(|l| l.enabled).count(),
            s.keymap.iter().map(Vec::len).sum::<usize>()
        ),
        _ => {
            let light = settings.lighting();
            match light.zones.first() {
                None => "No configured lighting".into(),
                Some(zone)
                    if light.zones.iter().any(|z| {
                        z.effect != zone.effect
                            || z.color != zone.color
                            || z.brightness_pct != zone.brightness_pct
                    }) =>
                {
                    "Different effects by zone".into()
                }
                Some(zone)
                    if zone.effect == Effect::Static
                        && zone.color == [theme::TEXT.r(), theme::TEXT.g(), theme::TEXT.b()] =>
                {
                    "Static white".into()
                }
                Some(zone) => super::home::effect_label(zone.effect).into(),
            }
        }
    }
}
mod cards;
mod dialogs;
mod rules;
