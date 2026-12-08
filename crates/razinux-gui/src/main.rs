#![forbid(unsafe_code)]
//! Native bootstrap. Designed screens are added in the handoff's subsequent steps.
use eframe::egui;
use razinux_gui::ui::theme;
use std::time::{Duration, Instant};
struct Bootstrap {
    started: Instant,
    smoke: bool,
}
impl eframe::App for Bootstrap {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        ui.painter().rect_filled(ui.max_rect(), 0, theme::BASE);
        if self.smoke {
            if self.started.elapsed() >= Duration::from_secs(2) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
    }
}
fn main() -> eframe::Result {
    let smoke = std::env::args().skip(1).any(|arg| arg == "--smoke-test");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(theme::WINDOW_SIZE),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Razinux",
        options,
        Box::new(move |cc| {
            theme::install(&cc.egui_ctx, theme::Accent::default());
            Ok(Box::new(Bootstrap {
                started: Instant::now(),
                smoke,
            }))
        }),
    )
}
