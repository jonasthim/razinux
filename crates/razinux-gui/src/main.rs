#![forbid(unsafe_code)]
//! Native desktop with a cached service inventory and an explicit demo mode.
use eframe::egui;
use razinux_gui::{app::DesktopApp, ui::theme};
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};
mod tray;
mod window_chrome;
struct Desktop {
    app: DesktopApp,
    started: Instant,
    smoke: bool,
    close_after_workspace: bool,
    tray: Option<tray::Tray>,
    parked: bool,
    quit_requested: bool,
    deferred_quit: bool,
}
impl Desktop {
    fn new(
        smoke: bool,
        demo: bool,
        service: Result<razinux_gui::workspace_connection::ServiceConfig, String>,
    ) -> Self {
        let mut app = if smoke || demo {
            DesktopApp::demo()
        } else {
            let backend = service
                .clone()
                .and_then(razinux_gui::native_backend::NativeBackend::connect)
                .unwrap_or_else(razinux_gui::native_backend::NativeBackend::unavailable);
            DesktopApp::native(Box::new(backend))
        };
        if !smoke
            && !demo
            && let Ok(config) = &service
        {
            app.configure_native_service(config.clone());
            app.configure_login_startup();
            #[cfg(feature = "keyboard-onboard-key-write-lab")]
            {
                let result = if let Some(path) = std::env::var_os("RAZINUX_KEYBOARD_LAB_LAYOUT") {
                    app.configure_keyboard_slot_acceptance(std::path::Path::new(&path))
                } else if let Ok(model) = std::env::var("RAZINUX_KEYBOARD_LAB_MODEL") {
                    serde_json::from_value(serde_json::Value::String(model))
                        .map_err(|error| error.to_string())
                        .and_then(|model| app.configure_keyboard_slot_catalogue(model))
                } else {
                    Ok(())
                };
                if let Err(error) = result {
                    eprintln!("Keyboard slot lab layout: {error}");
                }
            }
        }
        if !smoke {
            match service.and_then(|config| {
                razinux_gui::workspace_io::Worker::open(config, app.workspace.clone())
            }) {
                Ok(store) => app.attach_workspace_store(Box::new(store)),
                Err(error) => app.workspace_store_failed(error),
            }
        }
        Self {
            app,
            started: Instant::now(),
            smoke,
            close_after_workspace: false,
            tray: None,
            parked: false,
            quit_requested: false,
            deferred_quit: false,
        }
    }
    fn defer_close(&mut self, requested: bool) -> bool {
        if requested && self.app.guard_window_pick_close() {
            return true;
        }
        if requested && self.app.guard_capture_close() {
            return true;
        }
        if requested && self.app.guard_macro_close() {
            self.close_after_workspace = true;
            return true;
        }
        if requested && (self.app.workspace_busy() || self.app.file_write_busy()) {
            self.close_after_workspace = true;
            true
        } else {
            false
        }
    }
    fn resume_deferred_close(&mut self) -> bool {
        if self.close_after_workspace
            && !self.app.workspace_busy()
            && !self.app.file_write_busy()
            && !self.app.native_macro_pending()
        {
            self.close_after_workspace = false;
            self.app.workspace_error().is_none()
                && self.app.profile_pages.error.is_none()
                && self.app.capture_pages.error.is_none()
        } else {
            false
        }
    }

