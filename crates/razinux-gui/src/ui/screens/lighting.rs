//! Shared zone editor; previews are dispatched by the app controller.
use super::{common::*, mouse_edit::*};
use crate::ui::{
    art,
    theme::{self, FontRole, metrics as m, mouse as p, shell as s},
    widgets as w,
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{
    device::*,
    settings::*,
    workspace::{
        COBRA_PRO_DIMMING_LEVELS, ImportedMatProfile, SAVED_BRIGHTNESS_RANGE, SavedBrightness,
        SavedBrightnessSlider, SavedMatEffect, SavedMouseLighting,
    },
};
mod saved_effects;
pub(crate) use saved_effects::SavedEffectControls;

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
        let source = (targets.clone(), zone.color);
        if state.hex_source.as_ref() != Some(&source) {
            state.hex = rgb_hex(zone.color);
            state.hex_source = Some(source);
        }
        let top = Pos2::new(inner.left(), card.top() + p::LIGHTING_COLOUR_Y);
        if colour_field(ui, id, top, Some(zone.color), &mut state.hex)
            && let Some(rgb) = w::parse_hex_rgb(&state.hex)
        {
            actions.push(PageAction::Light(
                targets.clone(),
                LightingEdit::Colour(rgb),
            ));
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
    lighting_stage(
        ui,
        rect,
        card,
        id,
        d.kind,
        super::common::zone_colour(zone),
        if d.connected {
            "LIVE PREVIEW · DEMONSTRATION BACKEND"
        } else {
            "SAVED SETTINGS · PREVIEW UNAVAILABLE"
        },
    );
    actions
}

pub(crate) struct SavedLightingContext {
    pub preview_caption: &'static str,
    pub device_brightness: bool,
}

pub(crate) fn show_saved_mouse(
    ui: &mut Ui,
    content: Rect,
    id: Id,
    slider: SavedBrightnessSlider,
    values: &mut SavedMouseLighting,
    effects: &mut SavedEffectControls,
    context: SavedLightingContext,
) {
    let rect = body_rect(content);
    header(
        ui,
        rect,
        id,
        "Lighting",
        if context.device_brightness {
            "Application effects · Shared device defaults"
        } else {
            "Editing saved profile lighting."
        },
        false,
    );
    let card = Rect::from_min_size(
        Pos2::new(rect.left(), rect.top() + p::HEADER_HEIGHT),
        Vec2::new(p::LIGHTING_LEFT, m::DEVICE_STAGE_HEIGHT),
    );
    panel(ui, card);
    let inner = card.shrink(m::CARD_PADDING);
    let mut art_colour = theme::FAINT;
    if let Some(mut effect) = values.quick_effect {
        scope(ui, inner, id.with("effect-controls"), |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .id_salt(id.with("effects-scroll"))
                .show(ui, |ui| {
                    let width = ui.available_width();
                    effects.show(ui, id, &mut effect, values.effect_limits);
                    if let Some(brightness) = &mut values.brightness {
                        ui.add_space(theme::GAP);
                        let (bounds, _) = ui.allocate_exact_size(
                            Vec2::new(width, saved_brightness_height()),
                            egui::Sense::hover(),
                        );
                        saved_brightness_with_scope(
                            ui,
                            id,
                            bounds,
                            slider,
                            brightness,
                            context.device_brightness,
                        );
                    }
                });
        });
        values.quick_effect = Some(effect);
        if values.brightness.is_none_or(|value| value.enabled)
            && let Some([r, g, b]) = saved_effects::display_colour(effect)
        {
            art_colour = egui::Color32::from_rgb(r, g, b);
        }
    } else {
        saved_levels(ui, id, inner, slider, values);
    }
    lighting_stage(
        ui,
        rect,
        card,
        id,
        DeviceKind::Mouse,
        art_colour,
        context.preview_caption,
    );
}

