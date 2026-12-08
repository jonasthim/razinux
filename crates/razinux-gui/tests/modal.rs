use eframe::egui::{self, Event, Key, Modifiers};
use razinux_gui::ui::{
    overlays::{self, ConfirmDialog, DialogAction},
    theme,
};
#[test]
fn destructive_dialog_defaults_to_cancel_and_enter_cannot_delete_by_default() {
    let ctx = egui::Context::default();
    theme::install(&ctx, theme::Accent::Lavender);
    let mut dialog = ConfirmDialog {
        title: "Delete the Shooter profile?".into(),
        body: "The on-board copy stays on the mouse.".into(),
        confirm: "Delete profile".into(),
        destructive: true,
        focus_cancel: true,
    };
    for _ in 0..3 {
        let mut result = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                ..Default::default()
            },
            |ui| {
                assert_eq!(overlays::confirm(ui.ctx(), &mut dialog), None);
            },
        );
        result.textures_delta.clear();
    }
    let mut action = None;
    let mut result = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                theme::WINDOW_SIZE.into(),
            )),
            events: vec![Event::Key {
                key: Key::Enter,
                physical_key: Some(Key::Enter),
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ui| {
            action = overlays::confirm(ui.ctx(), &mut dialog);
        },
    );
    result.textures_delta.clear();
    assert_eq!(action, Some(DialogAction::Cancel));
}
#[test]
fn dialog_context_and_failure_explanations_reach_the_accessibility_tree() {
    use razinux_gui::ui::state::{NoticeKind, Notices};
    let ctx = egui::Context::default();
    theme::install(&ctx, theme::Accent::Lavender);
    ctx.enable_accesskit();
    let mut dialog = ConfirmDialog {
        title: "Delete the Shooter profile?".into(),
        body: "The on-board copy stays on the mouse.".into(),
        confirm: "Delete profile".into(),
        destructive: true,
        focus_cancel: true,
    };
    let mut notices = Notices::default();
    notices.push(
        NoticeKind::Failure,
        "Could not write to the keyboard".into(),
        "The device did not answer.".into(),
        0,
    );
    let mut values = vec![];
    let mut descriptions = vec![];
    for _ in 0..3 {
        let mut result = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                ..Default::default()
            },
            |ui| {
                let window = ui.max_rect();
                overlays::notices(ui, window, &mut notices);
                overlays::confirm(ui.ctx(), &mut dialog);
            },
        );
        let update = result.platform_output.accesskit_update.as_ref().unwrap();
        values = update
            .nodes
            .iter()
            .filter_map(|(_, node)| node.value().map(str::to_owned))
            .collect();
        descriptions = update
            .nodes
            .iter()
            .filter_map(|(_, node)| {
                Some((node.label()?.to_owned(), node.description()?.to_owned()))
            })
            .collect::<Vec<_>>();
        result.textures_delta.clear();
    }
    assert!(
        descriptions
            .iter()
            .any(|(label, description)| label == "Delete profile"
                && description.contains("Delete the Shooter profile?")
                && description.contains("The on-board copy stays on the mouse."))
    );
    assert!(
        descriptions
            .iter()
            .any(|(label, description)| label == "Dismiss notice"
                && description.contains("Could not write to the keyboard")
                && description.contains("The device did not answer."))
    );
    for expected in [
        "Delete the Shooter profile?",
        "The on-board copy stays on the mouse.",
        "Could not write to the keyboard",
        "The device did not answer.",
    ] {
        assert!(
            values.iter().any(|value| value == expected),
            "Missing accessible text: {expected}"
        );
    }
}
