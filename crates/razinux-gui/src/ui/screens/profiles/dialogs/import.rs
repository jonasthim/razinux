use super::*;
#[allow(clippy::too_many_arguments)] // The form edits an isolated import preview, not workspace state.
pub(super) fn show(
    ui: &mut Ui,
    data: &Data<'_>,
    state: &PageState,
    path: &mut String,
    bundle: &mut Option<ProfileBundle>,
    policy: &mut ImportConflict,
    actions: &mut Vec<Action>,
) -> (Option<Action>, bool) {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = m::CARD_GAP;
        let width = ui.available_width() - w::button_width(ui, "Choose file") - m::CARD_GAP;
        let response = ui.add_sized(
            Vec2::new(width, theme::CONTROL_HEIGHT),
            egui::TextEdit::singleline(path)
                .id(Id::unique("profile-path"))
                .font(FontRole::Mono.id())
                .hint_text("Absolute profile path; press Enter"),
        );
        if state.focus_cancel {
            response.request_focus();
        }
        if response.changed() {
            *bundle = None;
            changed = true;
        }
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            actions.push(Action::Load(path.clone()));
        }
        let r = Rect::from_min_size(
            ui.cursor().min,
            Vec2::new(w::button_width(ui, "Choose file"), theme::CONTROL_HEIGHT),
        );
        if w::button(
            ui,
            Id::unique("profile-choose-file"),
            r,
            "Choose file",
            w::ButtonKind::Normal,
            !state.picking && !state.loading,
        )
        .clicked()
        {
            actions.push(Action::ChooseFile);
        }
        ui.allocate_rect(r, egui::Sense::hover());
    });
    ui.add_space(p::FORM_GAP);
    let Some(bundle) = bundle else {
        ui.label(
            egui::RichText::new(if state.loading {
                "Loading profile…"
            } else {
                "Load a Razinux profile to review its contents before importing."
            })
            .font(FontRole::Hint.id())
            .color(theme::MUTED),
        );
        return (None, changed);
    };
    w::key_value(ui, "Profile name", &bundle.profile.name);
    egui::ScrollArea::vertical()
        .id_salt("import-devices")
        .max_height(p::IMPORT_LIST_MAX)
        .show(ui, |ui| {
            for id in bundle.profile.devices.keys() {
                let name = data
                    .devices
                    .iter()
                    .find(|d| d.id == *id)
                    .map(|d| d.model.clone())
                    .or_else(|| bundle.profile.device_names.get(id).cloned())
                    .unwrap_or_else(|| id.to_string());
                let connected = data.devices.iter().any(|d| d.id == *id && d.connected);
                let (row, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), p::FORM_ROW),
                    egui::Sense::hover(),
                );
                ui.painter().line_segment(
                    [row.left_top(), row.right_top()],
                    egui::Stroke::new(m::HAIRLINE, theme::LINE),
                );
                hint(
                    ui,
                    Id::unique(("import-model", id)),
                    row.min + Vec2::new(s::ZERO, m::CARD_GAP),
                    &name,
                );
                let text = if connected {
                    "Connected"
                } else {
                    "Not connected · kept for later"
                };
                let bw = w::galley(ui, text, FontRole::Badge, theme::TEXT).size().x
                    + m::BADGE_PAD_X * 2.;
                w::badge_at(
                    ui,
                    Id::unique(("import-connected", id)),
                    Pos2::new(row.right() - bw, row.center().y - m::BADGE_HEIGHT / 2.),
                    text,
                    if connected {
                        w::BadgeKind::Ok
                    } else {
                        w::BadgeKind::Muted
                    },
                );
            }
        });
    if data
        .workspace
        .profiles
        .iter()
        .any(|p| p.name.to_lowercase() == bundle.profile.name.to_lowercase())
    {
        ui.add_space(p::FORM_GAP);
        ui.label(
            egui::RichText::new(format!(
                "A profile named {} already exists",
                bundle.profile.name
            ))
            .font(FontRole::Hint.id())
            .color(theme::MUTED),
        );
        ui.add_space(p::ICON_GAP);
        w::segmented(
            ui,
            Id::unique("profile-import-conflict"),
            policy,
            &[
                (ImportConflict::Replace, "Replace it"),
                (ImportConflict::KeepBoth, "Keep both"),
            ],
        );
    }
    (Some(Action::Import(bundle.clone(), *policy)), changed)
}
