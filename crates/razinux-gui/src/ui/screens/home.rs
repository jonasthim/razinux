//! Connected gear, derived from backend state rather than a model-name lookup.
use eframe::Storage;
use razinux_core::{backend::*, device::*, settings::*};
const VIEW_KEY: &str = "razinux.home.view";
pub mod native;
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HomeView {
    #[default]
    Tile,
    List,
}
impl HomeView {
    pub fn load(storage: Option<&dyn Storage>) -> Self {
        match storage.and_then(|s| s.get_string(VIEW_KEY)).as_deref() {
            Some("list") => Self::List,
            _ => Self::Tile,
        }
    }
    pub fn save(self, storage: &mut dyn Storage) {
        storage.set_string(
            VIEW_KEY,
            match self {
                Self::Tile => "tile",
                Self::List => "list",
            }
            .into(),
        );
    }
}
#[derive(Default)]
pub struct HomeState {
    pub view: HomeView,
    pub setup: Option<Result<SetupReport, BackendError>>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HomeAction {
    Configure(DeviceId),
    ConfigureAudio(razinux_core::inventory::UsbParent),
    ConfigureSavedMouse(razinux_core::inventory::UsbConnectionId),
    ConfigureSavedKeyboard(razinux_core::inventory::UsbConnectionId),
    ConfigureSavedMat(razinux_core::inventory::UsbConnectionId),
    OpenPerformance(razinux_core::inventory::UsbConnectionId),
    ReadSensitivity(razinux_core::inventory::UsbConnectionId),
    ReadAssignments(razinux_core::inventory::UsbConnectionId),
    #[cfg(feature = "viper-button-read-lab")]
    ReadViperAssignments(razinux_core::inventory::UsbConnectionId),
    ReadLighting(razinux_core::inventory::UsbConnectionId),
    ReadEffects(razinux_core::inventory::UsbConnectionId),
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    ReadWheelEffect(razinux_core::inventory::UsbConnectionId),
    ReadOnboard(razinux_core::inventory::UsbConnectionId),
    ReadBattery(razinux_core::inventory::UsbConnectionId),
    ReadReceiverFirmware(razinux_core::inventory::UsbConnectionId),
    ReadPower(razinux_core::inventory::UsbConnectionId),
    ReadSensor(razinux_core::inventory::UsbConnectionId),
    Rescan,
    Setup,
    Catalogue,
    Manage,
    Capture(DeviceId),
    CheckAgain,
    Back,
}
pub struct Gear {
    pub device: Device,
    pub settings: Result<DeviceSettings, BackendError>,
}
pub fn inventory(backend: &dyn DeviceBackend) -> Vec<Gear> {
    backend
        .devices()
        .into_iter()
        .filter(|d| d.connected)
        .map(|device| {
            let settings = backend.read(device.id);
            Gear { device, settings }
        })
        .collect()
}
pub fn effect_label(effect: Effect) -> &'static str {
    match effect {
        Effect::Off => "Off",
        Effect::Static => "Static",
        Effect::Breathing => "Breathing",
        Effect::Spectrum => "Spectrum",
        Effect::Wave => "Wave",
        Effect::Reactive => "Reactive",
        Effect::Starlight => "Starlight",
        Effect::Audio => "Audio",
        Effect::Screen => "Screen",
    }
}
pub fn active_summary(device: &Device, settings: &DeviceSettings) -> String {
    let mapped = |cap| matches!(device.level(cap), CapLevel::Full | CapLevel::Partial);
    let mut parts = vec![];
    if let DeviceSettings::Mouse(s) = settings {
        if mapped(Capability::Sensitivity)
            && let Some(stage) = s.sensitivity.stages.get(s.sensitivity.active)
        {
            parts.push(if s.sensitivity.separate_xy {
                format!("{} × {} DPI", stage[0], stage[1])
            } else {
                format!("{} DPI", stage[0])
            });
        }
        if mapped(Capability::PollingRate) {
            parts.push(format!("{} Hz", s.polling_hz));
        }
    }
    if mapped(Capability::Lighting) {
        let lighting = settings.lighting();
        if let Some(layer) = lighting.layers.iter().rev().find(|l| l.enabled) {
            parts.push(effect_label(layer.effect).into());
        } else if let Some(zone) = lighting.zones.first() {
            parts.push(effect_label(zone.effect).into());
        }
    }
    if let DeviceSettings::Keyboard(s) = settings
        && mapped(Capability::Keys)
    {
        let count = s.keymap[0].len();
        if count > 0 {
            parts.push(format!(
                "{count} remapped {}",
                if count == 1 { "key" } else { "keys" }
            ));
        }
    }
    if parts.is_empty() {
        "No mapped settings".into()
    } else {
        parts.join(" · ")
    }
}
pub fn first_unmapped(gear: &[Gear]) -> Option<(DeviceId, Capability)> {
    gear.iter().find_map(|g| {
        g.device
            .capabilities
            .iter()
            .find(|(_, level)| **level == CapLevel::NotYet)
            .map(|(cap, _)| (g.device.id, *cap))
    })
}

