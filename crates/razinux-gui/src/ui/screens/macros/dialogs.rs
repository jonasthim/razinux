use super::*;
fn field(ui: &mut Ui, id: Id, label: &str, value: &mut String) -> egui::Response {
    ui.label(
        egui::RichText::new(label)
            .font(FontRole::Hint.id())
            .color(theme::MUTED),
    );
    ui.add_space(theme::profiles::ICON_GAP);
    ui.add_sized(
        Vec2::new(ui.available_width(), theme::CONTROL_HEIGHT),
        egui::TextEdit::singleline(value)
            .id(id)
            .font(FontRole::Body.id()),
    )
}
fn step_form(
    ui: &mut Ui,
    form: &mut StepForm,
    focus: bool,
    error: &mut Option<String>,
) -> Option<Action> {
    let response = field(ui, Id::unique("macro-step-at"), "At (ms)", &mut form.at);
    if focus {
        response.request_focus();
    }
    if response.changed() {
        *error = None;
    }
    ui.add_space(theme::GAP);
    ui.label(
        egui::RichText::new("Action")
            .font(FontRole::Hint.id())
            .color(theme::MUTED),
    );
    ui.add_space(theme::profiles::ICON_GAP);
    let mut kinds = vec![
        (StepKind::KeyDown, "Key down"),
        (StepKind::KeyUp, "Key up"),
        (StepKind::MouseDown, "Mouse down"),
        (StepKind::MouseUp, "Mouse up"),
        (StepKind::Delay, "Delay"),
    ];
    if form.frame.is_some() {
        kinds.push((StepKind::LinuxFrame, "Linux input frame"));
    }
    if w::dropdown(
        ui,
        Id::unique("macro-step-kind"),
        "Action",
        &mut form.kind,
        &kinds,
        ui.available_width(),
    )
    .changed()
    {
        *error = None;
    }
    ui.add_space(theme::GAP);
    if matches!(form.kind, StepKind::KeyDown | StepKind::KeyUp) {
        ui.label(
            egui::RichText::new("Key identity")
                .font(FontRole::Hint.id())
                .color(theme::MUTED),
        );
        ui.add_space(theme::profiles::ICON_GAP);
        if w::dropdown(
            ui,
            Id::unique("macro-step-key-source"),
            "Key identity",
            &mut form.key_source,
            &[
                (KeySource::LinuxEvdev, "Linux key code"),
                (KeySource::DesktopPhysical, "Focused physical key"),
                (KeySource::DesktopLogical, "Focused logical key"),
                (KeySource::DesktopModifier, "Generic modifier"),
            ],
            ui.available_width(),
        )
        .changed()
        {
            *error = None;
        }
        ui.add_space(theme::GAP);
    }
    let changed = match form.kind {
        StepKind::KeyDown | StepKind::KeyUp => field(
            ui,
            Id::unique("macro-step-code"),
            "Key code",
            &mut form.code,
        )
        .on_hover_text(match form.key_source {
            KeySource::LinuxEvdev => "Numeric Linux EV_KEY code; main Enter 28, keypad Enter 96",
            KeySource::DesktopModifier => "Control, Shift, Alt or Meta; side is unspecified",
            _ => "Focused-window label, such as KeyA or Enter; not a native Linux code",
        })
        .changed(),
        StepKind::Delay => field(
            ui,
            Id::unique("macro-step-delay"),
            "Wait (ms)",
            &mut form.duration,
        )
        .changed(),
        StepKind::LinuxFrame => {
            let count = form
                .frame
                .as_ref()
                .map_or(0, |(_, frame)| frame.samples.len());
            ui.label(
                egui::RichText::new(format!(
                    "{count} samples stay grouped when the report time changes."
                ))
                .font(FontRole::Hint.id())
                .color(theme::MUTED),
            );
            false
        }
        _ => w::dropdown(
            ui,
            Id::unique("macro-step-button"),
            "Mouse button",
            &mut form.button,
            &[
                (MouseAction::LeftClick, "Left"),
                (MouseAction::RightClick, "Right"),
                (MouseAction::MiddleClick, "Middle"),
                (MouseAction::Back, "Back"),
                (MouseAction::Forward, "Forward"),
            ],
            ui.available_width(),
        )
        .changed(),
    };
    if changed {
        *error = None;
    }
    form.step()
        .ok()
        .map(|step| Action::Replace(form.index, step))
}
pub(super) fn show(
    ui: &mut Ui,
    state: &mut PageState,
    editor: &mut MacroEditor,
    interactive: bool,
    actions: &mut Vec<Action>,
) {
    let Some(mut dialog) = state.dialog.take() else {
        return;
    };
    let delete = matches!(dialog, Dialog::Delete(_));
    let mut close = false;
    let frame = egui::Frame::new()
        .fill(theme::MODAL)
        .stroke(egui::Stroke::new(m::HAIRLINE, theme::LINE_STRONG))
        .corner_radius(m::DIALOG_RADIUS)
        .inner_margin(m::DIALOG_PADDING)
        .shadow(theme::dialog_shadow());
    let modal = egui::Modal::new(Id::unique("macro-dialog")).backdrop_color(theme::scrim()).frame(frame).show(ui.ctx(), |ui| {
        ui.set_width(theme::profiles::FORM_WIDTH - (m::DIALOG_PADDING + m::HAIRLINE) * 2.);
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        if !interactive { ui.disable(); }
        ui.label(egui::RichText::new(if delete { "Delete macro?" } else { "Edit step" }).font(FontRole::DialogTitle.id()));
        ui.add_space(theme::GAP);
        let action = match &mut dialog {
            Dialog::Delete(id) => {
                ui.label(egui::RichText::new("Assignments to this macro will be disabled in saved profiles. Device settings are not written by this action.").font(FontRole::Body.id()).color(theme::MUTED));
                Some(Action::Delete(*id))
            }
            Dialog::Step(form) => step_form(ui, form, state.focus, &mut editor.error),
        };
        if let Some(error) = &editor.error { ui.add_space(theme::GAP); ui.colored_label(theme::DANGER,error); }
        ui.add_space(theme::GAP);
        let (r,_) = ui.allocate_exact_size(Vec2::new(ui.available_width(),theme::CONTROL_HEIGHT),egui::Sense::hover());
        let text = if state.waiting { "Saving…" } else if delete { "Delete and unassign" } else { "Save step" };
        let width = w::button_width(ui,text);
        let primary = Rect::from_min_size(Pos2::new(r.right()-width,r.top()),Vec2::new(width,theme::CONTROL_HEIGHT));
        let confirm = w::button(ui,Id::unique("macro-dialog-confirm"),primary,text,if delete { w::ButtonKind::Danger } else { w::ButtonKind::Primary },interactive&&!state.waiting&&action.is_some());
        if confirm.clicked() && let Some(action) = action { actions.push(action); }
        let width = w::button_width(ui,"Cancel");
        let cancel = Rect::from_min_size(Pos2::new(primary.left()-theme::GAP-width,r.top()),Vec2::new(width,theme::CONTROL_HEIGHT));
        let response = w::button(ui,Id::unique("macro-dialog-cancel"),cancel,"Cancel",w::ButtonKind::Ghost,interactive&&!state.waiting);
        if state.focus && delete { response.request_focus(); }
        if response.clicked() { close=true; }
    });
    state.focus = false;
    if !close && (!interactive || state.waiting || !modal.should_close()) {
        state.dialog = Some(dialog);
    }
}
