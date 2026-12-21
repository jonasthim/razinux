//! Fixed window chrome from the supplied Main/Mouse HTML references.
use super::{
    icons::{self, Icon},
    state::{DeviceSection, RailPage, Route, sections},
    theme::{self, FontRole, metrics as m, shell as s},
    widgets as w,
};
use eframe::egui::{self, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use razinux_core::{
    device::{Connection, Device, DeviceId, DeviceKind, Support},
    workspace::{SavedHeadsetModel, SavedProfile},
};
#[derive(Default)]
pub struct Action {
    pub route: Option<Route>,
    pub profile: Option<razinux_core::ProfileId>,
    pub search: bool,
}
pub fn title(
    ui: &mut Ui,
    window: Rect,
    profiles: &[SavedProfile],
    active: Option<razinux_core::ProfileId>,
    search_enabled: bool,
    inventory: Option<&razinux_core::inventory::InventoryView>,
) -> Action {
    let rect = Rect::from_min_size(window.min, Vec2::new(window.width(), theme::TITLE_BAR));
    let p = ui.painter();
    p.rect_filled(rect, egui::CornerRadius::ZERO, theme::CHROME);
    p.line_segment(
        [
            rect.left_bottom() - Vec2::new(s::ZERO, m::HAIRLINE / 2.),
            rect.right_bottom() - Vec2::new(s::ZERO, m::HAIRLINE / 2.),
        ],
        Stroke::new(m::HAIRLINE, theme::LINE),
    );
    let drag = ui.interact(rect, Id::unique("window-drag"), Sense::click_and_drag());
    if drag.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if drag.double_clicked() {
        let max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
    }
    let logo = Rect::from_center_size(
        Pos2::new(rect.left() + s::TITLE_LEFT + s::LOGO / 2., rect.center().y),
        Vec2::splat(s::LOGO),
    );
    icons::logo(ui, logo, theme::accent(ui));
    let brand_pos = Pos2::new(
        logo.right() + s::BRAND_GAP,
        rect.center().y - FontRole::Brand.size() / 2.,
    );
    w::text(ui, brand_pos, "Razinux", FontRole::Brand, theme::TEXT);
    let label = w::galley(ui, "PROFILE", FontRole::Caps, theme::FAINT);
    let form_width = label.size().x + s::PROFILE_LABEL_GAP + m::PROFILE_SWITCHER_WIDTH;
    let label_pos = Pos2::new(
        rect.center().x + (s::TITLE_LEFT - s::TITLE_RIGHT) / 2. - form_width / 2.,
        rect.center().y - label.size().y / 2.,
    );
    ui.painter().galley(label_pos, label.clone(), theme::FAINT);
    let profile_rect = Rect::from_min_size(
        Pos2::new(
            label_pos.x + label.size().x + s::PROFILE_LABEL_GAP,
            rect.center().y - theme::CONTROL_HEIGHT / 2.,
        ),
        Vec2::new(m::PROFILE_SWITCHER_WIDTH, theme::CONTROL_HEIGHT),
    );
    let mut action = Action::default();
    let name = profiles
        .iter()
        .find(|p| Some(p.id) == active)
        .map_or("No profile", |p| p.name.as_str());
    ui.scope_builder(egui::UiBuilder::new().max_rect(profile_rect), |ui| {
        if profiles.is_empty() {
            ui.disable();
        }
        egui::ComboBox::from_id_salt("active-profile")
            .icon(|ui, rect, _visuals, _open| Icon::Down.paint(ui, rect, theme::MUTED))
            .width(m::PROFILE_SWITCHER_WIDTH)
            .truncate()
            .selected_text(egui::RichText::new(name).font(FontRole::Body.id()))
            .show_ui(ui, |ui| {
                for profile in profiles {
                    if ui
                        .selectable_label(Some(profile.id) == active, &profile.name)
                        .clicked()
                    {
                        action.profile = Some(profile.id);
                    }
                }
            })
            .response
            .accessible_name("Active profile")
            .on_hover_text(name);
    });
    let mut x = rect.right() - s::TITLE_RIGHT - s::WINDOW_BUTTON_WIDTH * 3.;
    for (i, (icon, label, size)) in [
        (Icon::Minimize, "Minimize", s::WINDOW_ICON),
        (Icon::Maximize, "Maximize", s::MAXIMIZE_ICON),
        (Icon::Close, "Close", s::WINDOW_ICON),
    ]
    .into_iter()
    .enumerate()
    {
        let button = Rect::from_center_size(
            Pos2::new(x + s::WINDOW_BUTTON_WIDTH / 2., rect.center().y),
            Vec2::new(s::WINDOW_BUTTON_WIDTH, s::WINDOW_BUTTON_HEIGHT),
        );
        if w::icon_button(ui, Id::unique(("window", i)), button, label, icon, size).clicked() {
            match i {
                0 => ui
                    .ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                1 => {
                    let max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
                }
                _ => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
        x += s::WINDOW_BUTTON_WIDTH;
    }
    let divider_x = rect.right() - s::TITLE_RIGHT - s::WINDOW_BUTTON_WIDTH * 3. - s::ROW_GAP;
    ui.painter().line_segment(
        [
            Pos2::new(divider_x, rect.center().y - s::DOCK_SEPARATOR_HEIGHT / 2.),
            Pos2::new(divider_x, rect.center().y + s::DOCK_SEPARATOR_HEIGHT / 2.),
        ],
        Stroke::new(m::HAIRLINE, theme::LINE_STRONG),
    );
    let search = Rect::from_center_size(
        Pos2::new(
            divider_x - s::ROW_GAP - s::SEARCH_WIDTH / 2.,
            rect.center().y,
        ),
        Vec2::new(s::SEARCH_WIDTH, s::WINDOW_BUTTON_HEIGHT),
    );
    let mut search_ui = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("search-availability")
            .max_rect(search),
    );
    if !search_enabled {
        search_ui.disable();
    }
    let response = w::interaction(
        &search_ui,
        Id::unique("search"),
        search,
        "Search (Ctrl K)",
        search_enabled,
    );
    if response.hovered() {
        ui.painter()
            .rect_filled(search, theme::RADIUS_CONTROL, theme::RAISED);
    }
    action.search = response.clicked();
    let icon = Rect::from_center_size(
        Pos2::new(
            search.left() + s::ROW_GAP + s::SEARCH_ICON / 2.,
            rect.center().y,
        ),
        Vec2::splat(s::SEARCH_ICON),
    );
    Icon::Search.paint(ui, icon, theme::MUTED);
    w::text(
        ui,
        Pos2::new(
            icon.right() + s::DOCK_GAP,
            rect.center().y - FontRole::Button.size() / 2.,
        ),
        "Search",
        FontRole::Button,
        theme::MUTED,
    );
    let hint = Rect::from_center_size(
        Pos2::new(
            search.right() - s::ROW_GAP - s::KEY_HINT_WIDTH / 2.,
            rect.center().y,
        ),
        Vec2::new(s::KEY_HINT_WIDTH, s::KEY_HINT_HEIGHT),
    );
    ui.painter().rect_stroke(
        hint,
        s::KEY_HINT_RADIUS,
        Stroke::new(m::HAIRLINE, theme::LINE_STRONG),
        StrokeKind::Inside,
    );
    w::text_center(ui, hint.center(), "Ctrl K", FontRole::Caps, theme::MUTED);
    let status_x = search.left() - s::ROW_GAP - s::STATUS_WIDTH;
    ui.painter().circle_filled(
        Pos2::new(
            status_x + s::TITLE_RIGHT + s::STATUS_DOT / 2.,
            rect.center().y,
        ),
        s::STATUS_DOT / 2.,
        if inventory
            .is_some_and(|v| v.status.phase == razinux_core::inventory::InventoryPhase::Ready)
        {
            theme::OK
        } else {
            theme::CAUTION
        },
    );
    w::text(
        ui,
        Pos2::new(
            status_x + s::TITLE_RIGHT + s::STATUS_DOT + s::STATUS_DOT_GAP,
            rect.center().y - FontRole::Hint.size() / 2.,
        ),
        if inventory.is_some() {
            "Inventory"
        } else {
            "Demo"
        },
        FontRole::Hint,
        theme::MUTED,
    );
    ui.interact(
        Rect::from_min_size(
            Pos2::new(status_x, rect.top()),
            Vec2::new(s::STATUS_WIDTH, rect.height()),
        ),
        Id::unique("backend-status"),
        Sense::hover(),
    )
    .on_hover_text(if let Some(view) = inventory {
        format!("Native interface inventory: {:?}. Metadata does not establish physical device control support.", view.status.phase)
    } else {
        "Demonstration devices; physical device controls are not connected".into()
    });
    action
}
pub fn rail(ui: &Ui, window: Rect, route: Route) -> Option<Route> {
    let rect = Rect::from_min_max(
        Pos2::new(window.left(), window.top() + theme::TITLE_BAR),
        Pos2::new(window.left() + theme::RAIL, window.bottom()),
    );
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::ZERO, theme::CHROME);
    ui.painter().line_segment(
        [
            rect.right_top() - Vec2::new(m::HAIRLINE / 2., s::ZERO),
            rect.right_bottom() - Vec2::new(m::HAIRLINE / 2., s::ZERO),
        ],
        Stroke::new(m::HAIRLINE, theme::LINE),
    );
    let active = match route {
        Route::Page(p) => p,
        Route::SavedMouseButtons(..)
        | Route::SavedMousePerformance(..)
        | Route::SavedMouseLighting(..)
        | Route::SavedKeyboardKeys(..)
        | Route::SavedKeyboardOverview(..)
        | Route::SavedKeyboardLighting(..)
        | Route::SavedHeadsetAudio(..)
        | Route::SavedMatLighting(..) => RailPage::Profiles,
        Route::Device(..)
        | Route::NativePerformance(_)
        | Route::NativeButtons(_)
        | Route::NativeLighting(_)
        | Route::NativeDevice(_)
        | Route::Setup => RailPage::Gear,
        #[cfg(feature = "keyboard-onboard-key-write-lab")]
        Route::NativeKeyboardKeys(_) => RailPage::Gear,
        Route::Capture(_) => RailPage::Settings,
    };
    let mut target = None;
    for (i, page) in RailPage::ALL.into_iter().enumerate() {
        let y = if page == RailPage::Settings {
            rect.bottom() - m::RAIL_PAD_Y - s::RAIL_ITEM_HEIGHT
        } else {
            rect.top() + m::RAIL_PAD_Y + i as f32 * (s::RAIL_ITEM_HEIGHT + s::RAIL_ITEM_GAP)
        };
        let item = Rect::from_min_size(
            Pos2::new(rect.left() + m::RAIL_PAD_X, y),
            Vec2::new(theme::RAIL - m::RAIL_PAD_X * 2., s::RAIL_ITEM_HEIGHT),
        );
        let response = w::interaction(ui, Id::unique(("rail", i)), item, page.label(), true);
        if active == page || response.hovered() {
            ui.painter().rect_filled(
                item,
                m::RAIL_ITEM_RADIUS,
                if active == page {
                    theme::RAISED
                } else {
                    theme::PANEL
                },
            );
        }
        let icon = match page {
            RailPage::Gear => Icon::Gear,
            RailPage::Profiles => Icon::Profiles,
            RailPage::Macros => Icon::Macros,
            RailPage::Devices => Icon::Devices,
            RailPage::Settings => Icon::Settings,
        };
        icon.paint(
            ui,
            Rect::from_min_size(
                Pos2::new(
                    item.center().x - m::RAIL_ICON / 2.,
                    item.top() + s::RAIL_ICON_TOP,
                ),
                Vec2::splat(m::RAIL_ICON),
            ),
            if active == page {
                theme::accent(ui)
            } else {
                theme::MUTED
            },
        );
        let label = w::galley(
            ui,
            page.label(),
            FontRole::RailLabel,
            if active == page {
                theme::TEXT
            } else {
                theme::MUTED
            },
        );
        ui.painter().galley(
            Pos2::new(
                item.center().x - label.size().x / 2.,
                item.top() + s::RAIL_LABEL_TOP,
            ),
            label,
            theme::TEXT,
        );
        if response.clicked() {
            target = Some(Route::Page(page));
        }
    }
    target
}
pub fn support_badge(ui: &mut Ui, pos: Pos2, support: Support) {
    let (label, kind) = match support {
        Support::FullyMapped => ("Fully mapped", w::BadgeKind::Ok),
        Support::PartlyMapped => ("Partly mapped", w::BadgeKind::Caution),
        Support::RecognisedOnly => ("Recognised only", w::BadgeKind::Muted),
    };
    w::badge_at(ui, Id::unique("device-sidebar-support"), pos, label, kind);
}
pub fn kind_label(kind: DeviceKind) -> &'static str {
    match kind {
        DeviceKind::Mouse => "Mouse",
        DeviceKind::Keyboard => "Keyboard",
        DeviceKind::Headset => "Headset",
        DeviceKind::Mat => "Mat",
        DeviceKind::Dock => "Dock",
        DeviceKind::Other => "Other",
    }
}
pub fn connection_label(device: &Device) -> String {
    if !device.connected {
        return "Not connected".into();
    }
    let label = match device.connection {
        Connection::Usb => "USB connected",
        Connection::Dongle => "Wireless dongle",
        Connection::Bluetooth => "Bluetooth",
    };
    match device.battery_pct {
        Some(p) => format!("{label} · {p} %"),
        None => label.into(),
    }
}
pub fn side(
    ui: &mut Ui,
    window: Rect,
    device: &Device,
    active: DeviceSection,
    colour: Option<egui::Color32>,
) -> Option<Route> {
    device_side(
        ui,
        window,
        device.into(),
        active,
        colour,
        &sections(device),
        |section| Route::Device(device.id, section),
    )
}

