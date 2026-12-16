//! Shared page context, actions and layout helpers for device families.
use super::keyboard_edit::{KeyboardEdit, LayerEdit};
use super::mouse_edit::{LightingEdit, MouseEdit};
use crate::ui::state::DeviceSection;
use crate::ui::{
    theme::{self, FontRole, metrics as m, mouse as p, shell as s},
    widgets as w,
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{
    ProfileId,
    device::*,
    settings::*,
    workspace::{Macro, MacroBindingPlayback, SavedKeyboardLayer, SavedStageEdit},
};
#[derive(Default)]
pub struct DevicePageState {
    pub layer: usize,
    pub zone: Option<String>,
    pub hex: String,
    pub hex_source: Option<(Vec<String>, Rgb)>,
    pub edit_saved: bool,
    pub key_edit: Option<(usize, usize, String)>,
    pub focus_button: Option<usize>,
}

pub struct PageData<'a> {
    pub device: &'a Device,
    pub settings: &'a DeviceSettings,
    pub profile: &'a str,
    pub interactive: bool,
    pub macros: &'a [Macro],
}
pub enum PageAction {
    Open(DeviceSection),
    Edit(MouseEdit),
    Keyboard(KeyboardEdit),
    SavedKeyboardMacro {
        layer: SavedKeyboardLayer,
        key: String,
        macro_id: ProfileId,
        playback: MacroBindingPlayback,
    },
    SavedKeyboardStage(SavedStageEdit),
    SavedKeyRapidTrigger(razinux_core::workspace::SavedKeyRapidTriggerEdit),
    SavedRapidTriggerSync(Box<razinux_core::workspace::SavedRapidTriggerSyncEdit>),
    SavedSnapTap(razinux_core::workspace::SavedSnapTapSetting),
    SavedGameMode(razinux_core::workspace::SavedGameModeSetting),
    SavedContinuousRapidTrigger(bool),
    Layer(LayerEdit),
    Light(Vec<String>, LightingEdit),
    EditSaved,
    Rescan,
    Capture,
    Catalogue,
}
pub(crate) fn scope<R>(ui: &mut Ui, rect: Rect, id: Id, body: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope_builder(
        egui::UiBuilder::new()
            .id_salt(id)
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
        |ui| {
            ui.set_width(rect.width());
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            body(ui)
        },
    )
    .inner
}
pub(crate) fn label(ui: &Ui, id: Id, pos: Pos2, text: &str, role: FontRole) {
    w::label_at(ui, id, pos, text, role, theme::TEXT);
}
pub(crate) fn hint(ui: &Ui, id: Id, pos: Pos2, text: &str) {
    w::label_at(ui, id, pos, text, FontRole::Hint, theme::MUTED);
}
pub(crate) fn paragraph(ui: &Ui, id: Id, rect: Rect, text: &str) {
    let g = w::wrapped_galley(ui, text, FontRole::Hint, theme::MUTED, rect.width());
    w::accessible_galley(ui, id, rect.min, g, theme::MUTED);
}
pub(crate) fn panel(ui: &Ui, rect: Rect) {
    w::panel_at(ui, rect, theme::RADIUS_CARD, theme::PANEL);
}
pub(crate) fn mapped(d: &Device, cap: Capability) -> bool {
    d.level(cap) == CapLevel::Full
}
pub(crate) fn header(ui: &Ui, rect: Rect, id: Id, title: &str, subtitle: &str, offline: bool) {
    label(ui, id.with("title"), rect.min, title, FontRole::PageTitle);
    hint(
        ui,
        id.with("subtitle"),
        rect.min + Vec2::new(s::ZERO, p::SUBTITLE_Y),
        if offline {
            "Editing saved settings · device not connected"
        } else {
            subtitle
        },
    );
}
pub(crate) fn body_rect(content: Rect) -> Rect {
    Rect::from_min_max(
        content.min + Vec2::new(m::PAGE_PAD_X, m::PAGE_PAD_Y),
        content.max - Vec2::new(m::PAGE_PAD_X, m::PAGE_PAD_Y),
    )
}
pub(crate) fn not_mapped_card(ui: &Ui, rect: Rect, id: Id, title: &str) {
    panel(ui, rect);
    label(
        ui,
        id,
        rect.min + Vec2::splat(m::CARD_PADDING),
        title,
        FontRole::SectionHeading,
    );
    hint(
        ui,
        id.with("not-mapped"),
        rect.min + Vec2::new(m::CARD_PADDING, m::CARD_PADDING + p::CONTROL_LABEL_GAP),
        "Not mapped yet",
    );
}
fn effect_colour(effect: Effect, brightness: u8, colour: Rgb) -> egui::Color32 {
    let rgb = if effect == Effect::Off || brightness == 0 {
        [0; 3]
    } else {
        colour
    };
    egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}
