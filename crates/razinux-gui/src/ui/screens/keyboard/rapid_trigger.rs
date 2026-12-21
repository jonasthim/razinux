use super::*;
use razinux_core::workspace::{
    SavedKeyRapidTriggerEdit, SavedKeyboardLayer, SavedRapidTriggerSetting,
    SavedRapidTriggerSyncEdit,
};

pub(super) fn show(
    ui: &mut Ui,
    bounds: Rect,
    id: Id,
    input: Option<&str>,
    state: &PageState,
    analog: &SavedAnalogOptions,
    interactive: bool,
) -> Option<PageAction> {
    let layer = if state.layer == 0 {
        SavedKeyboardLayer::Base
    } else {
        SavedKeyboardLayer::Second
    };
    let current =
        input.and_then(|input| SavedKeyRapidTriggerEdit::settings(&analog.keys, input, layer));
    let can_edit = input.is_some_and(|input| {
        SavedKeyRapidTriggerEdit::can_edit_for(analog.family, &analog.keys, input, layer)
    });
    let width = (bounds.width() - m::CARD_GAP) / 2.;
    let left = bounds.left();
    let right = left + width + m::CARD_GAP;
    let switches = bounds.top() + theme::CONTROL_HEIGHT + m::CARD_GAP;
    let sensitivity_labels = switches + theme::CONTROL_HEIGHT + theme::GAP / 2.;
    let sensitivity_fields = sensitivity_labels + k::KEY_ASSIGN_CONTROL_Y - k::KEY_ASSIGN_Y;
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
    let default = f64::from(SavedKeyRapidTriggerEdit::default_sensitivity(analog.family));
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
            Pos2::new(x, sensitivity_labels),
            caption,
        );
        let field = Rect::from_min_size(
            Pos2::new(x, sensitivity_fields),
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
    let footer = sensitivity_fields + theme::CONTROL_HEIGHT + m::CARD_GAP;
    let selected_count = state.rapid_trigger_targets.len() + 1;
    if !can_edit {
        hint(
            ui,
            id.with("rapid-trigger-unavailable"),
            Pos2::new(left, footer),
            "Rapid Trigger is unavailable for this key assignment.",
        );
        return None;
    }

    let mut button_x = left;
    for (selected, caption) in [(true, "Sync selected"), (false, "Sync all")] {
        let button_width = w::button_width(ui, caption);
        let rect = Rect::from_min_size(
            Pos2::new(button_x, footer),
            Vec2::new(button_width, theme::CONTROL_HEIGHT),
        );
        button_x += button_width + m::CARD_GAP;
        let response = w::button(
            ui,
            id.with(caption),
            rect,
            caption,
            w::ButtonKind::Normal,
            interactive && current.is_some(),
        );
        let response = if selected {
            response
        } else {
            response.on_hover_text("Sync eligible keys in the saved US layout")
        };
        if response.clicked() {
            let source = input?;
            let sync = if selected {
                let targets = state.rapid_trigger_targets.iter().filter_map(|code| {
                    code.parse::<u8>()
                        .ok()
                        .and_then(razinux_core::synapse4::saved_keyboard_name)
                });
                SavedRapidTriggerSyncEdit::selected_for(
                    analog.family,
                    &analog.keys,
                    source,
                    layer,
                    std::iter::once(source).chain(targets),
                )
            } else {
                SavedRapidTriggerSyncEdit::all_us_layout_for(
                    analog.family,
                    &analog.keys,
                    source,
                    layer,
                )
            };
            return sync.map(PageAction::SavedRapidTriggerSync);
        }
    }
    hint(
        ui,
        id.with("rapid-trigger-sync-status"),
        Pos2::new(button_x, footer + m::CARD_GAP / 2.),
        &format!("{selected_count} selected · Ctrl+click for targets"),
    );
    change
        .and_then(|change| {
            SavedKeyRapidTriggerEdit::new_for(analog.family, &analog.keys, input?, layer, change)
        })
        .map(PageAction::SavedKeyRapidTrigger)
}
