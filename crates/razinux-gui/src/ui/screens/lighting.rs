//! Shared zone editor; previews are dispatched by the app controller.
use super::{common::*, mouse_edit::*};
use crate::ui::{
    art,
    theme::{self, FontRole, metrics as m, mouse as p, shell as s},
    widgets as w,
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{device::*, settings::*};
pub fn show(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    state: &mut DevicePageState,
) -> Vec<PageAction> {
    let d = data.device;
    let id = Id::unique(("zone-lighting", d.id));
    let mut actions = vec![];
    if !mapped(d, Capability::Lighting) {
        return super::device::not_mapped(ui, rect, data, "Lighting", Capability::Lighting);
    }
    if state
        .zone
        .as_ref()
        .is_some_and(|id| !d.limits.zones.iter().any(|z| &z.id == id))
    {
        state.zone = None
    }
    let targets: Vec<String> = d
        .limits
        .zones
        .iter()
        .filter(|z| state.zone.as_ref().is_none_or(|id| &z.id == id))
        .map(|z| z.id.clone())
        .collect();
    let Some(zone) = data
        .settings
        .lighting()
        .zones
        .iter()
        .find(|z| targets.contains(&z.zone))
    else {
        return super::device::not_mapped(ui, rect, data, "Lighting", Capability::Lighting);
    };
    header(
        ui,
        rect,
        id,
        "Lighting",
        "Each zone keeps its own effect per profile.",
        !d.connected,
    );

    let matching = Rect::from_min_size(
        Pos2::new(
            rect.right() - p::PERF_XY_WIDTH,
            rect.top() + m::CARD_PADDING,
        ),
        Vec2::new(p::PERF_XY_WIDTH, theme::CONTROL_HEIGHT),
    );
    scope(ui, matching, id.with("matching-scope"), |ui| {
        ui.add_enabled_ui(false, |ui| {
            let mut value = false;
            w::toggle(ui, id.with("matching"), "Match keyboard", &mut value)
                .on_hover_text("Shared lighting links are not implemented yet.");
        })
    });
    let top = rect.top() + p::HEADER_HEIGHT;
    let card = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(p::LIGHTING_LEFT, m::DEVICE_STAGE_HEIGHT),
    );
    panel(ui, card);
    let inner = card.shrink(m::CARD_PADDING);
    hint(ui, id.with("zone-label"), inner.min, "Zone");
    let mut choices: Vec<_> = d
        .limits
        .zones
        .iter()
        .map(|z| (Some(z.id.clone()), z.label.as_str()))
        .collect();
    if choices.len() > 1 {
        choices.push((
            None,
            if choices.len() == 2 {
                "Both"
            } else {
                "All zones"
            },
        ))
    }
    let r = Rect::from_min_size(
        inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
        Vec2::new(inner.width(), theme::CONTROL_HEIGHT),
    );
    scope(ui, r, id.with("zone-scope"), |ui| {
        egui::ScrollArea::horizontal()
            .id_salt(id.with("zone-scroll"))
            .show(ui, |ui| {
                w::segmented(ui, id.with("zone"), &mut state.zone, &choices)
            });
    });
    let effects = zone_effects(d, &targets);
    hint(
        ui,
        id.with("effect-label"),
        Pos2::new(inner.left(), card.top() + p::LIGHTING_EFFECT_Y),
        "Effect",
    );
    let gap = p::LIGHTING_EFFECT_GAP;
    let width = (inner.width() - gap * 2.) / 3.;
    let effect_top = card.top() + p::LIGHTING_EFFECT_Y + p::CONTROL_LABEL_GAP;
    for (i, effect) in effects.iter().enumerate() {
        let text = super::home::effect_label(*effect);
        let r = Rect::from_min_size(
            Pos2::new(
                inner.left() + (i % 3) as f32 * (width + gap),
                effect_top + (i / 3) as f32 * (m::EFFECT_HEIGHT + gap),
            ),
            Vec2::new(width, m::EFFECT_HEIGHT),
        );
        let selected = data
            .settings
            .lighting()
            .zones
            .iter()
            .filter(|z| targets.contains(&z.zone))
            .all(|z| z.effect == *effect);
        if scope(ui, r, id.with(("effect-scope", i)), |ui| {
            w::effect_tile(
                ui,
                Id::unique(("lighting-effect", d.id, text)),
                text,
                selected,
                width,
            )
        })
        .clicked()
        {
            actions.push(PageAction::Light(
                targets.clone(),
                LightingEdit::Effect(*effect),
            ))
        }
    }
    let fields = effect_fields(zone.effect);
    if fields.colour {
        hint(
            ui,
            id.with("colour-label"),
            Pos2::new(inner.left(), card.top() + p::LIGHTING_COLOUR_Y),
            "Colour",
        );
        for (i, colour) in theme::LIGHTING_SWATCHES.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(
                    inner.left() + i as f32 * (m::SWATCH_SIZE + gap),
                    card.top() + p::LIGHTING_COLOUR_Y + p::CONTROL_LABEL_GAP,
                ),
                Vec2::splat(m::SWATCH_SIZE),
            );
            let rgb = [colour.r(), colour.g(), colour.b()];
            if scope(ui, r, id.with(("swatch-scope", i)), |ui| {
                w::swatch(ui, id.with(("swatch", i)), *colour, rgb == zone.color)
            })
            .clicked()
            {
                actions.push(PageAction::Light(
                    targets.clone(),
                    LightingEdit::Colour(rgb),
                ))
            }
        }
        let source = (targets.clone(), zone.color);
        if state.hex_source.as_ref() != Some(&source) {
            state.hex = format!(
                "{:02X}{:02X}{:02X}",
                zone.color[0], zone.color[1], zone.color[2]
            );
            state.hex_source = Some(source)
        }
        let r = Rect::from_min_size(
            Pos2::new(inner.left(), card.top() + p::LIGHTING_HEX_Y),
            Vec2::new(p::HEX_WIDTH, theme::CONTROL_HEIGHT),
        );
        let response = scope(ui, r, id.with("hex-scope"), |ui| {
            w::hex_field(ui, id.with("hex-input"), &mut state.hex, p::HEX_WIDTH)
        });
        if response.changed()
            && let Some(rgb) = w::parse_hex_rgb(&state.hex)
        {
            actions.push(PageAction::Light(
                targets.clone(),
                LightingEdit::Colour(rgb),
            ))
        }
        if w::parse_hex_rgb(&state.hex).is_none() {
            hint(
                ui,
                id.with("hex-error"),
                Pos2::new(r.right() + gap, r.top()),
                "Six hex digits needed",
            )
        }
    }
    if zone.effect != Effect::Off {
        let r = Rect::from_min_size(
            Pos2::new(inner.left(), card.top() + p::LIGHTING_BRIGHTNESS_Y),
            Vec2::new(inner.width(), p::FIELD_STEP),
        );
        if let Some(value) = super::mouse::field_slider(
            ui,
            r,
            id.with("brightness"),
            "Brightness",
            u16::from(zone.brightness_pct),
            Range {
                min: 0,
                max: 100,
                step: 1,
            },
            "%",
            p::VALUE_WIDTH,
        ) {
            actions.push(PageAction::Light(
                targets.clone(),
                LightingEdit::Brightness(value as u8),
            ))
        }
    }
    if fields.period
        && let Some(range) = d.limits.period_ms
    {
        let r = Rect::from_min_size(
            Pos2::new(inner.left(), card.top() + p::LIGHTING_PERIOD_Y),
            Vec2::new(inner.width(), p::FIELD_STEP),
        );
        if let Some(value) = super::mouse::field_slider(
            ui,
            r,
            id.with("period"),
            "Period",
            zone.period_ms,
            range,
            "ms",
            p::VALUE_WIDTH,
        ) {
            actions.push(PageAction::Light(
                targets.clone(),
                LightingEdit::Period(value),
            ))
        }
    }
    let stage = Rect::from_min_size(
        Pos2::new(card.right() + theme::GAP, top),
        Vec2::new(
            rect.right() - card.right() - theme::GAP,
            m::DEVICE_STAGE_HEIGHT,
        ),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    art::paint(
        ui,
        id.with("art"),
        Rect::from_center_size(
            stage.center() - Vec2::new(s::ZERO, p::LIGHTING_ART_OFFSET),
            if d.kind == DeviceKind::Headset {
                theme::headset::ART_LIGHTING.into()
            } else {
                p::ART_LIGHTING.into()
            },
        ),
        d.kind,
        super::common::zone_colour(zone),
    );
    w::label_center(
        ui,
        id.with("preview-label"),
        stage.center() + Vec2::new(s::ZERO, p::ART_PREVIEW_Y),
        if d.connected {
            "LIVE PREVIEW · DEMONSTRATION BACKEND"
        } else {
            "SAVED SETTINGS · PREVIEW UNAVAILABLE"
        },
        FontRole::Caps,
        theme::FAINT,
    );
    actions
}