    fn sync_tray(&mut self) {
        if let Some(tray) = &mut self.tray {
            tray.sync(self.app.preferences.tray());
            self.app.set_tray_description(tray.description());
        }
    }
}
impl eframe::App for Desktop {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        window_chrome::raw_input_hook(ctx, input);
        eframe::App::raw_input_hook(&mut self.app, ctx, input);
    }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        if let Some(tray) = &self.tray {
            tray.set_context(None);
        }
        if self.parked {
            self.app.stop_window_previews();
        } else {
            eframe::App::on_exit(&mut self.app, gl);
        }
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if !self.smoke {
            eframe::App::save(&mut self.app, storage);
        }
    }
    fn persist_egui_memory(&self) -> bool {
        !self.smoke
    }
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // A compositor close may run an eframe logic-only pass without drawing.
        let close_requested = ctx.input(|input| input.viewport().close_requested());
        self.sync_tray();
        if close_requested || self.close_after_workspace {
            self.app.poll_window_close();
        }
        // Once the root window is committed to closing, a tray Open belongs
        // to the next window, even if the compositor still asks for a frame.
        let tray_action = if self.parked {
            None
        } else {
            self.tray.as_ref().and_then(tray::Tray::poll)
        };
        match tray_action {
            Some(tray::Action::Open) => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            Some(tray::Action::Quit) => {
                self.quit_requested = true;
                if !close_requested {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Some(tray::Action::HostLost) | None => {}
        }
        if close_requested {
            let quit = std::mem::take(&mut self.quit_requested) || self.deferred_quit;
            if self.defer_close(true) {
                self.deferred_quit = quit && self.close_after_workspace;
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.request_repaint();
            } else {
                self.parked = !quit && self.tray.as_ref().is_some_and(tray::Tray::ready);
            }
        }
        if self.resume_deferred_close() {
            self.quit_requested = std::mem::take(&mut self.deferred_quit);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if !self.close_after_workspace {
            self.deferred_quit = false;
        }
        if self.close_after_workspace || self.tray.as_ref().is_some_and(tray::Tray::starting) {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if self.smoke {
            if self.started.elapsed() >= Duration::from_secs(2) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.app.show(ui);
        self.sync_tray();
        window_chrome::finish_frame(ui.ctx());
    }
}

/// eframe owns each native window. The desktop state can survive that window
/// so reopening the tray keeps its drafts and already-running observers.
struct Window(Rc<RefCell<Desktop>>);

impl eframe::App for Window {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        eframe::App::raw_input_hook(&mut *self.0.borrow_mut(), ctx, input);
    }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        eframe::App::on_exit(&mut *self.0.borrow_mut(), gl);
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::App::save(&mut *self.0.borrow_mut(), storage);
    }
    fn persist_egui_memory(&self) -> bool {
        eframe::App::persist_egui_memory(&*self.0.borrow())
    }
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        eframe::App::logic(&mut *self.0.borrow_mut(), ctx, frame);
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        eframe::App::ui(&mut *self.0.borrow_mut(), ui, frame);
    }
}
fn native_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(theme::WINDOW_SIZE)
            .with_min_inner_size(theme::WINDOW_MIN_SIZE)
            .with_resizable(true)
            .with_decorations(false),
        renderer: eframe::Renderer::Glow,
        clipboard_shortcuts: false,
        ..Default::default()
    }
}
fn run(smoke: bool, demo: bool) -> eframe::Result {
    let service = razinux_gui::workspace_connection::ServiceConfig::desktop().map(|mut config| {
        config.devices = !demo;
        config
    });
    let tray_name = if !smoke && !demo {
        service.as_ref().ok().map(tray::name)
    } else {
        None
    };
    if let Some(name) = &tray_name
        && tray::open_existing(name)
    {
        return Ok(());
    }
    let mut previous: Option<Rc<RefCell<Desktop>>> = None;
    loop {
        let mut options = native_options();
        if smoke {
            options.persist_window = false;
            // Linux null storage prevents framework startup from opening the normal preferences.
            options.persistence_path = Some("/dev/null".into());
        }
        eframe::run_native(
            if demo {
                "Razinux — Demonstration"
            } else {
                "Razinux"
            },
            options,
            Box::new(|cc| {
                DesktopApp::configure(&cc.egui_ctx);
                let desktop = previous
                    .get_or_insert_with(|| {
                        let mut desktop = Desktop::new(smoke, demo, service.clone());
                        desktop.tray = tray_name.clone().map(tray::Tray::new);
                        if !smoke {
                            desktop.app.restore_preferences(cc.storage);
                        }
                        Rc::new(RefCell::new(desktop))
                    })
                    .clone();
                {
                    let mut state = desktop.borrow_mut();
                    state.parked = false;
                    if let Some(tray) = &state.tray {
                        tray.set_context(Some(cc.egui_ctx.clone()));
                    }
                    state.sync_tray();
                    theme::apply_accent(&cc.egui_ctx, state.app.preferences.accent());
                }
                Ok(Box::new(Window(desktop)))
            }),
        )?;
        let Some(desktop) = &previous else {
            return Ok(());
        };
        let mut desktop = desktop.borrow_mut();
        if !desktop.parked {
            return Ok(());
        }
        if matches!(
            desktop.tray.as_ref().map(tray::Tray::wait),
            Some(tray::Action::Quit)
        ) {
            eframe::App::on_exit(&mut desktop.app, None);
            return Ok(());
        }
    }
}