pub(crate) fn native_mouse_side(
    ui: &mut Ui,
    window: Rect,
    device: &Device,
    active: DeviceSection,
    available: &[DeviceSection],
) -> Option<Route> {
    device_side(
        ui,
        window,
        device.into(),
        active,
        None,
        available,
        |section| match section {
            DeviceSection::Buttons => Route::NativeButtons(device.id),
            DeviceSection::Lighting => Route::NativeLighting(device.id),
            DeviceSection::Device => Route::NativeDevice(device.id),
            _ => Route::NativePerformance(device.id),
        },
    )
}

#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub(crate) fn native_keyboard_side(ui: &mut Ui, window: Rect, device: &Device) -> Option<Route> {
    device_side(
        ui,
        window,
        device.into(),
        DeviceSection::Keys,
        None,
        &[DeviceSection::Keys],
        |_| Route::NativeKeyboardKeys(device.id),
    )
}

struct SideDevice<'a> {
    id: DeviceId,
    model: &'a str,
    kind: DeviceKind,
    connected: bool,
    status: String,
    footer: String,
    support: Option<Support>,
    back: RailPage,
}

impl<'a> From<&'a Device> for SideDevice<'a> {
    fn from(device: &'a Device) -> Self {
        let transport = match device.connection {
            Connection::Dongle => "DONGLE",
            Connection::Usb => "USB",
            Connection::Bluetooth => "Bluetooth",
        };
        Self {
            id: device.id,
            model: &device.model,
            kind: device.kind,
            connected: device.connected,
            status: connection_label(device),
            footer: format!("{} · {transport}", kind_label(device.kind)),
            support: Some(device.support()),
            back: RailPage::Gear,
        }
    }
}

