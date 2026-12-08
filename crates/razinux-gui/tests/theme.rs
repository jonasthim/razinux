use eframe::egui::{self, Color32};
use razinux_gui::ui::theme::{self, Accent, FontRole};
#[test]
fn bundled_faces_are_parseable_and_render_all_three_families() {
    let definitions = theme::font_definitions();
    for name in [
        "Inter Regular",
        "Inter Medium",
        "Inter SemiBold",
        "Space Grotesk SemiBold",
        "JetBrains Mono Medium",
    ] {
        let data = &definitions.font_data[name];
        assert!(data.variation_axes().iter().any(|a| a.tag == "wght"));
    }
    let ctx = egui::Context::default();
    theme::install(&ctx, Accent::Lavender);
    let mut result = ctx.run_ui(Default::default(), |ui| {
        for role in [
            FontRole::Body,
            FontRole::RailLabel,
            FontRole::SectionHeading,
            FontRole::PageTitle,
            FontRole::Mono,
        ] {
            let galley = ui.painter().layout_no_wrap(
                "Razinux — Colour · 1,600 DPI".into(),
                role.id(),
                theme::TEXT,
            );
            assert!(galley.size().x > 0. && galley.size().y > 0.);
            ui.label(egui::RichText::new("Razinux").font(role.id()));
        }
    });
    assert!(!result.shapes.is_empty());
    // This headless test shapes text without uploading its atlas to a renderer.
    result.textures_delta.clear();
}
fn luminance(color: Color32) -> f32 {
    let linear = |v: u8| {
        let v = f32::from(v) / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
}
fn contrast(a: Color32, b: Color32) -> f32 {
    let a = luminance(a);
    let b = luminance(b);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
#[test]
fn active_text_and_semantic_badges_meet_handoff_contrast_requirement() {
    for (text, bg) in [
        (theme::TEXT, theme::BASE),
        (theme::TEXT, theme::PANEL),
        (theme::MUTED, theme::RAISED),
        (theme::FAINT, theme::CHROME),
        (theme::OK, theme::OK_TINT),
        (theme::CAUTION, theme::CAUTION_TINT),
        (theme::DANGER, theme::DANGER_TINT),
        (theme::DANGER_INK, theme::DANGER),
    ] {
        assert!(
            contrast(text, bg) >= 4.5,
            "Contrast below 4.5:1: {text:?}/{bg:?}"
        );
    }
    for accent in Accent::ALL {
        assert!(contrast(theme::ACCENT_INK, accent.color()) >= 4.5);
    }
}
