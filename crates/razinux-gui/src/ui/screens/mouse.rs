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
pub fn show(
    ui: &mut Ui,
    content: Rect,
    data: &PageData<'_>,
    section: DeviceSection,
    state: &mut DevicePageState,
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
        let id = Id::unique(("button-key-dialog", data.device.id));
        let modal = keyboard_key_dialog(ui.ctx(), id, |ui| {
            ui.label("Enter a key code, for example KEY_A.");
            ui.add(
                egui::TextEdit::singleline(&mut code)
                    .hint_text("Key code")
                    .font(FontRole::Mono.id()),
            );
            let valid = !code.is_empty() && code.len() <= 64 && !code.chars().any(char::is_control);
            keyboard_key_actions(ui, id, valid)
        });
        if modal.inner == Some(KeyboardKeyAction::Choose) {
            actions.push(PageAction::Edit(MouseEdit::Assign {
                layer,
                button,
                value: Assignment::Key(code.clone()),
            }));
        }
        state.key_edit =
            (modal.inner.is_none() && !modal.should_close()).then_some((layer, button, code));
    }
    actions
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyboardKeyAction {
    Cancel,
    Choose,
}

fn keyboard_key_dialog<T>(
    ctx: &egui::Context,
    id: Id,
    body: impl FnOnce(&mut Ui) -> T,
) -> egui::containers::ModalResponse<T> {
    assignment_dialog(ctx, id, "Keyboard key", body)
}

fn assignment_dialog<T>(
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

fn keyboard_key_actions(ui: &mut Ui, id: Id, valid: bool) -> Option<KeyboardKeyAction> {
    assignment_dialog_actions(ui, id, "Choose key", valid)
}

fn assignment_dialog_actions(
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

mod buttons;
pub(crate) mod native_buttons;
pub(crate) mod native_device;
pub(crate) mod native_lighting;
pub(crate) mod native_performance;
mod overview;
mod performance;
pub(crate) use performance::saved_performance;
pub(crate) mod saved_buttons;
pub(crate) use performance::field_slider;
