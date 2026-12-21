use super::*;
use crate::{native_lighting::LightingRead, ui::screens::home::HomeAction};
use razinux_core::{
    inventory::{InventoryPhase, UsbConnection},
    ipc::{BrightnessSample, brightness_percent, naga_effect_label},
};
#[cfg(feature = "naga-lighting-editor")]
mod editor;

pub(crate) fn show(
    ui: &mut Ui,
    content: Rect,
    connection: Option<&UsbConnection>,
    phase: Option<InventoryPhase>,
    read: &mut LightingRead,
    can_read: bool,
) -> Option<HomeAction> {
    let rect = body_rect(content);
    let Some(connection) = connection else {
        return super::native_performance::unavailable(ui, rect, phase);
    };
    let id = Id::unique(("native-lighting", connection.handle));
    let effects_supported = connection.supports_naga_effect_read();
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    let wheel_trial = can_read && connection.is_naga_wheel_lighting_trial_connection();
    #[cfg(not(feature = "naga-wired-wheel-lighting-trial"))]
    let wheel_trial = false;
    #[cfg(feature = "naga-wired-brightness-trial")]
    let brightness_trial = connection.is_naga_wheel_lighting_trial_connection();
    #[cfg(not(feature = "naga-wired-brightness-trial"))]
    let brightness_trial = false;
    #[cfg(feature = "naga-wired-brightness-trial")]
    let editing = read.editing_enabled(connection.handle)
        && (!brightness_trial
            || can_read && {
                use razinux_core::ipc::{
                    BrightnessDraft, LightingApplyDraft, wheel_lighting_trial::WheelTrialEffect,
                };
                read.result(connection.handle).is_some_and(|result| {
                    result.is_ok_and(|observation| {
                        LightingApplyDraft::wired_wheel_trial_restore(observation).is_some()
                            || (BrightnessDraft::wired_wheel_trial_edit(observation).is_some()
                                && !read.wheel_trial.has_draft()
                                && read.wheel_trial.selected()
                                    == Some(WheelTrialEffect::Static([0x24, 0x68, 0xac])))
                    })
                })
            });
    #[cfg(all(
        feature = "naga-lighting-editor",
        not(feature = "naga-wired-brightness-trial")
    ))]
    let editing = read.editing_enabled(connection.handle);
    #[cfg(not(feature = "naga-lighting-editor"))]
    let editing = false;
    #[cfg(feature = "naga-lighting-editor")]
    let preview = can_read
        && connection.is_naga_lighting_lab_connection()
        && read.preview_enabled(connection.handle);
    #[cfg(not(feature = "naga-lighting-editor"))]
    let preview = false;
    header(
        ui,
        rect,
        id,
        "Lighting",
        if preview && editing {
            "Edit stored brightness for onboard slot 1. Static preview covers all zones."
        } else if preview {
            "Static preview covers all zones."
        } else if editing {
            "Edit stored brightness for onboard slot 1."
        } else {
            "Read stored brightness from onboard slot 1."
        },
        false,
    );
    let caption = if read.reading() {
        "Reading…"
    } else {
        "Refresh brightness"
    };
    let size = Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT);
    let button = Rect::from_min_size(
        Pos2::new(rect.right() - size.x, rect.top() + m::CARD_PADDING),
        size,
    );
    let clicked = w::button(
        ui,
        id.with("read"),
        button,
        caption,
        w::ButtonKind::Normal,
        can_read && !read.pending(),
    )
    .clicked();

    let top = rect.top() + p::HEADER_HEIGHT;
    let card = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(p::LIGHTING_LEFT, m::DEVICE_STAGE_HEIGHT),
    );
    panel(ui, card);
    let inner = card.shrink(m::CARD_PADDING);
    let footer = Pos2::new(inner.left(), inner.bottom() - m::KEY_VALUE_HEIGHT);
    let list = Rect::from_min_max(
        inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
        Pos2::new(inner.right(), footer.y - m::CARD_GAP),
    );
    #[cfg(feature = "naga-lighting-editor")]
    let list = if editing {
        editor::show(ui, id, card, inner, read, connection)
    } else {
        list
    };
    let list = if preview {
        Rect::from_min_max(
            list.min,
            Pos2::new(
                list.right(),
                card.top() + p::LIGHTING_COLOUR_Y - m::CARD_GAP,
            ),
        )
    } else {
        list
    };
    let heading = if editing {
        Pos2::new(list.left(), list.top() - p::CONTROL_LABEL_GAP)
    } else {
        inner.min
    };
    label(
        ui,
        id.with("brightness"),
        heading,
        if editing {
            "Stored brightness"
        } else {
            "Brightness"
        },
        FontRole::SectionHeading,
    );
    let effect_action = scope(ui, list, id.with("regions"), |ui| {
        // Keep the scrollbar clear of the right-aligned values.
        ui.spacing_mut().scroll.floating = false;
        egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .show(ui, |ui| {
                match read.result(connection.handle) {
                    Some(Ok(observation)) if observation.samples.is_empty() => {
                        w::hint(ui, "No lighting zones reported");
                    }
                    Some(Ok(observation)) => {
                        for sample in &observation.samples {
                            w::key_value(
                                ui,
                                &zone_name(sample),
                                &format!("{} %", brightness_percent(sample.raw)),
                            );
                        }
                    }
                    Some(Err(error)) => w::hint(
                        ui,
                        &format!(
                            "Could not read brightness. {}",
                            crate::ui::screens::home::native::escaped(error)
                        ),
                    ),
                    None if !read.reading() => w::hint(ui, "No reading yet"),
                    None => (),
                }
                #[cfg(feature = "naga-wired-brightness-trial")]
                let wheel_locked = brightness_trial
                    && read
                        .dock(
                            connection.handle,
                            razinux_core::ipc::BrightnessTarget::NagaProWheelTrial,
                        )
                        .is_some();
                #[cfg(not(feature = "naga-wired-brightness-trial"))]
                let wheel_locked = false;
                #[cfg(feature = "naga-wired-wheel-lighting-trial")]
                if wheel_trial
                    && ui
                        .add_enabled_ui(!wheel_locked, |ui| show_wheel_trial(ui, id, read))
                        .inner
                {
                    return Some(HomeAction::ReadWheelEffect(connection.handle));
                }
                #[cfg(not(feature = "naga-wired-wheel-lighting-trial"))]
                let _ = wheel_locked;
                if brightness_trial && !editing {
                    w::hint(
                        ui,
                        "Apply Static blue, then read the wheel effect and brightness.",
                    );
                }
                (effects_supported && show_effects(ui, id, connection, read, can_read))
                    .then_some(HomeAction::ReadEffects(connection.handle))
            })
            .inner
    });
    #[cfg(feature = "naga-lighting-editor")]
    if preview {
        let selected = read.preview_colour();
        let enabled = !read.applying() && !read.effects_reading();
        let changed = read.preview_hex(connection.handle).is_some_and(|hex| {
            let top = Pos2::new(inner.left(), card.top() + p::LIGHTING_COLOUR_Y);
            ui.add_enabled_ui(enabled, |ui| {
                super::super::lighting::colour_field(
                    ui,
                    id.with("preview-colour"),
                    top,
                    selected,
                    hex,
                )
            })
            .inner
        });
        if changed {
            read.queue_preview(connection.handle);
        }
    }
    if !wheel_trial {
        paragraph(
            ui,
            id.with("unmapped"),
            Rect::from_min_max(footer, inner.max),
            if !editing && !preview {
                "On-device lighting changes are unavailable in this build."
            } else if effects_supported && !editing {
                "Stored effects and brightness are read-only."
            } else if effects_supported {
                "Effect editing · Not mapped yet"
            } else if preview {
                "Stored effects · Not mapped yet"
            } else {
                "Effects · Not mapped yet"
            },
        );
    }

    let stage = Rect::from_min_max(
        Pos2::new(card.right() + theme::GAP, top),
        Pos2::new(rect.right(), card.bottom()),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    let colour = theme::MUTED;
    #[cfg(feature = "naga-lighting-editor")]
    let colour = read
        .preview_colour()
        .map_or(colour, |[r, g, b]| egui::Color32::from_rgb(r, g, b));
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    let wheel_colour = wheel_trial
        .then(|| {
            read.wheel_trial
                .selected()
                .and_then(|effect| effect.colour())
        })
        .flatten()
        .map(|[r, g, b]| egui::Color32::from_rgb(r, g, b));
    #[cfg(not(feature = "naga-wired-wheel-lighting-trial"))]
    let wheel_colour = None;
    let centre = if preview {
        stage.center() - Vec2::new(s::ZERO, p::LIGHTING_ART_OFFSET)
    } else {
        stage.center()
    };
    scope(ui, stage, id.with("stage"), |ui| {
        let art_bounds = Rect::from_center_size(centre, p::ART_LIGHTING.into());
        if let Some(wheel) = wheel_colour {
            art::paint_mouse_wheel(ui, id.with("art"), art_bounds, colour, wheel);
        } else {
            art::paint(ui, id.with("art"), art_bounds, DeviceKind::Mouse, colour);
        }
    });
    #[cfg(feature = "naga-lighting-editor")]
    if preview {
        w::label_center(
            ui,
            id.with("preview-label"),
            stage.center() + Vec2::new(s::ZERO, p::ART_PREVIEW_Y),
            read.preview_caption(),
            FontRole::Caps,
            theme::FAINT,
        );
    }
    if clicked {
        Some(HomeAction::ReadLighting(connection.handle))
    } else {
        effect_action
    }
}

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
fn show_wheel_trial(ui: &mut Ui, id: Id, read: &mut LightingRead) -> bool {
    ui.add_space(m::CARD_GAP);
    w::key_value(ui, "Zone", "Wheel");
    let caption = "Refresh wheel effect";
    let size = Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT);
    let (button, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let enabled = !read.pending();
    let clicked = w::button(
        ui,
        id.with("read-wheel"),
        button,
        caption,
        w::ButtonKind::Normal,
        enabled,
    )
    .clicked();
    if let Some(mut draft) = read.wheel_trial.controls() {
        let changed = ui
            .add_enabled_ui(enabled, |ui| {
                w::hint(ui, "Effect");
                let choices = [(true, "Static"), (false, "Off")];
                let effect_changed = w::segmented(
                    ui,
                    id.with("wheel-effect"),
                    &mut draft.static_enabled,
                    &choices,
                )
                .changed();
                if !draft.static_enabled {
                    return effect_changed;
                }
                ui.add_space(m::CARD_GAP);
                let height = p::LIGHTING_HEX_Y - p::LIGHTING_COLOUR_Y + theme::CONTROL_HEIGHT;
                let (bounds, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), height),
                    egui::Sense::hover(),
                );
                let selected = w::parse_hex_rgb(&draft.hex);
                let colour_changed = super::super::lighting::colour_field(
                    ui,
                    id.with("wheel-colour"),
                    bounds.min,
                    selected,
                    &mut draft.hex,
                );
                effect_changed || colour_changed
            })
            .inner;
        if changed {
            read.wheel_trial.select(draft);
        }
    }
    if let Some(status) = read.wheel_trial.status() {
        w::hint(ui, status);
    }
    clicked
}