pub fn zone_colour(zone: &ZoneLighting) -> egui::Color32 {
    effect_colour(zone.effect, zone.brightness_pct, zone.color)
}
pub fn colour(settings: &DeviceSettings) -> egui::Color32 {
    let light = settings.lighting();
    if let Some(layer) = light.layers.iter().rev().find(|l| l.enabled) {
        return effect_colour(layer.effect, layer.brightness_pct, layer.color);
    }
    if let Some(zone) = light.zones.first() {
        return zone_colour(zone);
    }
    if matches!(settings, DeviceSettings::Keyboard(_)) {
        return egui::Color32::from_rgb(0, 0, 0);
    }
    theme::ACCENT
}
pub(crate) fn connection(d: &Device) -> &'static str {
    match d.connection {
        Connection::Usb => "Connected through USB.",
        Connection::Dongle => "Connected through the wireless dongle.",
        Connection::Bluetooth => "Connected through Bluetooth.",
    }
}
pub(crate) fn support(d: &Device) -> (&'static str, w::BadgeKind) {
    match d.support() {
        Support::FullyMapped => ("Fully mapped", w::BadgeKind::Ok),
        Support::PartlyMapped => ("Partly mapped", w::BadgeKind::Caution),
        Support::RecognisedOnly => ("Recognised only", w::BadgeKind::Muted),
    }
}

pub(crate) fn macro_playback_label(playback: MacroBindingPlayback) -> String {
    use MacroBindingPlayback::*;
    match playback {
        Once => "Once",
        Repeat(count) => return format!("Repeat {count} times"),
        WhileHeld => "While held",
        Toggle => "Toggle",
        Sequence => "Sequence",
        Queue => "Queue",
        PhasedMacro => "Phased macro",
        Phased => "Phased",
    }
    .into()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyboardKeyAction {
    Cancel,
    Choose,
}

pub(crate) fn assignment_dialog<T>(
    ctx: &egui::Context,
    id: Id,
    title: &str,
    body: impl FnOnce(&mut Ui) -> T,
) -> egui::containers::ModalResponse<T> {
    let frame = egui::Frame::new()
        .fill(theme::MODAL)
        .stroke(egui::Stroke::new(m::HAIRLINE, theme::LINE_STRONG))
        .corner_radius(m::DIALOG_RADIUS)
        .inner_margin(m::DIALOG_PADDING)
        .shadow(theme::dialog_shadow());
    egui::Modal::new(id)
        .backdrop_color(theme::scrim())
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(p::KEY_DIALOG_WIDTH - m::DIALOG_PADDING * 2.);
            ui.label(egui::RichText::new(title).font(FontRole::DialogTitle.id()));
            ui.add_space(m::CARD_GAP);
            body(ui)
        })
}

pub(crate) fn assignment_dialog_actions(
    ui: &mut Ui,
    id: Id,
    confirm: &str,
    valid: bool,
) -> Option<KeyboardKeyAction> {
    ui.add_space(m::CARD_GAP);
    let cancel = Rect::from_min_size(
        ui.cursor().min,
        Vec2::new(w::button_width(ui, "Cancel"), theme::CONTROL_HEIGHT),
    );
    let cancelled = w::button(
        ui,
        id.with("cancel"),
        cancel,
        "Cancel",
        w::ButtonKind::Normal,
        true,
    )
    .clicked();
    let choose = Rect::from_min_size(
        cancel.right_top() + Vec2::new(m::CARD_GAP, s::ZERO),
        Vec2::new(w::button_width(ui, confirm), theme::CONTROL_HEIGHT),
    );
    let chosen = w::button(
        ui,
        id.with("choose"),
        choose,
        confirm,
        w::ButtonKind::Primary,
        valid,
    )
    .clicked();
    ui.allocate_rect(cancel.union(choose), egui::Sense::hover());
    if cancelled {
        Some(KeyboardKeyAction::Cancel)
    } else {
        chosen.then_some(KeyboardKeyAction::Choose)
    }
}
