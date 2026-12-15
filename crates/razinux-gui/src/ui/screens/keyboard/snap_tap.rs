use super::*;
use razinux_core::{
    device::KeyDefinition,
    synapse4::saved_keyboard_name,
    workspace::{SavedSnapTap, SavedSnapTapMode, SavedSnapTapSetting},
};

pub(super) fn show(
    ui: &mut Ui,
    bounds: Rect,
    id: Id,
    saved: Option<&SavedSnapTap>,
    layout: &[KeyDefinition],
    interactive: bool,
) -> Option<PageAction> {
    let default;
    let pair = match saved {
        Some(pair) => pair,
        None => {
            default = SavedSnapTap::default();
            &default
        }
    };
    let width = (bounds.width() - m::CARD_GAP) / 2.;
    let switch = Rect::from_min_size(
        bounds.min + Vec2::new(s::ZERO, k::KEY_TYPE_CONTROL_Y),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    let mut enabled = pair.enabled;
    let toggled = scope(ui, switch, id.with("snap-tap-switch"), |ui| {
        ui.add_enabled_ui(interactive, |ui| {
            w::toggle(
                ui,
                id.with("snap-tap-enabled"),
                "Enable key priority",
                &mut enabled,
            )
        })
        .inner
        .changed()
    });
    let mut edit = toggled.then_some(SavedSnapTapSetting::Enabled(enabled));
    let mut keys = layout
        .iter()
        .filter_map(|key| {
            let input = key.code.parse::<u8>().ok().and_then(saved_keyboard_name)?;
            SavedSnapTap::can_choose(input).then_some((input, key.name.as_str()))
        })
        .collect::<Vec<_>>();
    keys.sort_by_key(|(_, name)| {
        (
            !name.as_bytes().iter().all(u8::is_ascii_uppercase) || name.len() != 1,
            *name,
        )
    });
    for (x, label, value, other, setting) in [
        (
            bounds.left(),
            "First key",
            pair.first_key.as_str(),
            pair.second_key.as_str(),
            SavedSnapTapSetting::FirstKey as fn(String) -> _,
        ),
        (
            bounds.left() + width + m::CARD_GAP,
            "Second key",
            pair.second_key.as_str(),
            pair.first_key.as_str(),
            SavedSnapTapSetting::SecondKey,
        ),
    ] {
        hint(
            ui,
            id.with((label, "caption")),
            Pos2::new(x, bounds.top() + k::KEY_ASSIGN_Y),
            label,
        );
        let mut choices = keys
            .iter()
            .copied()
            .filter(|(key, _)| *key != other)
            .collect::<Vec<_>>();
        if !choices.iter().any(|(key, _)| *key == value) {
            choices.insert(0, (value, value));
        }
        let field = Rect::from_min_size(
            Pos2::new(x, bounds.top() + k::KEY_ASSIGN_CONTROL_Y),
            Vec2::new(width, theme::CONTROL_HEIGHT),
        );
        let mut selected = value;
        let changed = scope(ui, field, id.with(label), |ui| {
            ui.add_enabled_ui(interactive && enabled, |ui| {
                w::dropdown(
                    ui,
                    id.with((label, "key")),
                    label,
                    &mut selected,
                    &choices,
                    width,
                )
            })
            .inner
            .changed()
        });
        if changed {
            edit = Some(setting(selected.to_owned()));
        }
    }
    if pair.mode == Some(SavedSnapTapMode::LastInput) {
        hint(
            ui,
            id.with("snap-tap-priority"),
            Pos2::new(
                bounds.left(),
                bounds.top() + k::KEY_ASSIGN_CONTROL_Y + theme::CONTROL_HEIGHT + m::CARD_GAP,
            ),
            "Priority · Last input wins",
        );
    }
    edit.map(PageAction::SavedSnapTap)
}
