//! The handoff's original device artwork, with a colour parameter and bounded caching.
use super::theme;
use eframe::egui::{self, Color32, Id, Rect, Role, Sense, Ui, Vec2, WidgetInfo};
use razinux_core::device::DeviceKind;
pub struct ArtAsset {
    pub svg: String,
    pub natural_size: Vec2,
    pub label: &'static str,
}
pub fn asset(kind: DeviceKind, color: Color32) -> Option<ArtAsset> {
    let (source, natural_size, label) = match kind {
        DeviceKind::Mouse => (
            include_str!("../../../../docs/design/assets/devices/mouse.svg"),
            theme::art::MOUSE_VIEWBOX,
            "Mouse",
        ),
        DeviceKind::Keyboard => (
            include_str!("../../../../docs/design/assets/devices/keyboard.svg"),
            theme::art::KEYBOARD_VIEWBOX,
            "Keyboard",
        ),
        DeviceKind::Headset => (
            include_str!("../../../../docs/design/assets/devices/headset.svg"),
            theme::art::HEADSET_VIEWBOX,
            "Headset",
        ),
        _ => return None,
    };
    Some(ArtAsset {
        svg: source.replace("#A594FF", &svg_colour(color)),
        natural_size: natural_size.into(),
        label,
    })
}
pub fn paint(ui: &Ui, id: Id, bounds: Rect, kind: DeviceKind, color: Color32) -> Option<Rect> {
    paint_device(ui, id, bounds, kind, color, false, None)
}

pub fn paint_mouse_without_top_button(
    ui: &Ui,
    id: Id,
    bounds: Rect,
    color: Color32,
) -> Option<Rect> {
    paint_device(ui, id, bounds, DeviceKind::Mouse, color, true, None)
}

pub fn paint_mouse_wheel(
    ui: &Ui,
    id: Id,
    bounds: Rect,
    color: Color32,
    wheel: Color32,
) -> Option<Rect> {
    paint_device(ui, id, bounds, DeviceKind::Mouse, color, false, Some(wheel))
}

fn svg_colour(colour: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", colour.r(), colour.g(), colour.b())
}

fn paint_device(
    ui: &Ui,
    id: Id,
    bounds: Rect,
    kind: DeviceKind,
    color: Color32,
    hide_mouse_top_button: bool,
    wheel_colour: Option<Color32>,
) -> Option<Rect> {
    let mut asset = asset(kind, color)?;
    let wheel_key = if let Some(wheel) = wheel_colour {
        let wheel_code = svg_colour(wheel);
        asset.svg = asset.svg.replacen(
            &format!("color=\"{}\"", svg_colour(color)),
            &format!("color=\"{wheel_code}\""),
            1,
        );
        format!("-wheel-{}", wheel_code.trim_start_matches('#'))
    } else {
        String::new()
    };
    if hide_mouse_top_button {
        asset.svg = asset.svg.replace(
            "<g id=\"top-button\">",
            "<g id=\"top-button\" visibility=\"hidden\">",
        );
    }
    let available = bounds.size();
    if !available.is_finite() || available.x <= 0. || available.y <= 0. {
        return None;
    }
    let scale = (available.x / asset.natural_size.x).min(available.y / asset.natural_size.y);
    let rect = Rect::from_center_size(bounds.center(), asset.natural_size * scale);
    let uri = format!(
        "bytes://art/{:?}-{:02x}{:02x}{:02x}-{hide_mouse_top_button}{wheel_key}.svg",
        kind,
        color.r(),
        color.g(),
        color.b()
    );
    let key = id.with("art-cache-uri");
    let old = ui.ctx().data_mut(|data| data.get_temp::<String>(key));
    if old.as_deref() != Some(&uri) {
        if let Some(old) = old {
            ui.ctx().forget_image(&old);
        }
        ui.ctx().data_mut(|data| data.insert_temp(key, uri.clone()));
    }
    egui::Image::from_bytes(uri, asset.svg.into_bytes()).paint_at(ui, rect);
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), asset.label));
    Some(rect)
}
pub fn side_size(kind: DeviceKind) -> Option<Vec2> {
    match kind {
        DeviceKind::Mouse => Some(theme::art::SIDE_MOUSE.into()),
        DeviceKind::Keyboard => Some(theme::art::SIDE_KEYBOARD.into()),
        DeviceKind::Headset => Some(theme::art::SIDE_HEADSET.into()),
        _ => None,
    }
}
pub fn home_size(kind: DeviceKind) -> Option<Vec2> {
    match kind {
        DeviceKind::Mouse => Some(theme::art::HOME_MOUSE.into()),
        DeviceKind::Keyboard => Some(theme::art::HOME_KEYBOARD.into()),
        DeviceKind::Headset => Some(theme::art::HOME_HEADSET.into()),
        _ => None,
    }
}
