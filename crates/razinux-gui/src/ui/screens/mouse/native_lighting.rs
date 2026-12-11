use super::*;
use crate::{native_lighting::LightingRead, ui::screens::home::HomeAction};
use razinux_core::{
    inventory::{InventoryPhase, UsbConnection},
    ipc::{BrightnessSample, brightness_percent},
};
#[cfg(feature = "naga-lighting-write-lab")]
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
    #[cfg(feature = "naga-lighting-write-lab")]
    let editing = read.editing_enabled(connection.handle);
    #[cfg(not(feature = "naga-lighting-write-lab"))]
    let editing = false;
    #[cfg(feature = "naga-lighting-write-lab")]
    let preview = can_read
        && connection.is_naga_lighting_lab_connection()
        && read.preview_enabled(connection.handle);
    #[cfg(not(feature = "naga-lighting-write-lab"))]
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
        "Read brightness"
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
        w::ButtonKind::Primary,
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
    #[cfg(feature = "naga-lighting-write-lab")]
    let list = if editing {
        editor::show(ui, id, card, inner, read, connection.handle)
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
    match read.result(connection.handle) {
        Some(Ok(observation)) if observation.samples.is_empty() => {
            hint(ui, id.with("empty"), list.min, "No lighting zones reported")
        }
        Some(Ok(observation)) => scope(ui, list, id.with("regions"), |ui| {
            egui::ScrollArea::vertical()
                .id_salt(id.with("scroll"))
                .show(ui, |ui| {
                    for sample in &observation.samples {
                        w::key_value(
                            ui,
                            &zone_name(sample),
                            &format!("{} %", brightness_percent(sample.raw)),
                        );
                    }
                });
        }),
        Some(Err(error)) => paragraph(
            ui,
            id.with("error"),
            list,
            &format!(
                "Could not read brightness. {}",
                crate::ui::screens::home::native::escaped(error)
            ),
        ),
        None if !read.pending() => hint(ui, id.with("unread"), list.min, "No reading yet"),
        None => (),
    }
    #[cfg(feature = "naga-lighting-write-lab")]
    if preview {
        let selected = read.preview_colour();
        let enabled = !read.applying();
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
    paragraph(
        ui,
        id.with("unmapped"),
        Rect::from_min_max(footer, inner.max),
        if preview {
            "Stored effects · Not mapped yet"
        } else if editing {
            "Effects · Not mapped yet"
        } else {
            "Effects and brightness editing · Not mapped yet"
        },
    );

    let stage = Rect::from_min_max(
        Pos2::new(card.right() + theme::GAP, top),
        Pos2::new(rect.right(), card.bottom()),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    let colour = theme::MUTED;
    #[cfg(feature = "naga-lighting-write-lab")]
    let colour = read
        .preview_colour()
        .map_or(colour, |[r, g, b]| egui::Color32::from_rgb(r, g, b));
    let centre = if preview {
        stage.center() - Vec2::new(s::ZERO, p::LIGHTING_ART_OFFSET)
    } else {
        stage.center()
    };
    scope(ui, stage, id.with("stage"), |ui| {
        let _ = art::paint(
            ui,
            id.with("art"),
            Rect::from_center_size(centre, p::ART_LIGHTING.into()),
            DeviceKind::Mouse,
            colour,
        );
    });
    #[cfg(feature = "naga-lighting-write-lab")]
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
    clicked.then_some(HomeAction::ReadLighting(connection.handle))
}

fn zone_name(sample: &BrightnessSample) -> String {
    sample
        .region
        .label()
        .map_or_else(|| format!("Zone {}", sample.region.id), str::to_owned)
}
