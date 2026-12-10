use super::*;
use crate::{Desktop, native_options};
use egui::{
    CursorIcon, Event, PointerButton, Pos2, RawInput, Rect, ResizeDirection, ViewportCommand,
};
use razinux_gui::{
    app::DesktopApp,
    ui::{
        state::{RailPage, Route},
        theme,
    },
};
fn raw(events: Vec<Event>, size: [f32; 2]) -> RawInput {
    let rect = Rect::from_min_size(Pos2::ZERO, size.into());
    let mut raw = RawInput {
        screen_rect: Some(rect),
        events,
        ..Default::default()
    };
    raw.viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .inner_rect = Some(rect);
    raw
}
fn frame(ctx: &egui::Context, desktop: &mut Desktop, mut input: RawInput) -> egui::FullOutput {
    eframe::App::raw_input_hook(desktop, ctx, &mut input);
    let mut out = ctx.run_ui(input, |ui| {
        desktop.app.show(ui);
        finish_frame(ui.ctx());
    });
    out.textures_delta.clear();
    out
}
fn fixture() -> (egui::Context, Desktop) {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let desktop = Desktop::new(true, true, Err("Smoke does not open storage".into()));
    (ctx, desktop)
}
fn press(pos: Pos2, button: PointerButton) -> Vec<Event> {
    vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button,
            pressed: true,
            modifiers: Default::default(),
        },
    ]
}
fn resize(out: &egui::FullOutput) -> Vec<ResizeDirection> {
    out.viewport_output[&egui::ViewportId::ROOT]
        .commands
        .iter()
        .filter_map(|c| match c {
            ViewportCommand::BeginResize(d) => Some(*d),
            _ => None,
        })
        .collect()
}
#[test]
fn all_border_directions_route_native_press_once_and_show_the_matching_cursor() {
    use CursorIcon as C;
    use ResizeDirection as D;
    for (point, direction, cursor) in [
        ([0., 400.], D::West, C::ResizeWest),
        ([1280., 400.], D::East, C::ResizeEast),
        ([640., 0.], D::North, C::ResizeNorth),
        ([640., 800.], D::South, C::ResizeSouth),
        ([1., 1.], D::NorthWest, C::ResizeNorthWest),
        ([1279., 1.], D::NorthEast, C::ResizeNorthEast),
        ([1270., 2.], D::NorthEast, C::ResizeNorthEast),
        ([1., 799.], D::SouthWest, C::ResizeSouthWest),
        ([1279., 799.], D::SouthEast, C::ResizeSouthEast),
    ] {
        let (ctx, mut desktop) = fixture();
        let pos = Pos2::from(point);
        let hover = frame(
            &ctx,
            &mut desktop,
            raw(vec![Event::PointerMoved(pos)], theme::WINDOW_SIZE),
        );
        assert_eq!(
            hover.platform_output.cursor_icon, cursor,
            "hover at {pos:?}"
        );
        let down = frame(
            &ctx,
            &mut desktop,
            raw(press(pos, PointerButton::Primary), theme::WINDOW_SIZE),
        );
        assert_eq!(resize(&down), vec![direction], "press at {pos:?}");
        assert!(
            !down.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|c| matches!(c, ViewportCommand::StartDrag)),
            "border also dragged title"
        );
        let held = frame(
            &ctx,
            &mut desktop,
            raw(vec![Event::PointerMoved(pos)], theme::WINDOW_SIZE),
        );
        assert!(resize(&held).is_empty(), "held pointer replayed resize");
    }
}
#[test]
fn only_an_unmaximized_root_primary_border_press_starts_resize() {
    for (pos, button, maximized, fullscreen) in [
        ([640., 400.], PointerButton::Primary, false, false),
        ([1., 1.], PointerButton::Secondary, false, false),
        ([1., 1.], PointerButton::Primary, true, false),
        ([1., 1.], PointerButton::Primary, false, true),
        ([-1., 400.], PointerButton::Primary, false, false),
    ] {
        let (ctx, mut desktop) = fixture();
        let mut input = raw(press(pos.into(), button), theme::WINDOW_SIZE);
        let viewport = input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap();
        viewport.maximized = Some(maximized);
        viewport.fullscreen = Some(fullscreen);
        assert!(resize(&frame(&ctx, &mut desktop, input)).is_empty());
    }
    let (ctx, mut desktop) = fixture();
    frame(
        &ctx,
        &mut desktop,
        raw(
            press([640., 400.].into(), PointerButton::Primary),
            theme::WINDOW_SIZE,
        ),
    );
    assert!(
        resize(&frame(
            &ctx,
            &mut desktop,
            raw(
                vec![Event::PointerMoved([1., 1.].into())],
                theme::WINDOW_SIZE
            )
        ))
        .is_empty(),
        "interior-origin drag must not become resize"
    );
}
#[test]
fn the_viewport_keeps_the_design_default_and_allows_useful_smaller_sizes() {
    let options = native_options();
    assert_eq!(options.viewport.inner_size, Some(theme::WINDOW_SIZE.into()));
    assert_eq!(theme::WINDOW_MIN_SIZE, [1056., 726.]);
    assert_eq!(
        options.viewport.min_inner_size,
        Some(theme::WINDOW_MIN_SIZE.into())
    );
    assert_eq!(options.viewport.resizable, Some(true));
    assert_eq!(options.viewport.decorations, Some(false));
}
#[test]
fn minimum_size_keeps_profile_status_controls_and_settings_actions_reachable() {
    let (ctx, mut desktop) = fixture();
    desktop.app.navigate(Route::Page(RailPage::Settings));
    for _ in 0..3 {
        frame(&ctx, &mut desktop, raw(vec![], theme::WINDOW_MIN_SIZE));
    }
    let out = frame(&ctx, &mut desktop, raw(vec![], theme::WINDOW_MIN_SIZE));
    let window = Rect::from_min_size(Pos2::ZERO, theme::WINDOW_MIN_SIZE.into());
    let settings_check = ctx
        .read_response(egui::Id::unique("settings").with("check"))
        .unwrap();
    assert!(
        window.contains_rect(settings_check.rect),
        "{settings_check:?}"
    );
    let profile = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == "PROFILE" => Some(t),
            _ => None,
        })
        .unwrap();
    let profile_right = profile.pos.x
        + profile.galley.size().x
        + theme::shell::PROFILE_LABEL_GAP
        + theme::metrics::PROFILE_SWITCHER_WIDTH;
    let search = ctx.read_response(egui::Id::unique("search")).unwrap().rect;
    let status_left = search.left() - theme::shell::ROW_GAP - theme::shell::STATUS_WIDTH;
    assert!(
        profile_right + theme::shell::ROW_GAP <= status_left,
        "profile overlaps status: {profile_right} > {status_left}"
    );
    for i in 0..3 {
        assert!(
            window.contains_rect(
                ctx.read_response(egui::Id::unique(("window", i)))
                    .unwrap()
                    .rect
            )
        );
    }
}