pub(crate) fn show_saved_mat(
    ui: &mut Ui,
    content: Rect,
    id: Id,
    values: &mut ImportedMatProfile,
    effects: &mut SavedEffectControls,
) {
    let rect = body_rect(content);
    header(
        ui,
        rect,
        id,
        "Lighting",
        "Editing saved profile lighting.",
        false,
    );
    let card = Rect::from_min_size(
        Pos2::new(rect.left(), rect.top() + p::HEADER_HEIGHT),
        Vec2::new(p::LIGHTING_LEFT, m::DEVICE_STAGE_HEIGHT),
    );
    panel(ui, card);
    let limits = values.model.effect_limits();
    scope(
        ui,
        card.shrink(m::CARD_PADDING),
        id.with("effect-controls"),
        |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .id_salt(id.with("effects-scroll"))
                .show(ui, |ui| {
                    effects.show_mat(ui, id, &mut values.quick_effect, limits);
                    ui.add_space(theme::GAP);
                    let (bounds, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), saved_brightness_height()),
                        egui::Sense::hover(),
                    );
                    saved_brightness(
                        ui,
                        id,
                        bounds,
                        SavedBrightnessSlider::KeepSwitch,
                        &mut values.brightness,
                    );
                    ui.add_space(theme::GAP);
                    ui.add_enabled_ui(values.brightness.enabled, |ui| {
                        w::toggle(
                            ui,
                            id.with("mat-display-off"),
                            "Turn off lighting when display sleeps",
                            &mut values.switch_off.display_off,
                        );
                    });
                });
        },
    );
    let art_colour = match values.quick_effect {
        SavedMatEffect::Configured(effect) if values.brightness.enabled => {
            saved_effects::display_colour(effect)
                .map(|[r, g, b]| egui::Color32::from_rgb(r, g, b))
                .unwrap_or(theme::FAINT)
        }
        _ => theme::FAINT,
    };
    lighting_stage(
        ui,
        rect,
        card,
        id,
        DeviceKind::Mat,
        art_colour,
        "SAVED SETTINGS · PREVIEW UNAVAILABLE",
    );
}

pub(crate) fn saved_brightness_height() -> f32 {
    theme::CONTROL_HEIGHT + theme::GAP + p::FIELD_STEP
}

pub(crate) fn saved_brightness(
    ui: &mut Ui,
    id: Id,
    bounds: Rect,
    slider: SavedBrightnessSlider,
    brightness: &mut SavedBrightness,
) {
    saved_brightness_with_scope(ui, id, bounds, slider, brightness, false);
}

fn saved_brightness_with_scope(
    ui: &mut Ui,
    id: Id,
    bounds: Rect,
    slider: SavedBrightnessSlider,
    brightness: &mut SavedBrightness,
    device_brightness: bool,
) {
    let toggle = Rect::from_min_size(bounds.min, Vec2::new(bounds.width(), theme::CONTROL_HEIGHT));
    scope(ui, toggle, id.with("brightness-switch"), |ui| {
        w::toggle(
            ui,
            id.with("brightness-enabled"),
            if device_brightness {
                "Enable device brightness"
            } else {
                "Enable brightness"
            },
            &mut brightness.enabled,
        );
    });
    let field = Rect::from_min_max(
        bounds.min + Vec2::new(s::ZERO, theme::CONTROL_HEIGHT + theme::GAP),
        bounds.max,
    );
    if let Some(value) = super::mouse::field_slider(
        ui,
        field,
        id.with("brightness"),
        if device_brightness {
            "Device brightness"
        } else {
            "Brightness"
        },
        u16::from(brightness.percent),
        SAVED_BRIGHTNESS_RANGE,
        "%",
        p::VALUE_WIDTH,
    ) {
        slider.set_level(brightness, value as u8);
    }
}

