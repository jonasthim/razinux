//! Explicit native input-source selection and recording consent.
use crate::{
    recording_control::Control,
    ui::{
        theme::{self, FontRole, metrics as m},
        widgets as w,
    },
};
use eframe::egui::{self, Id, Pos2, Rect, Response, Ui, Vec2};
use razinux_core::{
    ProfileId,
    recording::{MAX_SOURCES, RecordingSource, StopTrigger},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Start,
    Refresh,
    Cancel,
}

fn escaped(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| std::ascii::escape_default(*byte))
        .map(char::from)
        .collect()
}

fn source_row(ui: &mut Ui, source: &RecordingSource, selected: bool, enabled: bool) -> Response {
    let id = Id::unique(("native-recording-source", source.id));
    let name = source.name.as_deref().map_or_else(
        || "Unnamed input source".to_owned(),
        |name| {
            if name.is_empty() {
                "Unnamed input source".to_owned()
            } else {
                escaped(name)
            }
        },
    );
    let path = escaped(&source.path);
    let width = ui.available_width();
    let inner_width = (width - m::BUTTON_PAD_X * 2.).max(theme::CONTROL_HEIGHT);
    let name_galley = w::wrapped_galley(ui, &name, FontRole::BodyStrong, theme::TEXT, inner_width);
    let path_galley = w::wrapped_galley(ui, &path, FontRole::Mono, theme::MUTED, inner_width);
    let height = (name_galley.size().y
        + path_galley.size().y
        + theme::profiles::ICON_GAP
        + m::BUTTON_PAD_Y * 2.)
        .max(m::LIST_ROW_HEIGHT);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let label = format!("{name}\n{path}");
    let response = w::interaction(ui, id, rect, &label, enabled);
    w::panel_at(
        ui,
        rect,
        theme::RADIUS_CONTROL,
        if selected {
            theme::accent_tint(ui)
        } else if response.hovered() && enabled {
            theme::HOVER
        } else {
            theme::RAISED
        },
    );
    let pos = rect.min + Vec2::new(m::BUTTON_PAD_X, m::BUTTON_PAD_Y);
    let name_height = name_galley.size().y;
    w::accessible_galley(ui, id.with("name"), pos, name_galley, theme::TEXT);
    w::accessible_galley(
        ui,
        id.with("path"),
        pos + Vec2::new(theme::shell::ZERO, name_height + theme::profiles::ICON_GAP),
        path_galley,
        theme::MUTED,
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, selected, &label)
    });
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
    response
}

fn hint(ui: &mut Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .font(FontRole::Hint.id())
            .color(theme::MUTED),
    );
}