#[test]
fn title_buttons_keep_their_full_interiors_and_title_drag_remains_native() {
    for (point, action) in [
        ([1189., 24.], 0),
        ([1223., 24.], 1),
        ([1257., 24.], 2),
        ([1270., 12.], 2),
    ] {
        let (ctx, mut desktop) = fixture();
        for _ in 0..2 {
            frame(&ctx, &mut desktop, raw(vec![], theme::WINDOW_SIZE));
        }
        let pos = Pos2::from(point);
        let down = frame(
            &ctx,
            &mut desktop,
            raw(press(pos, PointerButton::Primary), theme::WINDOW_SIZE),
        );
        assert!(
            resize(&down).is_empty(),
            "title control at {pos:?} started resize"
        );
        let up = frame(
            &ctx,
            &mut desktop,
            raw(
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                }],
                theme::WINDOW_SIZE,
            ),
        );
        assert!(
            up.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|c| match action {
                    0 => matches!(c, ViewportCommand::Minimized(true)),
                    1 => matches!(c, ViewportCommand::Maximized(true)),
                    _ => matches!(c, ViewportCommand::Close),
                }),
            "title control at {pos:?} did not dispatch"
        );
    }
    let (ctx, mut desktop) = fixture();
    for _ in 0..2 {
        frame(&ctx, &mut desktop, raw(vec![], theme::WINDOW_SIZE));
    }
    frame(
        &ctx,
        &mut desktop,
        raw(
            press([300., 24.].into(), PointerButton::Primary),
            theme::WINDOW_SIZE,
        ),
    );
    let moved = frame(
        &ctx,
        &mut desktop,
        raw(
            vec![Event::PointerMoved([330., 24.].into())],
            theme::WINDOW_SIZE,
        ),
    );
    assert!(resize(&moved).is_empty());
    assert!(
        moved.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .iter()
            .any(|c| matches!(c, ViewportCommand::StartDrag))
    );
}