fn show_effects(
    ui: &mut Ui,
    id: Id,
    connection: &UsbConnection,
    read: &LightingRead,
    can_read: bool,
) -> bool {
    ui.add_space(m::CARD_GAP);
    w::section_heading(ui, "Reported effects");
    let caption = if read.effects_reading() {
        "Reading…"
    } else {
        "Refresh effects"
    };
    let size = Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT);
    let (button, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let clicked = w::button(
        ui,
        id.with("read-effects"),
        button,
        caption,
        w::ButtonKind::Normal,
        can_read && !read.pending(),
    )
    .clicked();
    match read.effect_result(connection.handle) {
        Some(Ok(observation)) if observation.samples.is_empty() => {
            w::hint(ui, "No lighting zones reported");
        }
        Some(Ok(observation)) => {
            w::hint(ui, "Each row shows the returned profile.");
            for sample in &observation.samples {
                ui.add_space(m::CARD_GAP);
                let region = sample
                    .region
                    .label()
                    .map_or_else(|| format!("Zone {}", sample.region.id), str::to_owned);
                w::section_heading(ui, &region);
                for (selector, report) in [&sample.selector_zero, &sample.selector_one]
                    .into_iter()
                    .enumerate()
                {
                    let name = naga_effect_label(report.effect_id)
                        .map_or_else(|| format!("Effect {}", report.effect_id), str::to_owned);
                    w::key_value(
                        ui,
                        &format!("Selector {selector}"),
                        &format!("{name} · Profile {}", report.returned_profile),
                    );
                }
                let names = sample
                    .available_ids
                    .iter()
                    .map(|&effect| {
                        naga_effect_label(effect)
                            .map_or_else(|| format!("Effect {effect}"), str::to_owned)
                    })
                    .collect::<Vec<_>>();
                if !names.is_empty() {
                    w::hint(ui, &format!("Reported effects · {}", names.join(", ")));
                }
            }
        }
        Some(Err(error)) => w::hint(
            ui,
            &format!(
                "Could not read effects. {}",
                crate::ui::screens::home::native::escaped(error)
            ),
        ),
        None => (),
    }
    clicked
}

fn zone_name(sample: &BrightnessSample) -> String {
    sample
        .region
        .label()
        .map_or_else(|| format!("Zone {}", sample.region.id), str::to_owned)
}