fn controls(ui: &mut Ui, control: &mut Control, interactive: bool, focus: bool) -> Option<Action> {
    let configurable = interactive
        && !control.loading
        && !control.active()
        && !control.closing()
        && !control.closed();
    let mut selected: Option<ProfileId> = None;
    ui.label(egui::RichText::new("Input source").font(FontRole::BodyStrong.id()));
    ui.add_space(theme::profiles::ICON_GAP);
    if control.loading {
        hint(ui, "Loading input sources…");
    } else if !control
        .sources
        .iter()
        .take(MAX_SOURCES)
        .any(RecordingSource::valid)
    {
        hint(
            ui,
            "No selectable sources. Refresh to observe input sources.",
        );
    } else {
        egui::ScrollArea::vertical()
            .id_salt("native-recording-sources")
            .max_height(theme::profiles::IMPORT_LIST_MAX)
            .show(ui, |ui| {
                for source in control
                    .sources
                    .iter()
                    .take(MAX_SOURCES)
                    .filter(|s| s.valid())
                {
                    if source_row(
                        ui,
                        source,
                        control.selected == Some(source.id),
                        configurable,
                    )
                    .clicked()
                    {
                        selected = Some(source.id);
                    }
                    ui.add_space(theme::macros::LIST_GAP);
                }
            });
    }
    hint(
        ui,
        "Source selection expires; refresh the list if it clears.",
    );
    if let Some(id) = selected {
        // Control owns selection validation and clears consent on a source change.
        let _ = control.select(id);
    }
    ui.add_space(theme::GAP);
    ui.label(egui::RichText::new("Stop recording").font(FontRole::BodyStrong.id()));
    ui.add_space(theme::profiles::ICON_GAP);
    ui.add_enabled_ui(configurable, |ui| {
        w::dropdown(
            ui,
            Id::unique("native-recording-stop"),
            "Stop recording",
            &mut control.stop,
            &[
                (StopTrigger::External {}, "Stop button"),
                (StopTrigger::Key { code: 88 }, "F12 on selected source"),
            ],
            ui.available_width(),
        );
    });
    ui.add_space(theme::profiles::ICON_GAP);
    hint(
        ui,
        match control.stop {
            StopTrigger::Key { code: 88 } => {
                "F12 ends recording on this source and is excluded from the macro."
            }
            _ => "The Stop button can also be recorded if it uses the selected source.",
        },
    );
    hint(ui, "Choose Stop button for a source without F12.");
    ui.add_space(theme::GAP);
    hint(
        ui,
        "Global input may include sensitive keystrokes, even when Razinux is not focused.",
    );
    ui.add_space(theme::profiles::ICON_GAP);
    ui.add_enabled(
        configurable,
        egui::Checkbox::new(
            &mut control.consent,
            egui::RichText::new("I consent to record global input from the selected source.")
                .font(FontRole::Body.id()),
        ),
    );
    ui.add_space(theme::profiles::ICON_GAP);
    hint(
        ui,
        "Recording waits for released keys and buttons and an idle source.",
    );
    if let Some(error) = &control.error {
        ui.add_space(theme::GAP);
        egui::ScrollArea::vertical()
            .id_salt("native-recording-error")
            .max_height(theme::profiles::FORM_ERROR)
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(escaped(error.as_bytes()))
                        .font(FontRole::Hint.id())
                        .color(theme::DANGER),
                );
            });
    }
    ui.add_space(theme::GAP);
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), theme::CONTROL_HEIGHT),
        egui::Sense::hover(),
    );
    let refresh = Rect::from_min_size(
        rect.min,
        Vec2::new(w::button_width(ui, "Refresh"), theme::CONTROL_HEIGHT),
    );
    let start_width = w::button_width(ui, "Start recording");
    let start = Rect::from_min_size(
        Pos2::new(rect.right() - start_width, rect.top()),
        Vec2::new(start_width, theme::CONTROL_HEIGHT),
    );
    let cancel_width = w::button_width(ui, "Cancel");
    let cancel = Rect::from_min_size(
        Pos2::new(start.left() - theme::GAP - cancel_width, rect.top()),
        Vec2::new(cancel_width, theme::CONTROL_HEIGHT),
    );
    let mut action = None;
    if w::button(
        ui,
        Id::unique("native-recording-refresh"),
        refresh,
        "Refresh",
        w::ButtonKind::Normal,
        configurable,
    )
    .clicked()
    {
        control.consent = false;
        action = Some(Action::Refresh);
    }
    let cancel_response = w::button(
        ui,
        Id::unique("native-recording-cancel"),
        cancel,
        "Cancel",
        w::ButtonKind::Ghost,
        interactive && !control.closing(),
    );
    if focus && interactive && !control.closing() {
        cancel_response.request_focus();
    }
    if cancel_response.clicked() {
        action = Some(Action::Cancel);
    }
    let current_source = control.selected.is_some_and(|id| {
        control
            .sources
            .iter()
            .take(MAX_SOURCES)
            .any(|s| s.id == id && s.valid())
    });
    if w::button(
        ui,
        Id::unique("native-recording-start"),
        start,
        "Start recording",
        w::ButtonKind::Primary,
        configurable && current_source && control.consent,
    )
    .clicked()
    {
        action = Some(Action::Start);
    }
    action
}

pub fn show(ui: &mut Ui, control: &mut Control, interactive: bool, focus: bool) -> Option<Action> {
    let frame = egui::Frame::new()
        .fill(theme::MODAL)
        .stroke(egui::Stroke::new(m::HAIRLINE, theme::LINE_STRONG))
        .corner_radius(m::DIALOG_RADIUS)
        .inner_margin(m::DIALOG_PADDING)
        .shadow(theme::dialog_shadow());
    let mut action = None;
    let modal = egui::Modal::new(Id::unique("native-recording-dialog"))
        .backdrop_color(theme::scrim())
        .frame(frame)
        .show(ui.ctx(), |ui| {
            ui.set_width(m::DIALOG_FORM_WIDTH - (m::DIALOG_PADDING + m::HAIRLINE) * 2.);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            if !interactive {
                ui.disable();
            }
            ui.label(egui::RichText::new("Record global input").font(FontRole::DialogTitle.id()));
            ui.add_space(theme::GAP);
            action = controls(ui, control, interactive, focus);
        });
    if interactive && !control.closing() && modal.should_close() {
        action = Some(Action::Cancel);
    }
    action
}
