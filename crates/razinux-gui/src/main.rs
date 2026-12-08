#![forbid(unsafe_code)]
//! Native desktop, running against the explicitly identified demonstration backend.
use eframe::egui;
use razinux_gui::{app::DesktopApp, ui::theme};
use std::time::{Duration, Instant};
struct Desktop {
    app: DesktopApp,
    started: Instant,
    smoke: bool,
}
impl eframe::App for Desktop {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.app.show(ui);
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
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(theme::WINDOW_SIZE)
            .with_decorations(false),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Razinux — Demonstration",
        options,
        Box::new(move |cc| {
            DesktopApp::configure(&cc.egui_ctx);
            Ok(Box::new(Desktop {
                app: DesktopApp::demo(),
                started: Instant::now(),
                smoke,
            }))
        }),
    )
}