pub(crate) fn saved_mouse_side(
    ui: &mut Ui,
    window: Rect,
    profile: &SavedProfile,
    id: DeviceId,
    model: &str,
    active: DeviceSection,
    sections: &[DeviceSection],
) -> Option<Route> {
    device_side(
        ui,
        window,
        saved_side_device(profile, id, model, DeviceKind::Mouse),
        active,
        None,
        sections,
        |section| match section {
            DeviceSection::Performance => Route::SavedMousePerformance(profile.id, id),
            DeviceSection::Lighting => Route::SavedMouseLighting(profile.id, id),
            _ => Route::SavedMouseButtons(profile.id, id),
        },
    )
}

pub(crate) fn saved_keyboard_side(
    ui: &mut Ui,
    window: Rect,
    profile: &SavedProfile,
    id: DeviceId,
    model: &str,
    active: DeviceSection,
    sections: &[DeviceSection],
) -> Option<Route> {
    device_side(
        ui,
        window,
        saved_side_device(profile, id, model, DeviceKind::Keyboard),
        active,
        None,
        sections,
        |section| match section {
            DeviceSection::Overview => Route::SavedKeyboardOverview(profile.id, id),
            DeviceSection::Lighting => Route::SavedKeyboardLighting(profile.id, id),
            _ => Route::SavedKeyboardKeys(profile.id, id),
        },
    )
}

