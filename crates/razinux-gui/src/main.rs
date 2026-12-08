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
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.app.home.view.save(storage);
    }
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
fn run(smoke: bool) -> eframe::Result {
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
            let mut app = DesktopApp::demo();
            app.restore_preferences(cc.storage);
            Ok(Box::new(Desktop {
                app,
                started: Instant::now(),
                smoke,
            }))
        }),
    )
}

fn main() -> std::process::ExitCode {
    const USAGE: &str = "Razinux desktop demonstration. Hardware settings controls are not connected yet.\nUsage: razinux-gui [--smoke-test]\n       razinux-gui --help\n       razinux-gui --version";
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let smoke = match args.as_slice() {
        [] => false,
        [flag] if flag == "--smoke-test" => true,
        [flag] if flag == "--help" => {
            println!("{USAGE}");
            return std::process::ExitCode::SUCCESS;
        }
        [flag] if flag == "--version" => {
            println!("razinux-gui {}", env!("CARGO_PKG_VERSION"));
            return std::process::ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return std::process::ExitCode::from(2);
        }
    };
    match run(smoke) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Could not start Razinux: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