use crate::ui::{
    art, chrome,
    icons::Icon,
    theme::{self, FontRole, home as h, metrics as m},
    widgets as w,
};
use eframe::egui::{self, Id, Pos2, Rect, Stroke, Ui, Vec2};
fn label(ui: &Ui, id: Id, pos: Pos2, text: &str, role: FontRole, color: egui::Color32) {
    w::label_at(ui, id, pos, text, role, color);
}
fn support_label(support: Support) -> (&'static str, w::BadgeKind) {
    match support {
        Support::FullyMapped => ("Fully mapped", w::BadgeKind::Ok),
        Support::PartlyMapped => ("Partly mapped", w::BadgeKind::Caution),
        Support::RecognisedOnly => ("Recognised only", w::BadgeKind::Muted),
    }
}
fn badge_width(ui: &Ui, text: &str) -> f32 {
    w::galley(ui, text, FontRole::Badge, theme::TEXT).size().x + m::BADGE_PAD_X * 2.
}
fn connection_label(connection: Connection) -> &'static str {
    match connection {
        Connection::Usb => "USB",
        Connection::Dongle => "Wireless dongle",
        Connection::Bluetooth => "Bluetooth",
    }
}
pub fn capability_label(cap: Capability) -> &'static str {
    match cap {
        Capability::Lighting => "lighting",
        Capability::Sensitivity => "sensitivity",
        Capability::PollingRate => "polling rate",
        Capability::LiftOff => "lift-off",
        Capability::Power => "power",
        Capability::Buttons => "buttons",
        Capability::Keys => "keys",
        Capability::Macros => "macros",
        Capability::Battery => "battery",
        Capability::OnboardProfiles => "on-board profiles",
        Capability::Audio => "audio",
        Capability::GameMode => "game mode",
        Capability::Layout => "layout",
        Capability::VolumeDial => "volume dial",
        Capability::FnLayer => "Fn layer",
    }
}
pub fn show(
    ui: &mut Ui,
    content: Rect,
    view: &mut HomeView,
    gear: &[Gear],
    profile: &str,
) -> Option<HomeAction> {
    let page = content.shrink2(Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y));
    let mut action = None;
    label(
        ui,
        Id::unique("home-title"),
        page.min,
        "Your gear",
        FontRole::PageTitle,
        theme::TEXT,
    );
    let subtitle = match gear.len() {
        0 => "No devices connected".into(),
        1 => "1 device connected".into(),
        n => format!("{n} devices connected"),
    };
    label(
        ui,
        Id::unique("home-count"),
        page.min + Vec2::new(0., h::HEADER_SUBTITLE),
        &subtitle,
        FontRole::Body,
        theme::MUTED,
    );
    let rescan_width = w::icon_button_width(ui, "Rescan");
    let rescan_rect = Rect::from_min_size(
        Pos2::new(
            page.right() - rescan_width,
            page.top() + h::HEADER_BUTTON_TOP,
        ),
        Vec2::new(rescan_width, theme::CONTROL_HEIGHT),
    );
    if w::labelled_icon_button(
        ui,
        Id::unique("home-rescan"),
        rescan_rect,
        "Rescan",
        Icon::Refresh,
        false,
        w::ButtonKind::Normal,
        true,
    )
    .clicked()
    {
        action = Some(HomeAction::Rescan);
    }
    if !gear.is_empty() {
        let mut selector = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("home-view-selector")
                .max_rect(Rect::from_min_max(
                    Pos2::new(
                        rescan_rect.left()
                            - h::BUTTON_GAP
                            - w::segmented_width(ui, &["Tile", "List"]),
                        page.top() + h::HEADER_BUTTON_TOP,
                    ),
                    rescan_rect.left_bottom() - Vec2::new(h::BUTTON_GAP, 0.),
                )),
        );
        w::segmented(
            &mut selector,
            Id::unique("home-view"),
            view,
            &[(HomeView::Tile, "Tile"), (HomeView::List, "List")],
        );
    }
    let footer = Rect::from_min_max(
        Pos2::new(page.left(), page.bottom() - h::FOOTER_HEIGHT),
        page.max,
    );
    let body = Rect::from_min_max(
        Pos2::new(page.left(), page.top() + h::HEADER_HEIGHT + theme::GAP),
        Pos2::new(
            page.right(),
            if gear.is_empty() {
                page.bottom()
            } else {
                footer.top() - theme::GAP
            },
        ),
    );
    if gear.is_empty() {
        if let Some(a) = empty(ui, body) {
            action = Some(a);
        }
    } else {
        let mut pane = ui.new_child(egui::UiBuilder::new().id_salt("home-body").max_rect(body));
        pane.set_clip_rect(body);
        egui::ScrollArea::vertical()
            .id_salt("home-body-scroll")
            .auto_shrink([false, false])
            .max_height(body.height())
            .show(&mut pane, |ui| match view {
                HomeView::Tile => {
                    let columns = ((body.width() + m::HOME_TILE_GAP)
                        / (m::HOME_TILE_WIDTH + m::HOME_TILE_GAP))
                        .floor()
                        .max(1.) as usize;
                    let rows = gear.len().div_ceil(columns);
                    let size = Vec2::new(
                        body.width(),
                        h::TILE_TOP
                            + rows as f32 * h::TILE_HEIGHT
                            + rows.saturating_sub(1) as f32 * m::HOME_TILE_GAP,
                    );
                    let (canvas, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    for (index, g) in gear.iter().enumerate() {
                        let count = columns.min(gear.len() - index / columns * columns);
                        let width = count as f32 * m::HOME_TILE_WIDTH
                            + count.saturating_sub(1) as f32 * m::HOME_TILE_GAP;
                        let x = canvas.center().x - width / 2.
                            + (index % columns) as f32 * (m::HOME_TILE_WIDTH + m::HOME_TILE_GAP);
                        let y = canvas.top()
                            + h::TILE_TOP
                            + (index / columns) as f32 * (h::TILE_HEIGHT + m::HOME_TILE_GAP);
                        if tile(ui, Pos2::new(x, y), g) {
                            action = Some(HomeAction::Configure(g.device.id));
                        }
                    }
                }
                HomeView::List => {
                    if let Some(id) = list(ui, body.width(), gear) {
                        action = Some(HomeAction::Configure(id));
                    }
                }
            });
        if let Some(a) = bottom(ui, footer, gear, profile) {
            action = Some(a);
        }
    }
    action
}
fn tile(ui: &mut Ui, pos: Pos2, gear: &Gear) -> bool {
    let d = &gear.device;
    let id = Id::unique(("home-tile", d.id));
    let rect = Rect::from_min_size(pos, Vec2::new(m::HOME_TILE_WIDTH, h::TILE_HEIGHT));
    let response = w::interaction(ui, id, rect, &format!("Open {} overview", d.model), true);
    let stage = Rect::from_min_size(pos, Vec2::new(m::HOME_TILE_WIDTH, m::HOME_STAGE_HEIGHT));
    w::stage_at(ui, stage, m::HOME_STAGE_RADIUS, theme::BASE);
    if let Some(size) = art::home_size(d.kind) {
        art::paint(
            ui,
            id.with("art"),
            Rect::from_center_size(stage.center(), size),
            d.kind,
            theme::accent(ui),
        );
    }
    w::label_center(
        ui,
        id.with("type"),
        Pos2::new(
            rect.center().x,
            pos.y + h::TYPE_TOP + FontRole::Caps.size() / 2.,
        ),
        &chrome::kind_label(d.kind).to_uppercase(),
        FontRole::Caps,
        theme::FAINT,
    );
    w::label_center(
        ui,
        id.with("model"),
        Pos2::new(
            rect.center().x,
            pos.y + h::NAME_TOP + FontRole::HomeDeviceName.size() / 2.,
        ),
        &d.model,
        FontRole::HomeDeviceName,
        theme::TEXT,
    );
    let mut status = vec![];
    if let Some(percent) = d.battery_pct {
        status.push(format!("Battery {percent} %"));
    }
    status.push(
        if d.connection == Connection::Dongle {
            "Dongle"
        } else {
            connection_label(d.connection)
        }
        .into(),
    );
    if d.kind == DeviceKind::Keyboard && !d.limits.per_key_effects.is_empty() {
        status.push("Per-key lighting".into());
    }
    if d.level(Capability::Lighting) == CapLevel::Full
        && d.level(Capability::Audio) == CapLevel::NotYet
    {
        status.push("Lighting only".into());
    }
    let text = status.join("   ").to_uppercase();
    let g = w::galley(ui, &text, FontRole::Caps, theme::MUTED);
    let total = g.size().x + theme::shell::STATUS_DOT + theme::shell::STATUS_DOT_GAP;
    let start = Pos2::new(rect.center().x - total / 2., pos.y + h::STATUS_TOP);
    ui.painter().circle_filled(
        start + Vec2::splat(theme::shell::STATUS_DOT / 2.),
        theme::shell::STATUS_DOT / 2.,
        theme::OK,
    );
    w::accessible_galley(
        ui,
        id.with("status"),
        start
            + Vec2::new(
                theme::shell::STATUS_DOT + theme::shell::STATUS_DOT_GAP,
                -FontRole::Caps.size() / 2. + theme::shell::STATUS_DOT / 2.,
            ),
        g,
        theme::MUTED,
    );
    let (text, kind) = support_label(d.support());
    let badge = badge_width(ui, text);
    let configure = w::icon_button_width(ui, "Configure");
    let x = rect.center().x - (badge + h::BUTTON_GAP + configure) / 2.;
    w::badge_at(
        ui,
        id.with("support"),
        Pos2::new(
            x,
            pos.y + h::ACTION_TOP + (theme::CONTROL_HEIGHT - m::BADGE_HEIGHT) / 2.,
        ),
        text,
        kind,
    );
    let clicked = w::labelled_icon_button(
        ui,
        Id::unique(("home-configure", d.id)),
        Rect::from_min_size(
            Pos2::new(x + badge + h::BUTTON_GAP, pos.y + h::ACTION_TOP),
            Vec2::new(configure, theme::CONTROL_HEIGHT),
        ),
        "Configure",
        Icon::Right,
        true,
        w::ButtonKind::Normal,
        true,
    )
    .clicked();
    response.clicked() || clicked
}
fn list(ui: &mut Ui, width: f32, gear: &[Gear]) -> Option<DeviceId> {
    let height =
        m::TABLE_HEADER + gear.len() as f32 * h::TABLE_ROW + h::TABLE_INSET + m::HAIRLINE * 2.;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    w::panel_at(ui, rect, theme::RADIUS_CARD, theme::PANEL);
    let inset = rect.shrink(h::TABLE_INSET);
    let mut x = inset.left();
    let widths = h::TABLE_COLUMNS.map(|v| v * inset.width() / h::TABLE_WIDTH);
    for (index, (name, width)) in [
        "",
        "Device",
        "Connection",
        "Battery",
        "Active settings",
        "Status",
        "",
    ]
    .into_iter()
    .zip(widths)
    .enumerate()
    {
        label(
            ui,
            Id::unique(("home-column", index)),
            Pos2::new(
                x + m::TABLE_CELL_PAD,
                inset.top() + (m::TABLE_HEADER - FontRole::Caps.size()) / 2.,
            ),
            &name.to_uppercase(),
            FontRole::Caps,
            theme::FAINT,
        );
        x += width;
    }
    let mut action = None;
    for (index, g) in gear.iter().enumerate() {
        let id = Id::unique(("home-row", g.device.id));
        let top = inset.top() + m::TABLE_HEADER + index as f32 * h::TABLE_ROW;
        let row = Rect::from_min_size(
            Pos2::new(inset.left(), top),
            Vec2::new(inset.width(), h::TABLE_ROW),
        );
        if w::interaction(
            ui,
            id,
            row,
            &format!("Open {} overview", g.device.model),
            true,
        )
        .clicked()
        {
            action = Some(g.device.id);
        }
        ui.painter().line_segment(
            [row.left_top(), row.right_top()],
            Stroke::new(m::HAIRLINE, theme::LINE),
        );
        let mut x = inset.left();
        for (column, width) in widths.into_iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(x + m::TABLE_CELL_PAD, top),
                Vec2::new(width - m::TABLE_CELL_PAD * 2., h::TABLE_ROW),
            );
            let pos = Pos2::new(cell.left(), cell.center().y - FontRole::Body.size() / 2.);
            match column {
                0 => {
                    art::paint(
                        ui,
                        id.with("art"),
                        Rect::from_center_size(cell.center(), h::THUMBNAIL.into()),
                        g.device.kind,
                        theme::accent(ui),
                    );
                }
                1 => {
                    label(
                        ui,
                        id.with("model"),
                        pos - Vec2::new(0., m::CARD_GAP),
                        &g.device.model,
                        FontRole::BodyStrong,
                        theme::TEXT,
                    );
                    label(
                        ui,
                        id.with("type"),
                        pos + Vec2::new(0., m::CARD_GAP / 2.),
                        chrome::kind_label(g.device.kind),
                        FontRole::Hint,
                        theme::MUTED,
                    );
                }
                2 => label(
                    ui,
                    id.with("connection"),
                    pos,
                    connection_label(g.device.connection),
                    FontRole::Body,
                    theme::MUTED,
                ),
                3 => label(
                    ui,
                    id.with("battery"),
                    pos,
                    &g.device
                        .battery_pct
                        .map_or_else(|| "—".into(), |v| format!("{v} %")),
                    FontRole::Mono,
                    theme::TEXT,
                ),
                4 => label(
                    ui,
                    id.with("summary"),
                    pos,
                    &g.settings.as_ref().map_or_else(
                        |_| "Settings unavailable".into(),
                        |s| active_summary(&g.device, s),
                    ),
                    FontRole::Body,
                    theme::MUTED,
                ),
                5 => {
                    let (text, kind) = support_label(g.device.support());
                    w::badge_at(
                        ui,
                        id.with("support"),
                        Pos2::new(cell.left(), cell.center().y - m::BADGE_HEIGHT / 2.),
                        text,
                        kind,
                    );
                }
                _ => {
                    let button = Rect::from_center_size(
                        cell.center(),
                        Vec2::new(w::icon_button_width(ui, "Configure"), theme::CONTROL_HEIGHT),
                    );
                    if w::labelled_icon_button(
                        ui,
                        Id::unique(("home-configure", g.device.id)),
                        button,
                        "Configure",
                        Icon::Right,
                        true,
                        w::ButtonKind::Normal,
                        true,
                    )
                    .clicked()
                    {
                        action = Some(g.device.id);
                    }
                }
            }
            x += width;
        }
    }
    action
}
fn empty(ui: &Ui, body: Rect) -> Option<HomeAction> {
    let top = body.center().y - h::EMPTY_HEIGHT / 2.;
    let x = body.center().x;
    let icon = Rect::from_center_size(
        Pos2::new(x, top + h::EMPTY_ICON / 2.),
        Vec2::splat(h::EMPTY_ICON),
    );
    w::dashed_panel_at(ui, icon, h::EMPTY_RADIUS, theme::KEY_STROKE);
    Icon::Plug.paint(
        ui,
        Rect::from_center_size(icon.center(), Vec2::splat(h::EMPTY_ICON_SIZE)),
        theme::MUTED,
    );
    w::label_center(
        ui,
        Id::unique("home-empty-title"),
        Pos2::new(x, top + h::EMPTY_TITLE + FontRole::EmptyTitle.size() / 2.),
        "No supported devices found",
        FontRole::EmptyTitle,
        theme::TEXT,
    );
    let text = "Plug in a device or its wireless dongle, then rescan. If it is plugged in and still missing, Razinux may not have permission to see it.";
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0., FontRole::Body.format(theme::MUTED));
    job.wrap.max_width = h::EMPTY_WIDTH;
    job.halign = egui::Align::Center;
    let g = ui.painter().layout_job(job);
    let pos = Pos2::new(x - g.size().x / 2., top + h::EMPTY_COPY);
    w::accessible_galley(ui, Id::unique("home-empty-copy"), pos, g, theme::MUTED);
    let choices = [
        (
            "Check permissions",
            HomeAction::Setup,
            w::ButtonKind::Normal,
        ),
        (
            "Supported devices",
            HomeAction::Catalogue,
            w::ButtonKind::Normal,
        ),
        ("Rescan", HomeAction::Rescan, w::ButtonKind::Primary),
    ];
    let widths = choices.each_ref().map(|(text, target, _)| {
        if *target == HomeAction::Rescan {
            w::icon_button_width(ui, text)
        } else {
            w::button_width(ui, text)
        }
    });
    let mut left = x - (widths.iter().sum::<f32>() + h::BUTTON_GAP * 2.) / 2.;
    let mut action = None;
    for (index, ((text, target, kind), width)) in choices.into_iter().zip(widths).enumerate() {
        let id = if index == 0 {
            Id::unique("home-permissions")
        } else {
            Id::unique(("home-empty-action", index))
        };
        let rect = Rect::from_min_size(
            Pos2::new(left, top + h::EMPTY_ACTIONS),
            Vec2::new(width, theme::CONTROL_HEIGHT),
        );
        let response = if target == HomeAction::Rescan {
            w::labelled_icon_button(ui, id, rect, text, Icon::Refresh, false, kind, true)
        } else {
            w::button(ui, id, rect, text, kind, true)
        };
        if response.clicked() {
            action = Some(target);
        }
        left += width + h::BUTTON_GAP;
    }
    action
}
fn bottom(ui: &Ui, rect: Rect, gear: &[Gear], profile: &str) -> Option<HomeAction> {
    w::panel_at(ui, rect, theme::RADIUS_CARD, theme::CHROME);
    ui.painter().line_segment(
        [rect.center_top(), rect.center_bottom()],
        Stroke::new(m::HAIRLINE, theme::LINE),
    );
    let mut action = None;
    for (index, half) in [
        Rect::from_min_max(rect.min, rect.center_bottom()),
        Rect::from_min_max(rect.center_top(), rect.max),
    ]
    .into_iter()
    .enumerate()
    {
        let inner = half.shrink2(Vec2::new(h::FOOTER_PADDING, 0.));
        let id = Id::unique(("home-footer", index));
        let mapping = first_unmapped(gear);
        let (caption, text, button, target) = if index == 0 {
            (
                "ACTIVE PROFILE",
                profile.to_owned(),
                "Manage",
                Some(HomeAction::Manage),
            )
        } else if let Some((device, cap)) = mapping {
            let name = gear
                .iter()
                .find(|g| g.device.id == device)
                .map_or("", |g| g.device.model.as_str());
            (
                "NOT MAPPED YET",
                format!("{name} {}", capability_label(cap)),
                "Help map it",
                Some(HomeAction::Capture(device)),
            )
        } else {
            (
                "SUPPORT",
                "All connected capabilities mapped".into(),
                "",
                None,
            )
        };
        let cap = w::galley(
            ui,
            caption,
            FontRole::Caps,
            if index == 1 && mapping.is_some() {
                theme::CAUTION
            } else {
                theme::FAINT
            },
        );
        let pos = Pos2::new(inner.left(), inner.center().y - cap.size().y / 2.);
        let end = pos.x + cap.size().x;
        w::accessible_galley(
            ui,
            id.with("caption"),
            pos,
            cap,
            if index == 1 && mapping.is_some() {
                theme::CAUTION
            } else {
                theme::FAINT
            },
        );
        label(
            ui,
            id.with("value"),
            Pos2::new(
                end + m::CARD_GAP,
                inner.center().y - FontRole::BodyStrong.size() / 2.,
            ),
            &text,
            FontRole::BodyStrong,
            theme::TEXT,
        );
        if index == 0 {
            let name_width = w::galley(ui, &text, FontRole::BodyStrong, theme::TEXT)
                .size()
                .x;
            label(
                ui,
                id.with("switching"),
                Pos2::new(
                    end + m::CARD_GAP + name_width + m::CARD_GAP,
                    inner.center().y - FontRole::Hint.size() / 2.,
                ),
                "App switching not running",
                FontRole::Hint,
                theme::MUTED,
            );
        }
        if let Some(target) = target {
            let width = w::button_width(ui, button);
            let area = Rect::from_min_size(
                Pos2::new(
                    inner.right() - width,
                    inner.center().y - theme::CONTROL_HEIGHT / 2.,
                ),
                Vec2::new(width, theme::CONTROL_HEIGHT),
            );
            if w::button(
                ui,
                id.with("action"),
                area,
                button,
                w::ButtonKind::Ghost,
                true,
            )
            .clicked()
            {
                action = Some(target);
            }
        }
    }
    action
}