pub(crate) fn saved_headset_side(
    ui: &mut Ui,
    window: Rect,
    profile: &SavedProfile,
    id: DeviceId,
    model: SavedHeadsetModel,
    gear_connection: Option<bool>,
) -> Option<Route> {
    let mut device = saved_side_device(profile, id, model.name(), DeviceKind::Headset);
    if let Some(connected) = gear_connection {
        device.back = RailPage::Gear;
        device.connected = connected;
        device.status = if connected {
            "USB connected".into()
        } else {
            "USB connection unavailable".into()
        };
        device.support = Some(Support::PartlyMapped);
    }
    if model.is_speaker() {
        device.kind = DeviceKind::Other;
        device.footer = "Speaker".into();
    }
    device_side(
        ui,
        window,
        device,
        DeviceSection::Audio,
        None,
        &[DeviceSection::Audio],
        |_| Route::SavedHeadsetAudio(profile.id, id),
    )
}

pub(crate) fn saved_mat_side(
    ui: &mut Ui,
    window: Rect,
    profile: &SavedProfile,
    id: DeviceId,
    model: razinux_core::workspace::SavedMatModel,
) -> Option<Route> {
    device_side(
        ui,
        window,
        saved_side_device(profile, id, model.name(), DeviceKind::Mat),
        DeviceSection::Lighting,
        None,
        &[DeviceSection::Lighting],
        |_| Route::SavedMatLighting(profile.id, id),
    )
}

