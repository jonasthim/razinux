use super::*;
mod import;
fn field(ui: &mut Ui, id: Id, label_text: &str, value: &mut String) -> egui::Response {
    ui.label(
        egui::RichText::new(label_text)
            .font(FontRole::Hint.id())
            .color(theme::MUTED),
    );
    ui.add_space(p::ICON_GAP);
    ui.add_sized(
        Vec2::new(ui.available_width(), theme::CONTROL_HEIGHT),
        egui::TextEdit::singleline(value)
            .id(id)
            .font(FontRole::Body.id()),
    )
}
fn profile_fields(ui: &mut Ui, name: &mut String, description: &mut String, focus: bool) -> bool {
    let response = field(ui, Id::unique("profile-name"), "Profile name", name);
    if focus {
        response.request_focus();
    }
    ui.add_space(p::FORM_GAP);
    response.changed()
        | field(
            ui,
            Id::unique("profile-description"),
            "Description",
            description,
        )
        .changed()
}
fn body(
    ui: &mut Ui,
    data: &Data<'_>,
    state: &PageState,
    dialog: &mut Dialog,
    actions: &mut Vec<Action>,
) -> (Option<Action>, bool) {
    match dialog {
        Dialog::New {
            name,
            description,
            source,
        } => {
            let mut changed = profile_fields(ui, name, description, state.focus_cancel);
            ui.add_space(p::FORM_GAP);
            ui.label(
                egui::RichText::new("Start from")
                    .font(FontRole::Hint.id())
                    .color(theme::MUTED),
            );
            ui.add_space(p::ICON_GAP);
            let mut measured_sources: Vec<_> = SavedHeadsetModel::measured_stock_models()
                .map(|model| {
                    (
                        ProfileSource::AudioDefaults(model),
                        format!("{} defaults", model.name()),
                    )
                })
                .chain(SavedMatModel::ALL.into_iter().map(|model| {
                    (
                        ProfileSource::MatDefaults(model),
                        format!("{} defaults", model.name()),
                    )
                }))
                .chain(
                    ProfileBundle::measured_keyboard_stock_models().map(|(product, name)| {
                        (
                            ProfileSource::KeyboardDefaults(product),
                            format!("{name} defaults"),
                        )
                    }),
                )
                .chain(
                    ProfileBundle::measured_mouse_stock_models().filter_map(|(product, _)| {
                        let name = ProfileBundle::measured_mouse_stock_label(product)?;
                        Some((
                            ProfileSource::MouseDefaults(product),
                            format!("{name} defaults"),
                        ))
                    }),
                )
                .collect();
            measured_sources.sort_by(|left, right| left.1.cmp(&right.1));
            let sources: Vec<_> = [
                (ProfileSource::CurrentSettings, "Current settings"),
                (ProfileSource::NagaDefaults, "Naga Pro defaults"),
                (ProfileSource::ViperMiniDefaults, "Viper Mini defaults"),
                (ProfileSource::BasiliskV3Defaults, "Basilisk V3 defaults"),
                (ProfileSource::CobraProDefaults, "Cobra Pro defaults"),
                (
                    ProfileSource::DeathAdderV3ProDefaults,
                    "DeathAdder V3 Pro defaults",
                ),
                (
                    ProfileSource::DeathAdderV3ProHyperPollingDefaults,
                    "DeathAdder V3 Pro HyperPolling defaults",
                ),
                (
                    ProfileSource::HuntsmanV3ProDefaults,
                    "Huntsman V3 Pro defaults",
                ),
            ]
            .into_iter()
            .chain(
                measured_sources
                    .iter()
                    .map(|(source, label)| (*source, label.as_str())),
            )
            .collect();
            changed |= w::dropdown(
                ui,
                Id::unique("profile-source"),
                "Start from",
                source,
                &sources,
                ui.available_width(),
            )
            .changed();
            let action = (!name.trim().is_empty()).then(|| Action::Create {
                name: name.clone(),
                description: description.clone(),
                source: *source,
            });
            (action, changed)
        }
        Dialog::Rename {
            id,
            name,
            description,
        } => {
            let changed = profile_fields(ui, name, description, state.focus_cancel);
            let action = (!name.trim().is_empty()).then(|| {
                Action::Edit(WorkspaceEdit::RenameProfile {
                    id: *id,
                    name: name.clone(),
                    description: description.clone(),
                })
            });
            (action, changed)
        }
        Dialog::Duplicate { id, name } => {
            let response = field(ui, Id::unique("profile-name"), "Profile name", name);
            if state.focus_cancel {
                response.request_focus();
            }
            (
                (!name.trim().is_empty()).then(|| {
                    Action::Edit(WorkspaceEdit::DuplicateProfile {
                        id: *id,
                        name: name.clone(),
                    })
                }),
                response.changed(),
            )
        }
        Dialog::Delete(id) => {
            let fallback = data
                .workspace
                .fallback_profile
                .filter(|v| v != id)
                .or_else(|| {
                    data.workspace
                        .profiles
                        .iter()
                        .find(|p| p.id != *id)
                        .map(|p| p.id)
                });
            let text = if let Some(fallback) = fallback {
                let name = data
                    .workspace
                    .profiles
                    .iter()
                    .find(|p| p.id == fallback)
                    .map_or("the fallback profile", |p| p.name.as_str());
                format!(
                    "App rules using this profile will fall back to {name}. Copies already stored on devices stay on those devices."
                )
            } else {
                "This removes the last profile and its app rules. Copies already stored on devices stay on those devices.".into()
            };
            let mut job = egui::text::LayoutJob::default();
            job.append(&text, s::ZERO, FontRole::Body.format(theme::MUTED));
            ui.label(job);
            (Some(Action::Edit(WorkspaceEdit::DeleteProfile(*id))), false)
        }
        Dialog::Rule(rule) => {
            let response = field(
                ui,
                Id::unique("rule-label"),
                "When this is focused",
                &mut rule.label,
            );
            if state.focus_cancel {
                response.request_focus();
            }
            let mut changed = response.changed();
            ui.add_space(p::FORM_GAP);
            changed |= field(
                ui,
                Id::unique("rule-pattern"),
                "Window class",
                &mut rule.window_class,
            )
            .changed();
            ui.add_space(p::FORM_GAP);
            ui.label(
                egui::RichText::new("Use profile")
                    .font(FontRole::Hint.id())
                    .color(theme::MUTED),
            );
            ui.add_space(p::ICON_GAP);
            let choices: Vec<_> = data
                .workspace
                .profiles
                .iter()
                .map(|p| (p.id, p.name.as_str()))
                .collect();
            changed |= w::dropdown(
                ui,
                Id::unique("rule-dialog-profile"),
                "Use profile",
                &mut rule.profile,
                &choices,
                ui.available_width(),
            )
            .changed();
            let action = (!rule.label.trim().is_empty() && !rule.window_class.trim().is_empty())
                .then(|| Action::Edit(WorkspaceEdit::PutRule(rule.clone())));
            (action, changed)
        }
        Dialog::Import {
            path,
            bundle,
            policy,
        } => import::show(ui, data, state, path, bundle, policy, actions),
        Dialog::Export {
            path,
            bundle,
            replace,
        } => {
            let response = field(ui, Id::unique("profile-export-path"), "Profile file", path);
            if state.focus_cancel {
                response.request_focus();
            }
            let changed = response.changed();
            if changed {
                *replace = false;
            }
            ui.add_space(p::FORM_GAP);
            let text = if state.picking {
                "Choosing file…"
            } else {
                "Choose file"
            };
            let r = Rect::from_min_size(
                ui.cursor().min,
                Vec2::new(w::button_width(ui, text), theme::CONTROL_HEIGHT),
            );
            if w::button(
                ui,
                Id::unique("profile-choose-file"),
                r,
                text,
                w::ButtonKind::Normal,
                !state.picking,
            )
            .clicked()
            {
                actions.push(Action::ChooseFile);
            }
            ui.allocate_rect(r, egui::Sense::hover());
            ui.add_space(p::FORM_GAP);
            w::toggle(
                ui,
                Id::unique("profile-export-replace"),
                "Replace existing file",
                replace,
            );
            (
                (!path.trim().is_empty() && !state.picking)
                    .then(|| Action::Write(path.clone(), bundle.clone(), *replace)),
                changed,
            )
        }
    }
}
pub(super) fn show(ui: &mut Ui, data: &Data<'_>, state: &mut PageState, actions: &mut Vec<Action>) {
    let Some(mut dialog) = state.dialog.take() else {
        return;
    };
    let delete = matches!(dialog, Dialog::Delete(_));
    let width = if delete {
        p::DELETE_WIDTH
    } else {
        p::FORM_WIDTH
    };
    let frame = egui::Frame::new()
        .fill(theme::MODAL)
        .stroke(egui::Stroke::new(m::HAIRLINE, theme::LINE_STRONG))
        .corner_radius(m::DIALOG_RADIUS)
        .inner_margin(m::DIALOG_PADDING)
        .shadow(theme::dialog_shadow());
    let mut close = false;
    let mut changed = false;
    let modal = egui::Modal::new(Id::unique("profile-dialog"))
        .backdrop_color(theme::scrim())
        .frame(frame)
        .show(ui.ctx(), |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.set_width(width - (m::DIALOG_PADDING + m::HAIRLINE) * 2.);
            if data.busy || !data.interactive {
                ui.disable();
            }
            let title = match &dialog {
                Dialog::New { .. } => "New profile".into(),
                Dialog::Rename { .. } => "Rename profile".into(),
                Dialog::Duplicate { .. } => "Duplicate profile".into(),
                Dialog::Delete(id) => format!(
                    "Delete the {} profile?",
                    data.workspace
                        .profiles
                        .iter()
                        .find(|p| p.id == *id)
                        .map_or("selected", |p| p.name.as_str())
                ),
                Dialog::Rule(_) => "Application rule".into(),
                Dialog::Import { path, .. }
                    if state
                        .synapse_import
                        .as_ref()
                        .is_some_and(|source| source.path == *path && source.selects_macro()) =>
                {
                    "Import macro".into()
                }
                Dialog::Import { .. } => "Import profile".into(),
                Dialog::Export { .. } => "Export profile".into(),
            };
            let action_text = if data.busy || state.waiting || state.writing {
                "Saving…"
            } else {
                match dialog {
                    Dialog::New { .. } => "Save profile",
                    Dialog::Rename { .. } | Dialog::Rule(_) => "Save",
                    Dialog::Duplicate { .. } => "Duplicate",
                    Dialog::Delete(_) => "Delete profile",
                    Dialog::Import { .. } => "Import",
                    Dialog::Export { .. } => "Export",
                }
            };
            ui.label(egui::RichText::new(title).font(FontRole::DialogTitle.id()));
            ui.add_space(if delete { m::CARD_GAP } else { p::FORM_GAP });
            let (confirm, body_changed) = body(ui, data, state, &mut dialog, actions);
            changed = body_changed;
            if let Some(error) = state.error.as_ref().filter(|_| !changed) {
                ui.add_space(p::FORM_GAP);
                ui.label(
                    egui::RichText::new(error)
                        .font(FontRole::Hint.id())
                        .color(theme::DANGER),
                );
            }
            ui.add_space(p::FORM_GAP);
            let (row, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), theme::CONTROL_HEIGHT),
                egui::Sense::hover(),
            );
            let width = w::button_width(ui, action_text);
            let primary = Rect::from_min_size(
                Pos2::new(row.right() - width, row.top()),
                Vec2::new(width, theme::CONTROL_HEIGHT),
            );
            let kind = if delete {
                w::ButtonKind::Danger
            } else {
                w::ButtonKind::Primary
            };
            if w::button(
                ui,
                Id::unique("profile-confirm"),
                primary,
                action_text,
                kind,
                confirm.is_some()
                    && !data.busy
                    && !state.waiting
                    && !state.writing
                    && !state.picking
                    && !state.loading,
            )
            .clicked()
                && let Some(action) = confirm
            {
                actions.push(action);
            }
            let width = w::button_width(ui, "Cancel");
            let cancel = Rect::from_min_size(
                Pos2::new(primary.left() - m::CARD_GAP - width, row.top()),
                Vec2::new(width, theme::CONTROL_HEIGHT),
            );
            let response = w::button(
                ui,
                Id::unique("profile-cancel"),
                cancel,
                "Cancel",
                w::ButtonKind::Ghost,
                !data.busy && !state.waiting && !state.writing,
            );
            if delete && state.focus_cancel {
                response.request_focus();
            }
            if response.clicked() {
                close = true;
            }
        });
    state.focus_cancel = false;
    if changed {
        state.error = None;
    }
    state.dialog =
        if close || (!data.busy && !state.waiting && !state.writing && modal.should_close()) {
            None
        } else {
            Some(dialog)
        };
}