fn main() -> std::process::ExitCode {
    const USAGE: &str = "Razinux native interface inventory. Hardware settings controls are not connected yet.\nUsage: razinux-gui [--demo | --smoke-test]\n       razinux-gui --help\n       razinux-gui --version\n--demo uses labelled demonstration data; --smoke-test is an isolated demonstration without persistence.";
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (smoke, demo) = match args.as_slice() {
        [] => (false, false),
        [flag] if flag == "--demo" => (false, true),
        [flag] if flag == "--smoke-test" => (true, true),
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
    match run(smoke, demo) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Could not start Razinux: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::mock::MOUSE_ID;
    use razinux_gui::ui::{screens::mouse_edit::LightingEdit, state::*};
    #[test]
    fn shipped_window_protects_unsaved_capture_and_defers_an_authorised_export() {
        use razinux_core::mock::HEADSET_ID;
        for replace in [false, true] {
            let mut desktop = Desktop::new(true, true, Err("Smoke does not open storage".into()));
            desktop.app.begin_capture(HEADSET_ID, 0).unwrap();
            desktop.app.poll_capture_tools(700);
            assert!(desktop.defer_close(true));
            assert!(!desktop.close_after_workspace);
            assert!(desktop.app.capture.has_unsaved());
            assert!(!desktop.app.capture.active());
            let file = std::env::temp_dir().join(format!(
                "razinux-native-capture-{}.json",
                razinux_core::ProfileId::new_v4()
            ));
            std::fs::write(&file, b"existing user data").unwrap();
            desktop
                .app
                .write_capture(file.to_str().unwrap().into(), replace)
                .unwrap();
            assert!(desktop.defer_close(true));
            assert!(desktop.close_after_workspace);
            desktop.app.finish_capture_files();
            assert_eq!(desktop.resume_deferred_close(), replace);
            if replace {
                assert!(!desktop.app.capture.has_unsaved());
            } else {
                assert_eq!(std::fs::read(&file).unwrap(), b"existing user data");
                assert!(desktop.app.capture.has_unsaved());
                assert!(desktop.app.capture_pages.error.is_some());
            }
            std::fs::remove_file(file).unwrap();
        }
    }
    #[test]
    fn shipped_window_preserves_shortcut_keys_for_recording_and_standard_edit_commands() {
        assert!(!native_options().clipboard_shortcuts);
        let ctx = egui::Context::default();
        DesktopApp::configure(&ctx);
        let mut desktop = Desktop::new(true, true, Err("Smoke does not open storage".into()));
        let command = egui::Modifiers {
            ctrl: true,
            command: true,
            ..egui::Modifiers::NONE
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: command,
        };
        let mut raw = egui::RawInput {
            events: vec![key(egui::Key::C), key(egui::Key::X), key(egui::Key::V)],
            ..Default::default()
        };
        eframe::App::raw_input_hook(&mut desktop, &ctx, &mut raw);
        assert!(matches!(
            raw.events.as_slice(),
            [egui::Event::Copy, egui::Event::Cut]
        ));
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
        assert!(out.viewport_output.values().any(|v| {
            v.commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::RequestPaste))
        }));
        out.textures_delta.clear();
        let id = desktop.app.workspace.macros[0].id;
        desktop
            .app
            .macro_editor
            .select(&desktop.app.workspace, id)
            .unwrap();
        desktop.app.macro_editor.record(0).unwrap();
        let mut raw = egui::RawInput {
            events: vec![key(egui::Key::C), key(egui::Key::X), key(egui::Key::V)],
            ..Default::default()
        };
        eframe::App::raw_input_hook(&mut desktop, &ctx, &mut raw);
        assert_eq!(raw.events.len(), 3);
        assert!(
            raw.events
                .iter()
                .all(|e| matches!(e, egui::Event::Key { .. }))
        );
        desktop
            .app
            .macro_editor
            .capture(
                &raw.events,
                command,
                10,
                true,
                false,
                egui::Rect::EVERYTHING,
            )
            .unwrap();
        desktop.app.macro_editor.stop_recording(20).unwrap();
        for code in ["KeyC", "KeyX", "KeyV"] {
            assert!(
                desktop
                    .app
                    .macro_editor
                    .draft
                    .as_ref()
                    .unwrap()
                    .edited
                    .steps
                    .iter()
                    .any(|s| s.action
                        == razinux_core::workspace::StepAction::KeyDown(
                            razinux_core::workspace::MacroKey::DesktopPhysical(code.into())
                        ))
            );
        }
    }

    #[test]
    fn shipped_window_forwards_exit_to_restore_owned_lighting_preview() {
        for parked in [false, true] {
            let mut desktop = Desktop::new(true, true, Err("Smoke does not open storage".into()));
            desktop.parked = parked;
            let original = desktop.app.backend.read(MOUSE_ID).unwrap();
            desktop
                .app
                .navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
            let zones: Vec<_> = original
                .lighting()
                .zones
                .iter()
                .map(|z| z.zone.clone())
                .collect();
            desktop
                .app
                .lighting_edit(MOUSE_ID, &zones, LightingEdit::Colour([255, 0, 0]))
                .unwrap();
            assert_ne!(desktop.app.backend.read(MOUSE_ID).unwrap(), original);
            eframe::App::on_exit(&mut desktop, None);
            assert_eq!(desktop.app.backend.read(MOUSE_ID).unwrap(), original);
            assert!(!desktop.app.drafts[&MOUSE_ID].has_preview());
        }
    }
}

