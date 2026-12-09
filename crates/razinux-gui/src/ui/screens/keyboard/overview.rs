use super::*;
use crate::ui::icons::Icon;
pub(super) fn show(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    settings: &KeyboardSettings,
) -> Vec<PageAction> {
    let d = data.device;
    let id = Id::unique(("keyboard-overview", d.id));
    let mut actions = vec![];
    header(
        ui,
        rect,
        id,
        &d.model,
        if d.connection == Connection::Usb {
            "Connected over USB."
        } else {
            connection(d)
        },
        !d.connected,
    );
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
    let empty = BTreeSet::new();
    keyboard_at(
        ui,
        Rect::from_center_size(
            stage.center() - Vec2::new(s::ZERO, m::CARD_GAP),
            k::OVERVIEW_ART.into(),
        ),
        id.with("diagram"),
        data,
        settings,
        &empty,
        &empty,
        mapped(d, Capability::Lighting),
        false,
    );
    w::label_center(
        ui,
        id.with("profile"),
        stage.center() + Vec2::new(s::ZERO, k::OVERVIEW_PROFILE_Y),
        &format!("PROFILE · {}", data.profile),
        FontRole::Caps,
        theme::FAINT,
    );
    let enabled = settings
        .lighting
        .layers
        .iter()
        .rev()
        .filter(|l| l.enabled)
        .map(|l| l.name.as_str())
        .collect::<Vec<_>>()
        .join(" over ");
    let cards = [
        (
            DeviceSection::Lighting,
            format!("{} layers", settings.lighting.layers.len()),
            if enabled.is_empty() {
                "All layers off".into()
            } else {
                enabled
            },
        ),
        (
            DeviceSection::Keys,
            format!("{} remapped keys", settings.keymap[0].len()),
            "Base layer".into(),
        ),
    ];
    let mut y = top;
    for (section, value, sub) in cards {
        if !crate::ui::state::sections(d).contains(&section) {
            continue;
        }
        let r = Rect::from_min_size(
            Pos2::new(right, y),
            Vec2::new(p::OVERVIEW_RIGHT, p::OVERVIEW_CARD),
        );
        card(
            ui,
            r,
            id.with(section.label()),
            section.label(),
            &value,
            &sub,
        );
        if w::interaction(
            ui,
            Id::unique(("keyboard-open", d.id, section.label())),
            r,
            section.label(),
            true,
        )
        .clicked()
        {
            actions.push(PageAction::Open(section))
        }
        y += p::OVERVIEW_CARD + m::CARD_GAP;
    }
    if d.level(Capability::GameMode) != CapLevel::Absent {
        let r = Rect::from_min_size(
            Pos2::new(right, y),
            Vec2::new(p::OVERVIEW_RIGHT, k::GAME_CARD_HEIGHT),
        );
        card(
            ui,
            r,
            id.with("game"),
            "Game mode",
            if settings.game_mode { "On" } else { "Off" },
            "Profile intent · input filtering not connected.",
        );
        let toggle = Rect::from_min_size(
            Pos2::new(
                r.right() - m::CARD_PADDING - m::TOGGLE_WIDTH,
                r.top() + m::CARD_GAP,
            ),
            Vec2::new(m::TOGGLE_WIDTH, theme::CONTROL_HEIGHT),
        );
        if mapped(d, Capability::GameMode) {
            let mut value = settings.game_mode;
            if scope(ui, toggle, id.with("game-scope"), |ui| {
                w::compact_toggle(
                    ui,
                    Id::unique(("keyboard-game", d.id)),
                    "Game mode",
                    &mut value,
                )
            })
            .changed()
            {
                actions.push(PageAction::Keyboard(KeyboardEdit::GameMode(value)))
            }
        } else {
            hint(ui, id.with("game-not"), toggle.min, "Not yet");
        }
        y += k::GAME_CARD_HEIGHT + m::CARD_GAP;
    }
    let r = Rect::from_min_size(
        Pos2::new(right, y),
        Vec2::new(p::OVERVIEW_RIGHT, p::OVERVIEW_CARD),
    );
    card(
        ui,
        r,
        id.with("device"),
        "Device",
        &format!("Firmware {}", d.firmware.as_deref().unwrap_or("unknown")),
        &format!("{} Hz polling", settings.polling_hz),
    );
    if w::interaction(
        ui,
        Id::unique(("keyboard-open", d.id, "Device")),
        r,
        "Device",
        true,
    )
    .clicked()
    {
        actions.push(PageAction::Open(DeviceSection::Device))
    }
    actions
}
fn card(ui: &Ui, r: Rect, id: Id, title: &str, value: &str, sub: &str) {
    panel(ui, r);
    let pos = r.min + Vec2::new(m::CARD_PADDING, p::CARD_PAD_Y);
    w::label_at(
        ui,
        id.with("cap"),
        pos,
        &title.to_uppercase(),
        FontRole::Caps,
        theme::FAINT,
    );
    if title != "Game mode" {
        Icon::Right.paint(
            ui,
            Rect::from_min_size(
                Pos2::new(r.right() - m::CARD_PADDING - m::BUTTON_PAD_X, pos.y),
                Vec2::splat(m::BUTTON_PAD_X),
            ),
            theme::FAINT,
        );
    }
    label(
        ui,
        id.with("value"),
        pos + Vec2::new(s::ZERO, p::CARD_VALUE_Y),
        value,
        FontRole::OverviewValue,
    );
    paragraph(
        ui,
        id.with("hint"),
        Rect::from_min_max(
            pos + Vec2::new(s::ZERO, p::CARD_HINT_Y),
            r.max - Vec2::splat(m::CARD_PADDING),
        ),
        sub,
    );
}
