use super::*;
use razinux_core::workspace::{
    SavedKeyRapidTriggerEdit, SavedKeyboardLayer, SavedRapidTriggerSetting,
};

pub(super) fn show(
    ui: &mut Ui,
    bounds: Rect,
    id: Id,
    input: Option<&str>,
    layer: SavedKeyboardLayer,
    analog: &SavedAnalogOptions,
    interactive: bool,
) -> Option<PageAction> {
    let current =
        input.and_then(|input| SavedKeyRapidTriggerEdit::settings(&analog.keys, input, layer));
    let can_edit =
        input.is_some_and(|input| SavedKeyRapidTriggerEdit::can_edit(&analog.keys, input, layer));
    let width = (bounds.width() - m::CARD_GAP) / 2.;
    let left = bounds.left();
    let right = left + width + m::CARD_GAP;
    let switches = bounds.top() + k::KEY_TYPE_CONTROL_Y;
    let mut enabled = current.is_some();
    let mut separate = current.is_some_and(|setting| setting.separate_release == Some(true));
    let mut change = None;
    for (x, caption, value, allowed, setting) in [
        (
            left,
            "Rapid Trigger",
            &mut enabled,
            true,
            SavedRapidTriggerSetting::Enabled as fn(bool) -> _,
        ),
        (
            right,
            "Separate release",
            &mut separate,
            current.is_some(),
            SavedRapidTriggerSetting::SeparateRelease,
        ),
    ] {
        let field = Rect::from_min_size(
            Pos2::new(x, switches),
            Vec2::new(width, theme::CONTROL_HEIGHT),
        );
        let changed = scope(ui, field, id.with(caption), |ui| {
            ui.add_enabled_ui(interactive && can_edit && allowed, |ui| {
                w::toggle(ui, id.with((caption, "switch")), caption, value)
            })
            .inner
            .changed()
        });
        if changed {
            change = Some(setting(*value));
        }
    }
    let default = f64::from(*SavedKeyRapidTriggerEdit::SENSITIVITY_TENTHS.end());
    let press = current
        .and_then(|setting| setting.make_sensitivity.as_f64())
        .unwrap_or(default);
    let release = current
        .and_then(|setting| setting.break_sensitivity.as_f64())
        .unwrap_or(default);
    for (x, caption, value, allowed, setting) in [
        (
            left,
            "Press sensitivity",
            press,
            enabled,
            SavedRapidTriggerSetting::Press as fn(u8) -> _,
        ),
        (
            right,
            "Release sensitivity",
            release,
            enabled && separate,
            SavedRapidTriggerSetting::Release,
        ),
    ] {
        hint(
            ui,
            id.with((caption, "label")),
            Pos2::new(x, bounds.top() + k::KEY_ASSIGN_Y),
            caption,
        );
        let field = Rect::from_min_size(
            Pos2::new(x, bounds.top() + k::KEY_ASSIGN_CONTROL_Y),
            Vec2::new(width, theme::CONTROL_HEIGHT),
        );
        let mut selected = value;
        let mut points = SavedKeyRapidTriggerEdit::SENSITIVITY_TENTHS
            .map(f64::from)
            .collect::<Vec<_>>();
        if !points.contains(&value) {
            points.push(value);
            points.sort_by(f64::total_cmp);
        }
        let titles = points
            .iter()
            .map(|&tenths| {
                if tenths.fract() == 0. {
                    format!("{:.1} mm", tenths / 10.)
                } else {
                    format!("{} mm", tenths / 10.)
                }
            })
            .collect::<Vec<_>>();
        let choices = points
            .into_iter()
            .zip(titles.iter().map(String::as_str))
            .collect::<Vec<_>>();
        let changed = scope(ui, field, id.with(caption), |ui| {
            ui.add_enabled_ui(interactive && can_edit && allowed, |ui| {
                w::dropdown(
                    ui,
                    id.with((caption, "value")),
                    caption,
                    &mut selected,
                    &choices,
                    width,
                )
            })
            .inner
            .changed()
        });
        if changed {
            change = Some(setting(selected as u8));
        }
    }
    if !can_edit {
        hint(
            ui,
            id.with("rapid-trigger-unavailable"),
            bounds.min
                + Vec2::new(
                    s::ZERO,
                    k::KEY_ASSIGN_CONTROL_Y + theme::CONTROL_HEIGHT + m::CARD_GAP,
                ),
            "Rapid Trigger is unavailable for this key assignment.",
        );
    }
    change
        .and_then(|change| SavedKeyRapidTriggerEdit::new(&analog.keys, input?, layer, change))
        .map(PageAction::SavedKeyRapidTrigger)
}
