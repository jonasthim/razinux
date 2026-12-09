use super::*;
pub(super) fn show(
    ui: &mut Ui,
    capture: Rect,
    id: Id,
    data: &Data<'_>,
    state: &mut PageState,
    actions: &mut Vec<Action>,
) {
    panel(ui, capture);
    label(
        ui,
        id.with("capture-title"),
        capture.min + Vec2::splat(m::CARD_PADDING),
        "Map a new device",
        FontRole::SectionHeading,
    );
    let badge_text = if data.demonstration {
        "Sample mode"
    } else {
        "Capture mode"
    };
    let badge_width = w::galley(ui, badge_text, FontRole::Badge, theme::TEXT)
        .size()
        .x
        + m::BADGE_PAD_X * 2.;
    w::badge_at(
        ui,
        id.with("capture-mode"),
        Pos2::new(
            capture.right() - m::CARD_PADDING - badge_width,
            capture.top() + m::CARD_PADDING,
        ),
        badge_text,
        w::BadgeKind::Accent,
    );
    paragraph(
        ui,
        id.with("capture-intro"),
        Rect::from_min_size(
            capture.min + Vec2::new(m::CARD_PADDING, p::CAPTURE_INTRO_Y),
            Vec2::new(
                capture.width() - m::CARD_PADDING * 2.,
                p::CAPTURE_INTRO_HEIGHT,
            ),
        ),
        if data.demonstration {
            "Try the capture workflow using authored sample reports. Real USB observation is still being implemented."
        } else {
            "Record the reports a device sends while you change one setting at a time. The capture is saved to a file."
        },
    );
    hint(
        ui,
        id.with("device-label"),
        capture.min + Vec2::new(m::CARD_PADDING, p::DEVICE_LABEL_Y),
        "Device",
    );
    if !data
        .devices
        .iter()
        .any(|d| Some(d.id) == state.capture_device)
    {
        state.capture_device = data
            .devices
            .iter()
            .find(|d| !d.gaps.is_empty())
            .or_else(|| data.devices.first())
            .map(|d| d.id);
    }
    let start_width = w::icon_button_width(ui, "Start capture");
    let start = Rect::from_min_size(
        Pos2::new(
            capture.right() - m::CARD_PADDING - start_width,
            capture.top() + p::DEVICE_CONTROL_Y,
        ),
        Vec2::new(start_width, theme::CONTROL_HEIGHT),
    );
    let selector = Rect::from_min_size(
        capture.min + Vec2::new(m::CARD_PADDING, p::DEVICE_CONTROL_Y),
        Vec2::new(
            start.left() - capture.left() - m::CARD_PADDING - m::CARD_GAP,
            theme::CONTROL_HEIGHT,
        ),
    );
    scope(ui, selector, id.with("device-area"), |ui| {
        let choices = data
            .devices
            .iter()
            .map(|d| (Some(d.id), d.model.as_str()))
            .collect::<Vec<_>>();
        ui.add_enabled_ui(data.interactive && !choices.is_empty(), |ui| {
            w::dropdown(
                ui,
                id.with("device"),
                "Capture device",
                &mut state.capture_device,
                &choices,
                selector.width(),
            );
        });
    });
    let can_start = data.interactive
        && !data.capture.active()
        && !data.capture.has_unsaved()
        && state
            .capture_device
            .is_some_and(|id| data.capture_available.contains(&id));
    if w::labelled_icon_button(
        ui,
        id.with("start-capture"),
        start,
        "Start capture",
        crate::ui::icons::Icon::Record,
        false,
        w::ButtonKind::Primary,
        can_start,
    )
    .on_hover_text(if data.capture.has_unsaved() {
        "Export or discard the previous capture first."
    } else {
        "Start a local capture for the selected device."
    })
    .clicked()
        && let Some(device) = state.capture_device
    {
        actions.push(Action::StartCapture(device));
    }
    let document = data.capture.document();
    let origin = document.map(|d| d.origin);
    let caption = if origin == Some(CaptureOrigin::Demonstration) {
        "LAST CAPTURE · SAMPLE"
    } else if document.is_some() {
        "LAST CAPTURE"
    } else {
        "LAST CAPTURE · NONE YET"
    };
    w::label_at(
        ui,
        id.with("last-caption"),
        capture.min + Vec2::new(m::CARD_PADDING, p::LAST_CAPTION_Y),
        caption,
        FontRole::Caps,
        theme::FAINT,
    );
    let log = Rect::from_min_size(
        capture.min + Vec2::new(m::CARD_PADDING, p::LAST_LOG_Y),
        Vec2::new(capture.width() - m::CARD_PADDING * 2., p::LAST_LOG_HEIGHT),
    );
    w::panel_at(ui, log, m::NUMBER_RADIUS, theme::CHROME);
    let inner = log.shrink(p::LOG_PAD);
    if let Some(document) = document {
        let reports = &document.capture.reports;
        let first = reports.len().saturating_sub(p::PREVIEW_REPORTS);
        for (offset, report) in reports[first..].iter().enumerate() {
            let direction = match report.direction {
                ReportDirection::ToDevice => ">",
                ReportDirection::FromDevice => "<",
            };
            let bytes = report
                .bytes
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<Vec<_>>()
                .join(" ");
            w::elided_label(
                ui,
                id.with(("preview", offset)),
                Rect::from_min_size(
                    inner.min + Vec2::new(p::ZERO, offset as f32 * p::LOG_ROW),
                    Vec2::new(inner.width(), p::LOG_ROW),
                ),
                &format!("{direction} {bytes}"),
                FontRole::Mono,
                theme::MUTED,
            );
        }
    } else {
        hint(
            ui,
            id.with("no-capture"),
            inner.min,
            "No capture has been saved in this session.",
        );
    }
    let reports = document.map_or(0, |d| d.capture.reports.len());
    let counts = if data.capture.has_unsaved() {
        format!("{reports} reports · unsaved")
    } else if reports > p::PREVIEW_REPORTS {
        format!("{reports} reports · last {} shown", p::PREVIEW_REPORTS)
    } else {
        format!("{reports} reports")
    };
    hint(
        ui,
        id.with("capture-counts"),
        capture.min + Vec2::new(m::CARD_PADDING, p::CAPTURE_FOOTER_Y + p::COUNTS_INSET),
        &counts,
    );
    let export_width = w::button_width(ui, "Export capture");
    let export = Rect::from_min_size(
        Pos2::new(
            capture.right() - m::CARD_PADDING - export_width,
            capture.top() + p::CAPTURE_FOOTER_Y,
        ),
        Vec2::new(export_width, theme::CONTROL_HEIGHT),
    );
    if w::button(
        ui,
        id.with("export-capture"),
        export,
        "Export capture",
        w::ButtonKind::Normal,
        data.interactive && document.is_some() && !data.capture.active(),
    )
    .clicked()
    {
        actions.push(Action::ExportCapture);
    }
}
