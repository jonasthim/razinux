use super::*;
pub(super) fn overview(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    settings: &MouseSettings,
) -> Vec<PageAction> {
    let d = data.device;
    let id = Id::unique(("mouse-overview", d.id));
    header(ui, rect, id, &d.model, connection(d), !d.connected);
    let (status, kind) = support(d);
    let bw = w::galley(ui, status, FontRole::Badge, theme::TEXT).size().x + m::BADGE_PAD_X * 2.;
    w::badge_at(
        ui,
        id.with("support"),
        Pos2::new(rect.right() - bw, rect.top() + m::CARD_PADDING),
        status,
        kind,
    );
    let top = rect.top() + p::HEADER_HEIGHT;
    let right = rect.right() - p::OVERVIEW_RIGHT;
    let stage = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(right - rect.left() - theme::GAP, m::DEVICE_STAGE_HEIGHT),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    art::paint(
        ui,
        id.with("art"),
        Rect::from_center_size(
            stage.center() - Vec2::new(s::ZERO, m::CARD_GAP),
            p::ART_OVERVIEW.into(),
        ),
        d.kind,
        colour(data.settings),
    );
    w::label_center(
        ui,
        id.with("profile"),
        stage.center() + Vec2::new(s::ZERO, p::ART_PROFILE_Y),
        &format!("PROFILE · {}", data.profile),
        FontRole::Caps,
        theme::FAINT,
    );
    let mut y = top;
    let mut actions = vec![];
    if let Some(battery) = d.battery_pct {
        let r = Rect::from_min_size(
            Pos2::new(right, y),
            Vec2::new(p::OVERVIEW_RIGHT, p::BATTERY_CARD),
        );
        panel(ui, r);
        let pos = r.min + Vec2::new(m::CARD_PADDING, p::CARD_PAD_Y);
        w::label_at(
            ui,
            id.with("battery-label"),
            pos,
            "BATTERY",
            FontRole::Caps,
            theme::FAINT,
        );
        label(
            ui,
            id.with("battery-value"),
            pos + Vec2::new(s::ZERO, p::BATTERY_VALUE_Y),
            &format!("{battery} %"),
            FontRole::OverviewValue,
        );
        let bar = Rect::from_min_size(
            Pos2::new(pos.x, r.top() + p::BATTERY_BAR_Y + m::CARD_PADDING),
            Vec2::new(r.width() - m::CARD_PADDING * 2., p::BATTERY_BAR),
        );
        ui.painter()
            .rect_filled(bar, m::HAIRLINE * 2., theme::LINE_STRONG);
        ui.painter().rect_filled(
            Rect::from_min_size(
                bar.min,
                Vec2::new(
                    bar.width() * f32::from(battery.min(100)) / 100.,
                    bar.height(),
                ),
            ),
            m::HAIRLINE * 2.,
            theme::OK,
        );
        y += p::BATTERY_CARD + m::CARD_GAP;
    }
    let sensitivity = &settings.sensitivity;
    let performance = sensitivity.stages.get(sensitivity.active).map_or_else(
        || "No sensitivity stage".into(),
        |v| {
            if sensitivity.separate_xy {
                format!("{} × {} DPI · {} Hz", v[0], v[1], settings.polling_hz)
            } else {
                format!("{} DPI · {} Hz", v[0], settings.polling_hz)
            }
        },
    );
    let changes = settings.buttons[0]
        .iter()
        .zip(&d.limits.buttons)
        .filter(|(a, b)| **a != b.default_assignment)
        .count();
    let macros = settings.buttons[0]
        .iter()
        .filter(|a| matches!(a, Assignment::Macro(_)))
        .count();
    let zone = settings.lighting.zones.first();
    let effect = zone.map_or("No lighting", |z| {
        super::super::home::effect_label(z.effect)
    });
    let zones = d
        .limits
        .zones
        .iter()
        .map(|z| z.label.as_str())
        .collect::<Vec<_>>()
        .join(" and ");
    let cards = [
        (
            DeviceSection::Performance,
            performance,
            format!(
                "Stage {} of {}",
                sensitivity.active + 1,
                sensitivity.stages.len()
            ),
        ),
        (
            DeviceSection::Buttons,
            format!("{changes} changed from default"),
            format!(
                "{macros} {} assigned",
                if macros == 1 { "macro" } else { "macros" }
            ),
        ),
        (DeviceSection::Lighting, effect.into(), zones),
        (
            DeviceSection::Device,
            format!("Firmware {}", d.firmware.as_deref().unwrap_or("unknown")),
            format!("{} on-board slots", d.limits.onboard_slots),
        ),
    ];
    for (section, value, sub) in cards {
        if !crate::ui::state::sections(d).contains(&section) {
            continue;
        }
        let r = Rect::from_min_size(
            Pos2::new(right, y),
            Vec2::new(p::OVERVIEW_RIGHT, p::OVERVIEW_CARD),
        );
        panel(ui, r);
        let response = w::interaction(
            ui,
            Id::unique(("mouse-open", d.id, section.label())),
            r,
            section.label(),
            true,
        );
        let pos = r.min + Vec2::new(m::CARD_PADDING, p::CARD_PAD_Y);
        w::label_at(
            ui,
            id.with((section.label(), "cap")),
            pos,
            &section.label().to_uppercase(),
            FontRole::Caps,
            theme::FAINT,
        );
        Icon::Right.paint(
            ui,
            Rect::from_min_size(
                Pos2::new(r.right() - m::CARD_PADDING - m::BUTTON_PAD_X, pos.y),
                Vec2::splat(m::BUTTON_PAD_X),
            ),
            theme::FAINT,
        );
        label(
            ui,
            id.with((section.label(), "value")),
            pos + Vec2::new(s::ZERO, p::CARD_VALUE_Y),
            &value,
            FontRole::OverviewValue,
        );
        hint(
            ui,
            id.with((section.label(), "hint")),
            pos + Vec2::new(s::ZERO, p::CARD_HINT_Y),
            &sub,
        );
        if response.clicked() {
            actions.push(PageAction::Open(section));
        }
        y += p::OVERVIEW_CARD + m::CARD_GAP;
    }
    actions
}
