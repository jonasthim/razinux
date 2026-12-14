use eframe::egui::{self, Event, Id, Key, Modifiers, RawInput};
use razinux_core::device::Range;
use razinux_gui::ui::{theme, widgets::*};
#[test]
fn pointer_values_are_clamped_and_quantised_to_the_advertised_minimum_and_step() {
    let range = Range {
        min: 125,
        max: 1125,
        step: 250,
    };
    for (input, expected) in [
        (-900, 125),
        (125, 125),
        (249, 125),
        (251, 375),
        (625, 625),
        (4000, 1125),
    ] {
        assert_eq!(quantise(range, input), Some(expected));
    }
    assert_eq!(
        quantise(
            Range {
                min: 200,
                max: 1000,
                step: 300
            },
            1000
        ),
        Some(800)
    );
    assert_eq!(value_at_fraction(range, 0.5), Some(625));
    assert_eq!(value_at_fraction(range, 0.12), Some(125));
    assert_eq!(value_at_fraction(range, 0.13), Some(375));
    assert_eq!(value_at_fraction(range, f32::NAN), None);
    assert_eq!(
        quantise(
            Range {
                min: 200,
                max: 100,
                step: 1
            },
            150
        ),
        None
    );
    assert_eq!(
        quantise(
            Range {
                min: 0,
                max: 100,
                step: 0
            },
            50
        ),
        None
    );
}
#[test]
fn hex_input_accepts_six_rgb_digits_and_rejects_partial_or_alpha_values() {
    assert_eq!(parse_hex_rgb(" #a594ff "), Some([165, 148, 255]));
    assert_eq!(parse_hex_rgb("5CE1E6"), Some([92, 225, 230]));
    for input in [
        "", "FFF", "A594FF00", "GGGGGG", "A594F", "##A594FF", "Ａ594FF",
    ] {
        assert_eq!(parse_hex_rgb(input), None);
    }
}
fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}
fn input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            theme::WINDOW_SIZE.into(),
        )),
        events,
        ..Default::default()
    }
}
#[test]
fn keyboard_toggle_changes_the_value_and_exposes_a_named_switch() {
    let ctx = egui::Context::default();
    theme::install(&ctx, theme::Accent::Lavender);
    ctx.enable_accesskit();
    let id = Id::unique("toggle-test");
    let mut value = false;
    let mut output = ctx.run_ui(input(vec![]), |ui| {
        toggle(ui, id, "Separate X and Y", &mut value);
        ui.ctx().memory_mut(|m| m.request_focus(id));
    });
    output.textures_delta.clear();
    let mut changed = false;
    let mut output = ctx.run_ui(input(vec![key(Key::Enter)]), |ui| {
        changed = toggle(ui, id, "Separate X and Y", &mut value).changed();
    });
    output.textures_delta.clear();
    assert!(value && changed);
    let tree = output.platform_output.accesskit_update.as_ref().unwrap();
    let node = &tree
        .nodes
        .iter()
        .find(|(node_id, _)| *node_id == id.accesskit_id())
        .unwrap()
        .1;
    assert_eq!(node.role(), egui::Role::Switch);
    assert_eq!(node.label(), Some("Separate X and Y"));
}
#[test]
fn keyboard_slider_respects_the_advertised_step_and_home_end_boundaries() {
    let ctx = egui::Context::default();
    theme::install(&ctx, theme::Accent::Lavender);
    ctx.enable_accesskit();
    let id = Id::unique("slider-test");
    let range = Range {
        min: 125,
        max: 1125,
        step: 250,
    };
    let mut value = 125;
    let mut output = ctx.run_ui(input(vec![]), |ui| {
        slider(ui, id, "Polling rate", &mut value, range, 300.);
        ui.ctx().memory_mut(|m| m.request_focus(id));
    });
    output.textures_delta.clear();
    for (pressed, expected, changed) in [
        (Key::ArrowRight, 375, true),
        (Key::End, 1125, true),
        (Key::ArrowRight, 1125, false),
        (Key::Home, 125, true),
        (Key::ArrowLeft, 125, false),
    ] {
        let mut actual_changed = false;
        let mut output = ctx.run_ui(input(vec![key(pressed)]), |ui| {
            actual_changed = slider(ui, id, "Polling rate", &mut value, range, 300.).changed();
        });
        output.textures_delta.clear();
        assert_eq!(value, expected);
        assert_eq!(actual_changed, changed);
        let tree = output.platform_output.accesskit_update.as_ref().unwrap();
        let node = &tree
            .nodes
            .iter()
            .find(|(node_id, _)| *node_id == id.accesskit_id())
            .unwrap()
            .1;
        assert_eq!(node.role(), egui::Role::Slider);
        assert_eq!(node.numeric_value(), Some(f64::from(expected)));
        assert_eq!(node.min_numeric_value(), Some(125.));
        assert_eq!(node.max_numeric_value(), Some(1125.));
    }
}
#[test]
fn a_slider_accepts_assistive_increment_and_set_value_actions_without_keyboard_focus() {
    use egui::accesskit::{Action, ActionData, ActionRequest};
    let ctx = egui::Context::default();
    theme::install(&ctx, theme::Accent::Lavender);
    ctx.enable_accesskit();
    let id = Id::unique("assistive-slider");
    let range = Range {
        min: 125,
        max: 1125,
        step: 250,
    };
    let mut value = 125;
    let mut output = ctx.run_ui(input(vec![]), |ui| {
        slider(ui, id, "Polling rate", &mut value, range, 300.);
    });
    output.textures_delta.clear();
    for (action, data, expected) in [
        (Action::Increment, None, 375),
        (Action::SetValue, Some(ActionData::NumericValue(900.)), 875),
        (Action::Decrement, None, 625),
    ] {
        let mut output = ctx.run_ui(
            input(vec![Event::AccessKitActionRequest(ActionRequest {
                action,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: id.accesskit_id(),
                data,
            })]),
            |ui| {
                slider(ui, id, "Polling rate", &mut value, range, 300.);
            },
        );
        output.textures_delta.clear();
        assert_eq!(value, expected);
    }
}
#[test]
fn a_number_field_does_not_panic_or_change_the_value_for_malformed_limits() {
    let ctx = egui::Context::default();
    theme::install(&ctx, theme::Accent::Lavender);
    let mut value = 500;
    for range in [
        Range {
            min: 1000,
            max: 100,
            step: 50,
        },
        Range {
            min: 100,
            max: 1000,
            step: 0,
        },
    ] {
        let mut output = ctx.run_ui(input(vec![]), |ui| {
            assert!(
                !number_field(
                    ui,
                    Id::unique("bad-range"),
                    "Sensitivity",
                    &mut value,
                    range,
                    "DPI",
                    92.
                )
                .changed()
            );
        });
        output.textures_delta.clear();
        assert_eq!(value, 500);
    }
}
#[test]
fn dropdown_accessibility_identifies_the_field_as_well_as_its_current_value() {
    let ctx = egui::Context::default();
    theme::install(&ctx, theme::Accent::Lavender);
    ctx.enable_accesskit();
    let mut value = 125;
    let mut response_id = Id::NULL;
    let mut output = ctx.run_ui(input(vec![]), |ui| {
        response_id = dropdown(
            ui,
            Id::unique("rate-choice"),
            "Polling rate",
            &mut value,
            &[(125, "125 Hz"), (500, "500 Hz")],
            200.,
        )
        .id;
    });
    output.textures_delta.clear();
    let tree = output.platform_output.accesskit_update.as_ref().unwrap();
    let node = &tree
        .nodes
        .iter()
        .find(|(node_id, _)| *node_id == response_id.accesskit_id())
        .unwrap()
        .1;
    assert_eq!(node.label(), Some("Polling rate"));
    assert_eq!(node.value(), Some("125 Hz"));
}