fn saved_levels(
    ui: &mut Ui,
    id: Id,
    inner: Rect,
    slider: SavedBrightnessSlider,
    values: &mut SavedMouseLighting,
) {
    let mut y = inner.top();
    if let Some(brightness) = &mut values.brightness {
        let bounds = Rect::from_min_size(
            inner.min,
            Vec2::new(inner.width(), saved_brightness_height()),
        );
        saved_brightness(ui, id, bounds, slider, brightness);
        y += saved_brightness_height() + theme::GAP;
    }
    if let Some(dimming) = &mut values.smart_dimming {
        let bounds = Rect::from_min_size(
            Pos2::new(inner.left(), y),
            Vec2::new(inner.width(), theme::CONTROL_HEIGHT),
        );
        scope(ui, bounds, id.with("dimming-switch"), |ui| {
            w::toggle(
                ui,
                id.with("dimming-enabled"),
                "Smart dimming",
                &mut dimming.enabled,
            );
        });
        y += theme::CONTROL_HEIGHT + theme::GAP;
        hint(
            ui,
            id.with("dimming-label"),
            Pos2::new(inner.left(), y),
            "Dimming level",
        );
        let labels = COBRA_PRO_DIMMING_LEVELS.map(|level| format!("{level}%"));
        let choices: Vec<_> = COBRA_PRO_DIMMING_LEVELS
            .into_iter()
            .zip(labels.iter().map(String::as_str))
            .collect();
        let bounds = Rect::from_min_size(
            Pos2::new(inner.left(), y + p::CONTROL_LABEL_GAP),
            Vec2::new(inner.width(), theme::CONTROL_HEIGHT),
        );
        scope(ui, bounds, id.with("dimming-scope"), |ui| {
            w::segmented(ui, id.with("dimming"), &mut dimming.percent, &choices);
        });
    }
}

fn lighting_stage(
    ui: &mut Ui,
    rect: Rect,
    card: Rect,
    id: Id,
    kind: DeviceKind,
    colour: egui::Color32,
    preview: &str,
) {
    let stage = Rect::from_min_size(
        Pos2::new(card.right() + theme::GAP, card.top()),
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
            if kind == DeviceKind::Headset {
                theme::headset::ART_LIGHTING.into()
            } else {
                p::ART_LIGHTING.into()
            },
        ),
        kind,
        colour,
    );
    w::label_center(
        ui,
        id.with("preview-label"),
        stage.center() + Vec2::new(s::ZERO, p::ART_PREVIEW_Y),
        preview,
        FontRole::Caps,
        theme::FAINT,
    );
}

fn rgb_hex([red, green, blue]: Rgb) -> String {
    format!("{red:02X}{green:02X}{blue:02X}")
}

pub(super) fn colour_field(
    ui: &mut Ui,
    id: Id,
    top: Pos2,
    selected: Option<Rgb>,
    hex: &mut String,
) -> bool {
    labelled_colour_field(ui, id, top, "Colour", selected, hex)
}

fn labelled_colour_field(
    ui: &mut Ui,
    id: Id,
    top: Pos2,
    name: &str,
    selected: Option<Rgb>,
    hex: &mut String,
) -> bool {
    hint(ui, id.with("colour-label"), top, name);
    let gap = p::LIGHTING_EFFECT_GAP;
    let mut changed = false;
    for (i, colour) in theme::LIGHTING_SWATCHES.iter().enumerate() {
        let r = Rect::from_min_size(
            top + Vec2::new(i as f32 * (m::SWATCH_SIZE + gap), p::CONTROL_LABEL_GAP),
            Vec2::splat(m::SWATCH_SIZE),
        );
        let rgb = [colour.r(), colour.g(), colour.b()];
        if scope(ui, r, id.with(("swatch-scope", i)), |ui| {
            w::swatch(ui, id.with(("swatch", i)), *colour, selected == Some(rgb))
        })
        .clicked()
        {
            *hex = rgb_hex(rgb);
            changed = true;
        }
    }
    let r = Rect::from_min_size(
        top + Vec2::new(s::ZERO, p::LIGHTING_HEX_Y - p::LIGHTING_COLOUR_Y),
        Vec2::new(p::HEX_WIDTH, theme::CONTROL_HEIGHT),
    );
    let response = scope(ui, r, id.with("hex-scope"), |ui| {
        w::hex_field(ui, id.with("hex-input"), hex, p::HEX_WIDTH)
    });
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_label(format!("{name} hex"));
    });
    if !hex.is_empty() && w::parse_hex_rgb(hex).is_none() {
        hint(
            ui,
            id.with("hex-error"),
            Pos2::new(r.right() + gap, r.top()),
            "Six hex digits needed",
        );
    }
    changed || response.changed()
}
