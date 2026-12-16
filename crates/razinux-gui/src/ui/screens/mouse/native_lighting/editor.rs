use super::*;
#[cfg(feature = "naga-wired-brightness-trial")]
use razinux_core::ipc::LightingApplyDraft;
use razinux_core::ipc::{BrightnessDraft, BrightnessSelection};

pub(super) fn show(
    ui: &mut Ui,
    id: Id,
    card: Rect,
    inner: Rect,
    read: &mut LightingRead,
    connection: &UsbConnection,
) -> Rect {
    let handle = connection.handle;
    let table = Rect::from_min_max(
        Pos2::new(
            inner.left(),
            card.top() + p::LIGHTING_EFFECT_Y + p::CONTROL_LABEL_GAP,
        ),
        Pos2::new(
            inner.right(),
            card.top() + p::LIGHTING_BRIGHTNESS_Y - m::CARD_GAP,
        ),
    );
    let Some(Ok(observation)) = read.result(handle) else {
        return table;
    };
    let Some(mut region) = read.selected_zone(handle) else {
        return table;
    };
    #[cfg(feature = "naga-wired-brightness-trial")]
    let trial = connection.is_naga_wheel_lighting_trial_connection();
    #[cfg(not(feature = "naga-wired-brightness-trial"))]
    let trial = false;
    #[cfg(feature = "naga-wired-brightness-trial")]
    let range = if trial {
        BrightnessDraft::WIRED_WHEEL_TRIAL_RANGE
    } else {
        BrightnessDraft::LAB_RANGE
    };
    #[cfg(not(feature = "naga-wired-brightness-trial"))]
    let range = BrightnessDraft::LAB_RANGE;
    #[cfg(feature = "naga-wired-brightness-trial")]
    let restoring = trial && LightingApplyDraft::wired_wheel_trial_restore(observation).is_some();
    #[cfg(not(feature = "naga-wired-brightness-trial"))]
    let restoring = false;
    let zones: Vec<_> = observation
        .samples
        .iter()
        .filter(|sample| !trial || sample.region.id == std::num::NonZeroU8::MIN)
        .map(|sample| {
            (
                BrightnessSelection::Zone(sample.region.id),
                zone_name(sample),
            )
        })
        .collect();
    let mut choices: Vec<_> = zones
        .iter()
        .map(|(zone, label)| (*zone, label.as_str()))
        .collect();
    if connection.is_naga_lighting_lab_connection() && zones.len() > 1 {
        choices.insert(0, (BrightnessSelection::AllZones, "All zones"));
    }
    hint(ui, id.with("zone-label"), inner.min, "Zone");
    let selector = Rect::from_min_size(
        inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
        Vec2::new(inner.width(), theme::CONTROL_HEIGHT),
    );
    let enabled = !read.pending() && !restoring;
    scope(ui, selector, id.with("zone-scope"), |ui| {
        ui.add_enabled_ui(enabled && read.draft_value(handle).is_none(), |ui| {
            egui::ScrollArea::horizontal()
                .id_salt(id.with("zone-scroll"))
                .show(ui, |ui| {
                    w::segmented(ui, id.with("zone"), &mut region, &choices)
                });
        });
    });
    let Some(stored) = observation
        .samples
        .iter()
        .find(|sample| region.includes(sample.region.id))
    else {
        return table;
    };
    let raw = stored.raw;
    read.select_zone(handle, region);
    let value = read
        .draft_value(handle)
        .unwrap_or_else(|| brightness_percent(raw));
    let field = Rect::from_min_size(
        Pos2::new(inner.left(), card.top() + p::LIGHTING_BRIGHTNESS_Y),
        Vec2::new(inner.width(), p::FIELD_STEP),
    );
    if let Some(value) = ui
        .add_enabled_ui(enabled, |ui| {
            super::super::field_slider(
                ui,
                field,
                id.with(("edit-brightness", region)),
                "Brightness",
                u16::from(value),
                range,
                "%",
                p::VALUE_WIDTH,
            )
        })
        .inner
        && let Ok(percent) = u8::try_from(value)
    {
        read.set_brightness(handle, region, percent);
    }
    table
}