fn saved_side_device<'a>(
    profile: &SavedProfile,
    id: DeviceId,
    model: &'a str,
    kind: DeviceKind,
) -> SideDevice<'a> {
    SideDevice {
        id,
        model,
        kind,
        connected: false,
        status: format!("Saved to {}", profile.name),
        footer: kind_label(kind).into(),
        support: None,
        back: RailPage::Profiles,
    }
}

fn device_side(
    ui: &mut Ui,
    window: Rect,
    device: SideDevice<'_>,
    active: DeviceSection,
    colour: Option<egui::Color32>,
    available: &[DeviceSection],
    navigate: impl Fn(DeviceSection) -> Route,
) -> Option<Route> {
    let rect = Rect::from_min_max(
        Pos2::new(window.left() + theme::RAIL, window.top() + theme::TITLE_BAR),
        Pos2::new(
            window.left() + theme::RAIL + theme::SIDE_PANE,
            window.bottom(),
        ),
    );
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::ZERO, theme::CHROME);
    ui.painter().line_segment(
        [
            rect.right_top() - Vec2::new(m::HAIRLINE / 2., s::ZERO),
            rect.right_bottom() - Vec2::new(m::HAIRLINE / 2., s::ZERO),
        ],
        Stroke::new(m::HAIRLINE, theme::LINE),
    );
    let x = rect.left() + m::SIDE_PADDING;
    let width = rect.width() - 2. * m::SIDE_PADDING - m::HAIRLINE;
    let mut y = rect.top() + m::SIDE_PADDING;
    let back = Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, s::SIDE_BACK_HEIGHT));
    let (back_label, back_id) = match device.back {
        RailPage::Profiles => ("Profiles", "back-to-profiles"),
        _ => ("All gear", "all-gear"),
    };
    let response = w::interaction(ui, Id::unique(back_id), back, back_label, true);
    Icon::Left.paint(
        ui,
        Rect::from_center_size(
            Pos2::new(x + s::SEARCH_ICON / 2., back.center().y),
            Vec2::splat(s::SEARCH_ICON),
        ),
        theme::MUTED,
    );
    w::text(
        ui,
        Pos2::new(
            x + s::SEARCH_ICON + s::ROW_GAP,
            back.center().y - FontRole::Hint.size() / 2.,
        ),
        back_label,
        FontRole::Hint,
        theme::MUTED,
    );
    let mut target = response.clicked().then_some(Route::Page(device.back));
    y += s::SIDE_BACK_HEIGHT + m::SIDE_PADDING;
    let art = Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, m::SIDE_ART_HEIGHT));
    ui.scope_builder(egui::UiBuilder::new().max_rect(art), |ui| {
        if !device.connected {
            ui.set_opacity(theme::mouse::DISCONNECTED_OPACITY);
        }
        w::stage_at(ui, art, theme::RADIUS_CARD, theme::CHROME);
        if let Some(size) = super::art::side_size(device.kind) {
            super::art::paint(
                ui,
                Id::unique(("side-art", device.id)),
                Rect::from_center_size(art.center(), size),
                device.kind,
                colour.unwrap_or_else(|| theme::accent(ui)),
            );
        }
    });
    y = art.bottom() + s::SIDE_MODEL_GAP;
    w::elided_label(
        ui,
        Id::unique(("device-side-model", device.id)),
        Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, s::SIDE_MODEL_HEIGHT)),
        device.model,
        FontRole::OverviewValue,
        theme::TEXT,
    );
    y += s::SIDE_MODEL_HEIGHT + s::RAIL_ITEM_GAP;
    ui.painter().circle_filled(
        Pos2::new(x + s::STATUS_DOT / 2., y + s::SIDE_CONNECTION_HEIGHT / 2.),
        s::STATUS_DOT / 2.,
        if device.connected {
            theme::OK
        } else {
            theme::FAINT
        },
    );
    w::elided_label(
        ui,
        Id::unique(("device-side-status", device.id)),
        Rect::from_min_max(
            Pos2::new(x + s::STATUS_DOT + s::STATUS_DOT_GAP, y),
            Pos2::new(x + width, y + s::SIDE_CONNECTION_HEIGHT),
        ),
        &device.status,
        FontRole::Hint,
        theme::MUTED,
    );
    y += s::SIDE_CONNECTION_HEIGHT + s::SIDE_NAV_TOP;
    for (i, section) in available.iter().copied().enumerate() {
        let item = Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, m::LIST_ROW_HEIGHT));
        let response = w::interaction(
            ui,
            Id::unique(("device-section", device.id, i)),
            item,
            section.label(),
            true,
        );
        if active == section || response.hovered() {
            ui.painter().rect_filled(
                item,
                m::LIST_ROW_RADIUS,
                if active == section {
                    theme::RAISED
                } else {
                    theme::PANEL
                },
            );
        }
        w::text(
            ui,
            Pos2::new(
                x + s::SIDE_NAV_INSET,
                y + (m::LIST_ROW_HEIGHT - FontRole::Caps.size()) / 2.,
            ),
            &format!("{:02}", i + 1),
            FontRole::Caps,
            if active == section {
                theme::accent(ui)
            } else {
                theme::FAINT
            },
        );
        w::text(
            ui,
            Pos2::new(
                x + s::SIDE_NAV_INSET + s::SIDE_INDEX_WIDTH + s::PROFILE_LABEL_GAP,
                y + (m::LIST_ROW_HEIGHT - FontRole::Body.size()) / 2.,
            ),
            section.label(),
            FontRole::Body,
            if active == section {
                theme::TEXT
            } else {
                theme::MUTED
            },
        );
        if response.clicked() {
            target = Some(navigate(section));
        }
        y += m::LIST_ROW_HEIGHT + s::SIDE_NAV_GAP;
    }
    let foot_y = rect.bottom() - m::SIDE_PADDING - s::SIDE_FOOTER_HEIGHT;
    ui.painter().line_segment(
        [Pos2::new(x, foot_y), Pos2::new(x + width, foot_y)],
        Stroke::new(m::HAIRLINE, theme::LINE),
    );
    w::text(
        ui,
        Pos2::new(x, foot_y + s::SIDE_FOOTER_TOP),
        &device.footer.to_uppercase(),
        FontRole::Caps,
        theme::FAINT,
    );
    if let Some(support) = device.support {
        support_badge(
            ui,
            Pos2::new(x, rect.bottom() - m::SIDE_PADDING - m::BADGE_HEIGHT),
            support,
        );
    }
    target
}
