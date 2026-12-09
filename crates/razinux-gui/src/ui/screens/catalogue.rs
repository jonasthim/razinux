//! Support metadata supplied by the backend; independent of connected inventory.
use super::common::*;
use crate::ui::{
    state::{RailPage, Route},
    theme::{self, FontRole, catalogue as p, metrics as m},
    widgets as w,
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{
    catalogue::{Area, Catalogue, TypeFilter},
    device::{CapLevel, DeviceKind, Support},
};
#[derive(Default)]
pub struct PageState {
    pub kind: TypeFilter,
    pub query: String,
}
fn kind_label(kind: DeviceKind) -> &'static str {
    match kind {
        DeviceKind::Mouse => "Mouse",
        DeviceKind::Keyboard => "Keyboard",
        DeviceKind::Headset => "Headset",
        DeviceKind::Mat => "Mat",
        DeviceKind::Dock => "Dock",
        DeviceKind::Other => "Other",
    }
}
fn level_style(level: CapLevel) -> (&'static str, egui::Color32) {
    match level {
        CapLevel::Full => ("Full", theme::OK),
        CapLevel::Partial => ("Partial", theme::CAUTION),
        CapLevel::NotYet => ("Not yet", theme::FAINT),
        CapLevel::Absent => ("—", theme::FAINT),
    }
}
pub fn show(
    ui: &mut Ui,
    content: Rect,
    data: &Catalogue,
    state: &mut PageState,
    interactive: bool,
) -> Option<Route> {
    let id = Id::unique("catalogue");
    let rect = Rect::from_min_max(
        content.min + Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y),
        content.max - Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y),
    );
    header(
        ui,
        rect,
        id,
        "Supported devices",
        if data.demonstration {
            "Demonstration catalogue · sample capabilities do not establish physical support."
        } else {
            "What Razinux can read and write on each model, as mapped by the community."
        },
        false,
    );
    let width = w::button_width(ui, "Help map a device");
    let help = w::button(
        ui,
        id.with("help"),
        Rect::from_min_size(
            Pos2::new(rect.right() - width, rect.top() + p::HEADER_BUTTON_Y),
            Vec2::new(width, theme::CONTROL_HEIGHT),
        ),
        "Help map a device",
        w::ButtonKind::Normal,
        interactive,
    )
    .clicked();
    let filters = Rect::from_min_size(
        rect.min + Vec2::new(p::ZERO, p::FILTER_Y),
        Vec2::new(rect.width(), theme::CONTROL_HEIGHT),
    );
    scope(ui, filters, id.with("controls"), |ui| {
        ui.add_enabled_ui(interactive, |ui| {
            w::segmented(
                ui,
                id.with("filter"),
                &mut state.kind,
                &[
                    (TypeFilter::All, "All"),
                    (TypeFilter::Mice, "Mice"),
                    (TypeFilter::Keyboards, "Keyboards"),
                    (TypeFilter::Headsets, "Headsets"),
                    (TypeFilter::Other, "Other"),
                ],
            );
        });
    });
    let search = Rect::from_min_size(
        Pos2::new(rect.right() - p::SEARCH_WIDTH, filters.top()),
        Vec2::new(p::SEARCH_WIDTH, theme::CONTROL_HEIGHT),
    );
    scope(ui, search, id.with("search-area"), |ui| {
        let input = egui::TextEdit::singleline(&mut state.query)
            .id(id.with("search"))
            .hint_text("Search models")
            .margin(Vec2::new(p::SEARCH_TEXT_X, m::BUTTON_PAD_Y))
            .font(FontRole::Body.id())
            .desired_width(search.width())
            .char_limit(p::QUERY_LIMIT);
        let response = ui.add_enabled(interactive, input);
        crate::ui::icons::Icon::Search.paint(
            ui,
            Rect::from_center_size(
                Pos2::new(
                    response.rect.left() + p::SEARCH_ICON_X + p::SEARCH_ICON / 2.,
                    response.rect.center().y,
                ),
                Vec2::splat(p::SEARCH_ICON),
            ),
            theme::FAINT,
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::TextInput, interactive, "Search devices")
        });
    });
    let models = data.matching(state.kind, &state.query);
    let table_top = rect.top() + p::TABLE_Y;
    let height =
        (m::TABLE_HEADER + models.len().max(1) as f32 * m::TABLE_ROW + p::TABLE_PADDING * 2.)
            .min((rect.bottom() - table_top).max(theme::CONTROL_HEIGHT));
    let table = Rect::from_min_size(
        Pos2::new(rect.left(), table_top),
        Vec2::new(rect.width(), height),
    );
    panel(ui, table);
    scope(ui, table.shrink(p::TABLE_PADDING), id.with("table"), |ui| {
        let width = ui.available_width();
        let widths = p::COLUMNS.map(|fraction| fraction * width);
        w::table_row(ui, &widths, true, |ui, index| {
            ui.label(
                egui::RichText::new(
                    [
                        "MODEL",
                        "TYPE",
                        "LIGHTING",
                        "PERFORMANCE",
                        "BUTTONS AND KEYS",
                        "BATTERY",
                        "STATUS",
                    ][index],
                )
                .font(FontRole::Caps.id())
                .color(theme::FAINT),
            );
        });
        if models.is_empty() {
            ui.label(
                egui::RichText::new(if data.models.is_empty() {
                    "No support catalogue is available."
                } else {
                    "No models match your filters."
                })
                .font(FontRole::Hint.id())
                .color(theme::MUTED),
            );
        } else {
            egui::ScrollArea::vertical()
                .id_salt(id.with("rows"))
                .auto_shrink([false, false])
                .show_rows(ui, m::TABLE_ROW, models.len(), |ui, range| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    for index in range {
                        let model = models[index];
                        ui.push_id((&model.model, index), |ui| {
                            w::table_row(ui, &widths, false, |ui, column| {
                                if column == 6 {
                                    let (text, kind) = match model.support() {
                                        Support::FullyMapped => ("Fully mapped", w::BadgeKind::Ok),
                                        Support::PartlyMapped => {
                                            ("Partly mapped", w::BadgeKind::Caution)
                                        }
                                        Support::RecognisedOnly => {
                                            ("Recognised only", w::BadgeKind::Muted)
                                        }
                                    };
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            w::badge(ui, text, kind);
                                        },
                                    );
                                } else {
                                    let (text, color, role) = match column {
                                        0 => (
                                            model.model.as_str(),
                                            theme::TEXT,
                                            FontRole::BodyStrong,
                                        ),
                                        1 => (kind_label(model.kind), theme::MUTED, FontRole::Body),
                                        _ => {
                                            let (text, color) = level_style(model.level(
                                                [
                                                    Area::Lighting,
                                                    Area::Performance,
                                                    Area::Assignments,
                                                    Area::Battery,
                                                ][column - 2],
                                            ));
                                            (text, color, FontRole::BodyStrong)
                                        }
                                    };
                                    ui.label(
                                        egui::RichText::new(text).font(role.id()).color(color),
                                    );
                                }
                            });
                        });
                    }
                });
        }
    });
    help.then_some(Route::Page(RailPage::Settings))
}
