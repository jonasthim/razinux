use eframe::egui::{self, Event, Id, Key, Modifiers, RawInput};
use razinux_core::{
    backend::DeviceBackend,
    mock::{KEYBOARD_ID, MockBackend},
};
use razinux_gui::{
    app::DesktopApp,
    ui::{keyboard, theme, widgets as w},
};
use std::collections::{BTreeMap, BTreeSet};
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
fn context() -> egui::Context {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    ctx
}
fn frame(ctx: &egui::Context, events: Vec<Event>, interactive: bool) -> (Vec<String>, Vec<String>) {
    let b = MockBackend::new();
    let d = b
        .devices()
        .into_iter()
        .find(|d| d.id == KEYBOARD_ID)
        .unwrap();
    let layout = keyboard::layout(
        &d.limits.keys,
        egui::Rect::from_min_size(egui::pos2(40., 40.), egui::vec2(700., 275.)),
    )
    .unwrap();
    let mut clicked = vec![];
    let mut out = ctx.run_ui(input(events), |ui| {
        let empty = BTreeSet::new();
        let colours = BTreeMap::new();
        for (key, response) in w::keyboard_diagram(
            ui,
            Id::unique("keyboard-widget"),
            &layout,
            &w::KeyboardVisual {
                colours: Some(&colours),
                selected: &empty,
                show_selection_outline: true,
                remapped: &empty,
                interactive,
            },
        ) {
            if response.clicked() {
                clicked.push(key)
            }
        }
    });
    let labels = out
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|tree| {
            tree.nodes
                .iter()
                .filter_map(|(_, n)| n.label())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    out.textures_delta.clear();
    (clicked, labels)
}
#[test]
fn keys_are_named_from_metadata_and_can_be_activated_by_keyboard() {
    let ctx = context();
    let mut names = vec![];
    for _ in 0..3 {
        names.extend(frame(&ctx, vec![], true).1)
    }
    assert!(names.iter().any(|s| s == "Caps Lock"));
    ctx.memory_mut(|m| m.request_focus(Id::unique("keyboard-widget").with("KeyA")));
    let result = frame(
        &ctx,
        vec![Event::Key {
            key: Key::Enter,
            physical_key: Some(Key::Enter),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        true,
    );
    assert_eq!(result.0, vec!["KeyA"]);
}
#[test]
fn readonly_keyboard_exposes_metadata_without_activating_keys() {
    let ctx = context();
    for _ in 0..3 {
        frame(&ctx, vec![], false);
    }
    ctx.memory_mut(|m| m.request_focus(Id::unique("keyboard-widget").with("KeyA")));
    assert!(
        frame(
            &ctx,
            vec![Event::Key {
                key: Key::Enter,
                physical_key: Some(Key::Enter),
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE
            }],
            false
        )
        .0
        .is_empty()
    );
}
fn luminance(rgb: [u8; 3]) -> f32 {
    let linear = rgb.map(|c| {
        let c = f32::from(c) / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    linear[0] * 0.2126 + linear[1] * 0.7152 + linear[2] * 0.0722
}
#[test]
fn lit_key_text_preserves_contrast_across_bright_dark_and_mid_tone_colours() {
    for colour in [
        [0, 0, 0],
        [255, 255, 255],
        [120, 120, 120],
        [110, 110, 110],
        [92, 225, 230],
        [165, 148, 255],
        [255, 92, 138],
        [243, 243, 246],
    ] {
        let text = w::key_text_colour(colour);
        let a = luminance(colour);
        let b = luminance([text.r(), text.g(), text.b()]);
        assert!(
            (a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5,
            "insufficient contrast on {colour:?}"
        );
    }
}