#[cfg(test)]
mod persistence_tests {
    use super::*;
    use razinux_core::workspace::WorkspaceEdit;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "razinux-window-store-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            Self(root)
        }
        fn state(&self) -> PathBuf {
            self.0.join("private-state")
        }
        fn config(&self) -> razinux_gui::workspace_connection::ServiceConfig {
            use std::os::unix::fs::DirBuilderExt;
            let runtime = self.0.join("runtime");
            if !runtime.exists() {
                fs::DirBuilder::new().mode(0o700).create(&runtime).unwrap();
            }
            let executable = std::env::current_exe()
                .unwrap()
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .join("razinux");
            razinux_gui::workspace_connection::ServiceConfig {
                runtime,
                state: self.state(),
                executable,
                devices: false,
            }
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let runtime = self.0.join("runtime");
            if let Ok(mut client) = razinux_service::session::Client::connect(&runtime) {
                let _ = client.shutdown();
            }
            let until = Instant::now() + Duration::from_secs(4);
            while runtime.join("razinux/session.sock").exists() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(5));
            }
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    fn loaded(window: &mut Desktop) {
        let start = Instant::now();
        while window.app.workspace_busy() {
            window.app.poll_workspace();
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "workspace worker did not answer"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    #[test]
    fn native_window_uses_empty_intent_and_explicit_off_fixture_without_demo_devices() {
        let temp = Temp::new();
        let mut window = Desktop::new(false, false, Ok(temp.config()));
        loaded(&mut window);
        assert_eq!(
            window.app.workspace,
            razinux_core::workspace::Workspace::default()
        );
        assert!(window.app.backend.devices().is_empty());
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            window.app.backend.poll();
            if window.app.backend.inventory().unwrap().status.phase
                == razinux_core::inventory::InventoryPhase::Disabled
            {
                break;
            }
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(5));
        }
        eframe::App::on_exit(&mut window, None);
        drop(window);
        let mut reopened = Desktop::new(false, false, Ok(temp.config()));
        loaded(&mut reopened);
        assert_eq!(
            reopened.app.workspace,
            razinux_core::workspace::Workspace::default()
        );
        assert!(!reopened.app.backend.catalogue().demonstration);
        eframe::App::on_exit(&mut reopened, None);
    }
    #[test]
    fn shipped_settings_switching_preference_waits_for_durable_storage_and_reopens() {
        let temp = Temp::new();
        let ctx = egui::Context::default();
        DesktopApp::configure(&ctx);
        let mut window = Desktop::new(false, true, Ok(temp.config()));
        loaded(&mut window);
        window.app.navigate(razinux_gui::ui::state::Route::Page(
            razinux_gui::ui::state::RailPage::Settings,
        ));
        for _ in 0..3 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        theme::WINDOW_SIZE.into(),
                    )),
                    ..Default::default()
                },
                |ui| window.app.show(ui),
            );
            out.textures_delta.clear();
        }
        ctx.memory_mut(|m| m.request_focus(egui::Id::unique("settings").with("switching")));
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events: vec![egui::Event::Key {
                    key: egui::Key::Enter,
                    physical_key: Some(egui::Key::Enter),
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
                ..Default::default()
            },
            |ui| window.app.show(ui),
        );
        out.textures_delta.clear();
        assert!(window.app.workspace_busy());
        assert!(window.app.workspace.app_switching);
        eframe::App::on_exit(&mut window, None);
        assert!(!window.app.workspace.app_switching);
        drop(window);
        let mut reopened = Desktop::new(false, true, Ok(temp.config()));
        loaded(&mut reopened);
        assert!(!reopened.app.workspace.app_switching);
        eframe::App::on_exit(&mut reopened, None);
    }
    #[test]
    fn shipped_window_persists_macro_saves_and_releases_demo_playback_on_exit() {
        let temp = Temp::new();
        {
            let mut window = Desktop::new(false, true, Ok(temp.config()));
            loaded(&mut window);
            let id = window.app.workspace.macros[0].id;
            window
                .app
                .macro_editor
                .select(&window.app.workspace, id)
                .unwrap();
            window
                .app
                .macro_editor
                .draft
                .as_mut()
                .unwrap()
                .edited
                .speed_pct = 250;
            window
                .app
                .macro_editor
                .draft
                .as_mut()
                .unwrap()
                .edited
                .steps
                .last_mut()
                .unwrap()
                .at_us = 260_123;
            window.app.save_macro().unwrap();
            eframe::App::on_exit(&mut window, None);
            assert!(!window.app.macro_editor.dirty());
        }
        {
            let mut window = Desktop::new(false, true, Ok(temp.config()));
            loaded(&mut window);
            assert_eq!(window.app.workspace.macros[0].speed_pct, 250);
            assert_eq!(
                window.app.workspace.macros[0].steps.last().unwrap().at_us,
                260_123
            );
            let id = window.app.workspace.macros[0].id;
            window
                .app
                .macro_editor
                .select(&window.app.workspace, id)
                .unwrap();
            window.app.macro_editor.test_once(0).unwrap();
            window.app.macro_editor.poll_test(0).unwrap();
            assert!(window.app.macro_editor.testing());
            eframe::App::on_exit(&mut window, None);
            assert!(!window.app.macro_editor.testing());
            assert_eq!(
                window.app.macro_editor.output.events.back().unwrap(),
                &razinux_core::workspace::StepAction::KeyUp(
                    razinux_core::workspace::MacroKey::DesktopPhysical("KeyB".into())
                )
            );
        }
    }
    #[test]
    fn shipped_window_defers_close_for_export_and_keeps_failures_visible() {
        use razinux_gui::{
            profile_files::read_profile,
            ui::{
                screens::profiles::Dialog,
                state::{RailPage, Route},
            },
        };
        for existing in [false, true] {
            let temp = Temp::new();
            let file = temp.0.join("profile.json");
            if existing {
                fs::write(&file, b"existing data").unwrap();
            }
            let mut window = Desktop::new(true, true, Ok(temp.config()));
            window.app.navigate(Route::Page(RailPage::Profiles));
            let bundle = window
                .app
                .workspace
                .export_profile(window.app.workspace.profiles[0].id)
                .unwrap();
            window.app.profile_pages.open(Dialog::Export {
                path: file.to_str().unwrap().into(),
                bundle: bundle.clone(),
                replace: false,
            });
            let ctx = egui::Context::default();
            DesktopApp::configure(&ctx);
            let input = |events| egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            };
            for _ in 0..3 {
                ctx.run_ui(input(vec![]), |ui| window.app.show(ui))
                    .textures_delta
                    .clear();
            }
            ctx.memory_mut(|m| m.request_focus(egui::Id::unique("profile-confirm")));
            ctx.run_ui(
                input(vec![egui::Event::Key {
                    key: egui::Key::Enter,
                    physical_key: Some(egui::Key::Enter),
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }]),
                |ui| window.app.show(ui),
            )
            .textures_delta
            .clear();
            assert!(window.app.profile_file_busy());
            assert!(window.defer_close(true));
            let deadline = Instant::now() + Duration::from_secs(3);
            while window.app.profile_file_busy() {
                assert!(Instant::now() < deadline);
                ctx.run_ui(input(vec![]), |ui| window.app.show(ui))
                    .textures_delta
                    .clear();
            }
            assert_eq!(window.resume_deferred_close(), !existing);
            if existing {
                assert!(window.app.profile_pages.error.is_some());
                assert_eq!(fs::read(&file).unwrap(), b"existing data");
            } else {
                assert_eq!(read_profile(&file).unwrap(), bundle);
            }
        }
    }
    #[test]
    fn shipped_window_finishes_a_pending_commit_and_reopens_the_saved_workspace() {
        let temp = Temp::new();
        {
            let mut window = Desktop::new(false, true, Ok(temp.config()));
            loaded(&mut window);
            let id = window.app.workspace.profiles[0].id;
            window
                .app
                .edit_workspace(WorkspaceEdit::RenameProfile {
                    id,
                    name: "Persistent Work".into(),
                    description: String::new(),
                })
                .unwrap();
            eframe::App::on_exit(&mut window, None);
            assert_eq!(window.app.workspace.profiles[0].name, "Persistent Work");
        }
        {
            let mut window = Desktop::new(false, true, Ok(temp.config()));
            loaded(&mut window);
            assert_eq!(window.app.workspace.profiles[0].name, "Persistent Work");
            eframe::App::on_exit(&mut window, None);
        }
    }
    #[test]
    fn shipped_window_preserves_an_unreadable_workspace_and_reports_the_error() {
        let temp = Temp::new();
        razinux_gui::workspace_io::prepare_directory(&temp.state()).unwrap();
        let file = temp.state().join("workspace.sqlite3");
        fs::write(&file, b"preserve this file").unwrap();
        {
            let mut window = Desktop::new(false, true, Ok(temp.config()));
            loaded(&mut window);
            assert!(
                window
                    .app
                    .notices
                    .items
                    .iter()
                    .any(|n| n.title == "Could not load workspace")
            );
            assert!(
                window
                    .app
                    .edit_workspace(WorkspaceEdit::SetAppSwitching(false))
                    .is_err()
            );
            eframe::App::on_exit(&mut window, None);
        }
        assert_eq!(fs::read(&file).unwrap(), b"preserve this file");
    }
    #[test]
    fn smoke_mode_never_creates_a_persistent_workspace() {
        let temp = Temp::new();
        let mut window = Desktop::new(true, true, Ok(temp.config()));
        eframe::App::on_exit(&mut window, None);
        assert!(!temp.state().exists());
    }
    #[test]
    fn closing_during_a_failed_commit_keeps_the_window_open_and_the_newer_data() {
        let temp = Temp::new();
        let mut a = Desktop::new(false, true, Ok(temp.config()));
        loaded(&mut a);
        let mut b = Desktop::new(false, true, Ok(temp.config()));
        loaded(&mut b);
        let id = a.app.workspace.profiles[0].id;
        a.app
            .edit_workspace(WorkspaceEdit::RenameProfile {
                id,
                name: "Newer".into(),
                description: String::new(),
            })
            .unwrap();
        eframe::App::on_exit(&mut a, None);
        b.app
            .edit_workspace(WorkspaceEdit::RenameProfile {
                id,
                name: "Stale".into(),
                description: String::new(),
            })
            .unwrap();
        assert!(b.defer_close(true));
        loaded(&mut b);
        assert!(!b.resume_deferred_close());
        assert!(b.app.workspace_error().is_some());
        eframe::App::on_exit(&mut b, None);
        let mut c = Desktop::new(false, true, Ok(temp.config()));
        loaded(&mut c);
        assert_eq!(c.app.workspace.profiles[0].name, "Newer");
        eframe::App::on_exit(&mut c, None);
    }
    #[test]
    fn closing_the_window_keeps_the_same_service_process_and_saved_workspace_available() {
        let temp = Temp::new();
        let config = temp.config();
        let mut window = Desktop::new(false, true, Ok(config.clone()));
        loaded(&mut window);
        let before = razinux_service::session::Client::connect(&config.runtime)
            .unwrap()
            .status()
            .unwrap()
            .instance;
        window
            .app
            .edit_workspace(WorkspaceEdit::SetAppSwitching(false))
            .unwrap();
        eframe::App::on_exit(&mut window, None);
        drop(window);
        let mut client = razinux_service::session::Client::connect(&config.runtime).unwrap();
        assert_eq!(client.status().unwrap().instance, before);
        assert!(
            !client
                .load_workspace()
                .unwrap()
                .unwrap()
                .workspace
                .app_switching
        );
    }
}

#[cfg(test)]
mod capture_close_tail_regression {
    use super::*;
    use razinux_core::mock::HEADSET_ID;
    #[test]
    fn shipped_close_guard_polls_the_tail_before_the_next_ui_frame() {
        let mut window = Desktop::new(true, true, Err("Smoke does not open storage".into()));
        window.app.begin_capture(HEADSET_ID, 0).unwrap();
        window.app.poll_capture_tools(100);
        window.app.started = Instant::now() - Duration::from_millis(700);
        assert!(window.defer_close(true));
        assert_eq!(
            window.app.capture.document().unwrap().capture.reports.len(),
            10
        );
        assert!(window.app.capture.has_unsaved());
    }
}
