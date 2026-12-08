use eframe::egui::{self, Color32, Id, Pos2, Rect, Vec2};
use razinux_core::device::DeviceKind;
use razinux_gui::{app::DesktopApp, ui::art};
#[test]
fn each_original_drawing_renders_the_requested_colour_without_changing_its_geometry() {
    for (kind, resolution) in [
        (DeviceKind::Mouse, [400, 340]),
        (DeviceKind::Keyboard, [724, 284]),
        (DeviceKind::Headset, [400, 340]),
    ] {
        let cyan = art::asset(kind, Color32::from_rgb(92, 225, 230)).unwrap();
        let red = art::asset(kind, Color32::from_rgb(255, 123, 110)).unwrap();
        let cyan =
            egui_extras::image::load_svg_bytes(cyan.svg.as_bytes(), &Default::default()).unwrap();
        let red =
            egui_extras::image::load_svg_bytes(red.svg.as_bytes(), &Default::default()).unwrap();
        assert_eq!(cyan.resolution(), resolution);
        assert_eq!(red.resolution(), resolution);
        assert!(
            cyan.pixels()
                .iter()
                .any(|p| *p == Color32::from_rgb(92, 225, 230))
        );
        assert!(
            red.pixels()
                .iter()
                .any(|p| *p == Color32::from_rgb(255, 123, 110))
        );
        assert!(
            cyan.pixels()
                .iter()
                .zip(red.pixels())
                .all(|(a, b)| a.a() == b.a())
        );
    }
    assert!(art::asset(DeviceKind::Other, Color32::WHITE).is_none());
}
#[test]
fn repeated_colour_changes_keep_texture_storage_bounded_and_fit_within_the_given_stage() {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let bounds = Rect::from_min_size(Pos2::new(10., 10.), Vec2::new(160., 136.));
    for i in 0..24u8 {
        let mut painted = None;
        let mut result = ctx.run_ui(Default::default(), |ui| {
            painted = art::paint(
                ui,
                Id::unique("preview"),
                bounds,
                DeviceKind::Mouse,
                Color32::from_rgb(i * 10, 225, 230),
            );
        });
        result.textures_delta.clear();
        let painted = painted.unwrap();
        assert!(bounds.contains_rect(painted));
        assert!((painted.width() / painted.height() - 400. / 340.).abs() < 0.001);
        assert!(ctx.tex_manager().read().num_allocated() <= 2);
    }
}
