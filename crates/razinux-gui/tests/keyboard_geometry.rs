use eframe::egui::{Pos2, Rect, Vec2};
use razinux_core::{
    backend::DeviceBackend,
    device::*,
    mock::{KEYBOARD_ID, MockBackend},
};
use razinux_gui::ui::{keyboard::*, theme};
use std::collections::BTreeSet;
fn keys() -> Vec<KeyDefinition> {
    MockBackend::new()
        .devices()
        .into_iter()
        .find(|d| d.id == KEYBOARD_ID)
        .unwrap()
        .limits
        .keys
}
fn bounds() -> Rect {
    Rect::from_center_size(Pos2::new(700., 300.), Vec2::new(700., 275.))
}
#[test]
fn layout_fits_reported_keys_preserves_aspect_and_exposes_full_names() {
    let keys = keys();
    let result = layout(&keys, bounds()).unwrap();
    assert_eq!(result.keys.len(), keys.len());
    let natural = theme::art::KEYBOARD_VIEWBOX;
    assert!((result.case.width() / result.case.height() - natural[0] / natural[1]).abs() < 0.001);
    assert!(bounds().contains_rect(result.case));
    assert!(
        result
            .keys
            .iter()
            .all(|k| result.case.contains_rect(k.rect))
    );
    assert_eq!(
        result
            .keys
            .iter()
            .find(|k| k.code == "CapsLock")
            .unwrap()
            .name,
        "Caps Lock"
    );
    let mut wide = keys.clone();
    wide.last_mut().unwrap().x += 3.;
    let wide = layout(&wide, bounds()).unwrap();
    assert!(wide.scale < result.scale);
}
#[test]
fn invalid_or_duplicated_geometry_is_rejected_without_drawing() {
    let original = keys();
    assert!(layout(&original, bounds()).is_ok());
    assert!(layout(&[], bounds()).is_err());
    for value in [f32::NAN, f32::INFINITY, -1.] {
        let mut keys = original.clone();
        keys[0].x = value;
        assert!(layout(&keys, bounds()).is_err());
    }
    let mut duplicate = original.clone();
    duplicate.push(original[0].clone());
    assert_eq!(
        layout(&duplicate, bounds()).unwrap_err(),
        LayoutError::DuplicateCode
    );
    let mut zero = original.clone();
    zero[0].width = 0.;
    assert!(layout(&zero, bounds()).is_err());
    assert!(layout(&original, Rect::ZERO).is_err());
}
#[test]
fn a_fast_drag_sweeps_intermediate_keys_once_and_uses_the_initial_add_remove_mode() {
    let layout = layout(&keys(), bounds()).unwrap();
    let find = |code: &str| {
        layout
            .keys
            .iter()
            .find(|k| k.code == code)
            .unwrap()
            .rect
            .center()
    };
    let start = find("KeyW");
    let end = find("KeyT");
    let mut stroke = SelectionStroke::begin(&layout, start, &BTreeSet::new()).unwrap();
    assert!(stroke.add);
    assert_eq!(stroke.sweep(&layout, start), ["KeyW".into()].into());
    assert_eq!(
        stroke.sweep(&layout, end),
        ["KeyE".into(), "KeyR".into(), "KeyT".into()].into()
    );
    assert!(stroke.sweep(&layout, start).is_empty());
    let mut remove = SelectionStroke::begin(&layout, start, &["KeyW".into()].into()).unwrap();
    assert!(!remove.add);
    assert!(remove.sweep(&layout, end).contains("KeyW"));
    assert!(SelectionStroke::begin(&layout, layout.case.left_top(), &BTreeSet::new()).is_none());
}