#[test]
fn dropdown_keeps_one_line_when_the_selected_value_is_long() {
    let ctx = egui::Context::default();
    theme::install(&ctx, theme::Accent::Lavender);
    ctx.enable_accesskit();
    let labels = [
        "Left click",
        "Switch profile · Secondary mouse with a longer name",
        "Switch profile · Secondary mouse\nother location",
    ];
    let mut heights = [0.0; 3];
    let mut ids = [Id::NULL; 3];
    let mut output = ctx.run_ui(input(vec![]), |ui| {
        ui.set_max_width(176.);
        for (index, label) in labels.into_iter().enumerate() {
            let mut selected = index;
            let response = dropdown(
                ui,
                Id::unique(("assignment-dropdown", index)),
                "Assignment",
                &mut selected,
                &[(index, label)],
                176.,
            );
            heights[index] = response.rect.height();
            ids[index] = response.id;
        }
    });
    output.textures_delta.clear();
    assert!(
        heights.iter().all(|height| *height == heights[0]),
        "{heights:?}"
    );
    let nodes = output.platform_output.accesskit_update.unwrap().nodes;
    for (index, label) in labels.into_iter().enumerate() {
        let (_, node) = nodes
            .iter()
            .find(|(node_id, _)| *node_id == ids[index].accesskit_id())
            .unwrap();
        assert_eq!(node.value(), Some(label));
    }
}
