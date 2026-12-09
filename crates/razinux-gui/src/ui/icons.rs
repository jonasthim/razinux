//! The handoff's original SVGs, rasterised by egui's SVG loader at the display scale.
use eframe::egui::{self, Color32, Rect, Ui};
#[derive(Debug, Clone, Copy)]
pub enum Icon {
    Record,
    Stop,
    Info,
    Plus,
    Grip,
    Trash,
    Gear,
    Profiles,
    Macros,
    Devices,
    Settings,
    Search,
    Minimize,
    Maximize,
    Close,
    Left,
    Down,
    Right,
    Check,
    Refresh,
    Plug,
    Copy,
}
impl Icon {
    fn source(self) -> (&'static str, &'static str) {
        match self {
            Self::Record => (
                "record",
                include_str!("../../../../docs/design/assets/icons/record.svg"),
            ),
            Self::Stop => (
                "stop",
                include_str!("../../../../docs/design/assets/icons/stop.svg"),
            ),
            Self::Info => (
                "info",
                include_str!("../../../../docs/design/assets/icons/info.svg"),
            ),
            Self::Plus => (
                "plus",
                include_str!("../../../../docs/design/assets/icons/plus.svg"),
            ),
            Self::Grip => (
                "grip",
                include_str!("../../../../docs/design/assets/icons/grip.svg"),
            ),
            Self::Trash => (
                "trash",
                include_str!("../../../../docs/design/assets/icons/trash.svg"),
            ),
            Self::Gear => (
                "gear",
                include_str!("../../../../docs/design/assets/icons/nav-gear.svg"),
            ),
            Self::Profiles => (
                "profiles",
                include_str!("../../../../docs/design/assets/icons/nav-profiles.svg"),
            ),
            Self::Macros => (
                "macros",
                include_str!("../../../../docs/design/assets/icons/nav-macros.svg"),
            ),
            Self::Devices => (
                "devices",
                include_str!("../../../../docs/design/assets/icons/nav-devices.svg"),
            ),
            Self::Settings => (
                "settings",
                include_str!("../../../../docs/design/assets/icons/settings.svg"),
            ),
            Self::Search => (
                "search",
                include_str!("../../../../docs/design/assets/icons/search.svg"),
            ),
            Self::Minimize => (
                "minimize",
                include_str!("../../../../docs/design/assets/icons/minimize.svg"),
            ),
            Self::Maximize => (
                "maximize",
                include_str!("../../../../docs/design/assets/icons/maximize.svg"),
            ),
            Self::Close => (
                "close",
                include_str!("../../../../docs/design/assets/icons/close.svg"),
            ),
            Self::Left => (
                "left",
                include_str!("../../../../docs/design/assets/icons/chevron-left.svg"),
            ),
            Self::Down => (
                "down",
                include_str!("../../../../docs/design/assets/icons/chevron-down.svg"),
            ),
            Self::Right => (
                "right",
                include_str!("../../../../docs/design/assets/icons/chevron-right.svg"),
            ),
            Self::Check => (
                "check",
                include_str!("../../../../docs/design/assets/icons/check.svg"),
            ),
            Self::Plug => (
                "plug",
                include_str!("../../../../docs/design/assets/icons/plug.svg"),
            ),
            Self::Copy => (
                "copy",
                include_str!("../../../../docs/design/assets/icons/copy.svg"),
            ),
            Self::Refresh => (
                "refresh",
                include_str!("../../../../docs/design/assets/icons/refresh.svg"),
            ),
        }
    }
    pub fn paint(self, ui: &Ui, rect: Rect, color: Color32) {
        let (name, source) = self.source();
        let source = source.replace("#F3F3F6", "#FFFFFF");
        egui::Image::from_bytes(format!("bytes://icons/{name}.svg"), source.into_bytes())
            .tint(color)
            .paint_at(ui, rect);
    }
}
pub fn logo(ui: &Ui, rect: Rect, accent: Color32) {
    let source = include_str!("../../../../docs/design/assets/logo.svg").replace(
        "#A594FF",
        &format!("#{:02X}{:02X}{:02X}", accent.r(), accent.g(), accent.b()),
    );
    egui::Image::from_bytes(
        format!(
            "bytes://logo/{:08x}.svg",
            u32::from_be_bytes(accent.to_array())
        ),
        source.into_bytes(),
    )
    .paint_at(ui, rect);
}
