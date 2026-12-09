use eframe::egui::{Event, Key, Modifiers, Rect};
use razinux_core::workspace::{MacroKey, ModifierKey, StepAction};
use razinux_gui::{app::DesktopApp, macro_editor::MacroEditor};
#[test]
fn focused_capture_preserves_physical_logical_and_generic_modifier_sources() {
    let workspace = DesktopApp::demo().workspace;
    let mut editor = MacroEditor::default();
    editor.select(&workspace, workspace.macros[0].id).unwrap();
    editor.record(0).unwrap();
    let mods = Modifiers {
        ctrl: true,
        ..Modifiers::NONE
    };
    let event = |physical_key, pressed| Event::Key {
        key: Key::A,
        physical_key,
        pressed,
        repeat: false,
        modifiers: mods,
    };
    editor
        .capture(
            &[event(Some(Key::B), true), event(None, true)],
            mods,
            1,
            true,
            false,
            Rect::EVERYTHING,
        )
        .unwrap();
    editor
        .capture(
            &[event(Some(Key::B), false), event(None, false)],
            mods,
            2,
            true,
            false,
            Rect::EVERYTHING,
        )
        .unwrap();
    editor.stop_recording(3).unwrap();
    let actual: Vec<_> = editor
        .draft
        .as_ref()
        .unwrap()
        .edited
        .steps
        .iter()
        .map(|s| s.action.clone())
        .collect();
    assert_eq!(
        actual,
        vec![
            StepAction::KeyDown(MacroKey::DesktopModifier(ModifierKey::Control)),
            StepAction::KeyDown(MacroKey::DesktopPhysical("KeyB".into())),
            StepAction::KeyDown(MacroKey::DesktopLogical("KeyA".into())),
            StepAction::KeyUp(MacroKey::DesktopPhysical("KeyB".into())),
            StepAction::KeyUp(MacroKey::DesktopLogical("KeyA".into())),
            StepAction::KeyUp(MacroKey::DesktopModifier(ModifierKey::Control))
        ]
    );
}
