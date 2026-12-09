//! Mouse pages use advertised metadata and emit edits; they never own a backend.
use super::{common::*, mouse_edit::MouseEdit};
use crate::ui::{
    art,
    icons::Icon,
    state::DeviceSection,
    theme::{self, FontRole, metrics as m, mouse as p, shell as s},
    widgets as w,
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{device::*, settings::*};
#[derive(Default)]
pub struct PageState {
    pub layer: usize,
    pub zone: Option<String>,
    pub hex: String,
    pub hex_source: Option<(Vec<String>, Rgb)>,
    pub edit_saved: bool,
    pub key_edit: Option<(usize, usize, String)>,
}
pub fn show(
    ui: &mut Ui,
    content: Rect,
    data: &PageData<'_>,
    section: DeviceSection,
    state: &mut PageState,
) -> Vec<PageAction> {
    if !data.device.connected && !state.edit_saved {
        return super::device::disconnected(ui, content, data);
    }
    let DeviceSettings::Mouse(settings) = data.settings else {
        return vec![];
    };
    let rect = body_rect(content);
    let mut actions = match section {
        DeviceSection::Overview => overview::overview(ui, rect, data, settings),
        DeviceSection::Performance => performance::performance(ui, rect, data, settings),
        DeviceSection::Buttons => buttons::buttons(ui, rect, data, settings, state),
        DeviceSection::Lighting => super::lighting::show(ui, rect, data, state),
        DeviceSection::Device => super::device::show(ui, rect, data),
        _ => vec![],
    };
    if let Some((layer, button, mut code)) = state.key_edit.clone() {
        let mut close = false;
        let frame = egui::Frame::new()
            .fill(theme::MODAL)
            .stroke(egui::Stroke::new(m::HAIRLINE, theme::LINE_STRONG))
            .corner_radius(m::DIALOG_RADIUS)
            .inner_margin(m::DIALOG_PADDING)
            .shadow(theme::dialog_shadow());
        let modal = egui::Modal::new(Id::unique(("button-key-dialog", data.device.id)))
            .backdrop_color(theme::scrim())
            .frame(frame)
            .show(ui.ctx(), |ui| {
                ui.set_width(p::KEY_DIALOG_WIDTH - m::DIALOG_PADDING * 2.);
                ui.label(egui::RichText::new("Keyboard key").font(FontRole::DialogTitle.id()));
                ui.add_space(m::CARD_GAP);
                ui.label("Enter a key code, for example KEY_A.");
                ui.add(
                    egui::TextEdit::singleline(&mut code)
                        .hint_text("Key code")
                        .font(FontRole::Mono.id()),
                );
                let valid =
                    !code.is_empty() && code.len() <= 64 && !code.chars().any(char::is_control);
                ui.add_space(m::CARD_GAP);
                let start = ui.cursor().min;
                let cancel = Rect::from_min_size(
                    start,
                    Vec2::new(w::button_width(ui, "Cancel"), theme::CONTROL_HEIGHT),
                );
                if w::button(
                    ui,
                    Id::unique("cancel-button-key"),
                    cancel,
                    "Cancel",
                    w::ButtonKind::Normal,
                    true,
                )
                .clicked()
                {
                    close = true;
                }
                let choose = Rect::from_min_size(
                    cancel.right_top() + Vec2::new(m::CARD_GAP, s::ZERO),
                    Vec2::new(w::button_width(ui, "Choose key"), theme::CONTROL_HEIGHT),
                );
                if w::button(
                    ui,
                    Id::unique("choose-button-key"),
                    choose,
                    "Choose key",
                    w::ButtonKind::Primary,
                    valid,
                )
                .clicked()
                {
                    actions.push(PageAction::Edit(MouseEdit::Assign {
                        layer,
                        button,
                        value: Assignment::Key(code.clone()),
                    }));
                    close = true;
                }
                ui.allocate_rect(cancel.union(choose), egui::Sense::hover());
            });
        state.key_edit = if close || modal.should_close() {
            None
        } else {
            Some((layer, button, code))
        };
    }
    actions
}

mod buttons;
mod overview;
mod performance;
pub(crate) use performance::field_slider;
