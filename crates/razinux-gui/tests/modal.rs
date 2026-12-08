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
