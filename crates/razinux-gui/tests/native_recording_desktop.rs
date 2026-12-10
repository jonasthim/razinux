use eframe::egui::{self, Event as Input};
use razinux_core::{
    ProfileId,
    recording::{RecordingPhase, RecordingSource, RecordingStatus, StopTrigger},
};
use razinux_gui::{
    app::DesktopApp,
    recording_io::{Command, Event, RecordingIo},
    ui::{
        state::{RailPage, Route},
        theme,
    },
};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};

#[derive(Default)]
struct Port {
    commands: Vec<Command>,
    events: VecDeque<Event>,
}
struct Io(Rc<RefCell<Port>>);
impl RecordingIo for Io {
    fn command(&mut self, command: Command) -> Result<(), String> {
        self.0.borrow_mut().commands.push(command);
        Ok(())
    }
    fn poll(&mut self) -> Option<Event> {
        self.0.borrow_mut().events.pop_front()
    }
}
fn frame(ctx: &egui::Context, app: &mut DesktopApp, time: f64, focused: bool) {
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                theme::WINDOW_SIZE.into(),
            )),
            time: Some(time),
            focused,
            events: if focused {
                vec![]
            } else {
                vec![Input::WindowFocused(false)]
            },
            ..Default::default()
        },
        |ui| app.show(ui),
    );
    output.textures_delta.clear();
}
fn fixture() -> (DesktopApp, egui::Context, Rc<RefCell<Port>>, ProfileId) {
    let mut app = DesktopApp::demo();
    app.navigate(Route::Page(RailPage::Macros));
    let port = Rc::new(RefCell::new(Port::default()));
    let source = ProfileId::new_v4();
    port.borrow_mut()
        .events
        .push_back(Event::Catalogue(vec![RecordingSource {
            id: source,
            path: b"/dev/input/software-fixture".to_vec(),
            name: None,
        }]));
    app.attach_macro_recorder(Box::new(Io(port.clone())), false)
        .unwrap();
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    frame(&ctx, &mut app, 0., true);
    app.native_recording
        .as_mut()
        .unwrap()
        .select(source)
        .unwrap();
    app.native_recording.as_mut().unwrap().consent = true;
    app.start_native_macro_recording().unwrap();
    (app, ctx, port, source)
}
fn status(id: ProfileId, phase: RecordingPhase) -> Event {
    Event::Status(RecordingStatus {
        id,
        phase,
        steps: 0,
        reports: 0,
        stop: StopTrigger::External {},
    })
}
#[test]
fn native_focus_loss_keeps_capture_but_navigation_waits_for_cleanup() {
    let (mut app, ctx, port, _) = fixture();
    let original = app.macro_editor.draft.as_ref().unwrap().edited.clone();
    port.borrow_mut()
        .events
        .push_back(status(ProfileId::new_v4(), RecordingPhase::Recording));
    frame(&ctx, &mut app, 1., false);
    assert!(app.macro_editor.native_recording());
    app.navigate(Route::Page(RailPage::Settings));
    assert_eq!(app.route, Route::Page(RailPage::Macros));
    assert!(
        port.borrow()
            .commands
            .iter()
            .any(|c| matches!(c, Command::Close))
    );
    port.borrow_mut().events.push_back(Event::Closed);
    frame(&ctx, &mut app, 2., false);
    assert_eq!(app.route, Route::Page(RailPage::Settings));
    assert!(!app.macro_editor.recording());
    assert_eq!(app.macro_editor.draft.as_ref().unwrap().edited, original);
}
#[test]
fn normal_close_requests_capture_cleanup_and_never_adopts_late_completion() {
    let (mut app, ctx, port, _) = fixture();
    let original = app.macro_editor.draft.as_ref().unwrap().edited.clone();
    let id = ProfileId::new_v4();
    port.borrow_mut()
        .events
        .push_back(status(id, RecordingPhase::Recording));
    frame(&ctx, &mut app, 1., true);
    assert!(app.guard_macro_close());
    assert!(app.native_macro_pending());
    port.borrow_mut().events.extend([
        status(id, RecordingPhase::Completed),
        Event::Completed {
            recording: id,
            steps: vec![],
        },
        Event::Closed,
    ]);
    frame(&ctx, &mut app, 2., true);
    assert!(!app.guard_macro_close());
    assert!(!app.native_macro_pending());
    assert_eq!(app.macro_editor.draft.as_ref().unwrap().edited, original);
}
#[test]
fn completed_capture_changes_only_draft_until_explicit_save() {
    let (mut app, ctx, port, _) = fixture();
    let workspace = app.workspace.clone();
    let id = ProfileId::new_v4();
    port.borrow_mut()
        .events
        .push_back(status(id, RecordingPhase::Recording));
    frame(&ctx, &mut app, 1., false);
    app.native_recording.as_mut().unwrap().stop().unwrap();
    port.borrow_mut().events.extend([
        status(id, RecordingPhase::Completed),
        Event::Completed {
            recording: id,
            steps: vec![],
        },
        Event::Closed,
    ]);
    frame(&ctx, &mut app, 2., false);
    assert!(!app.macro_editor.recording());
    assert!(
        app.macro_editor
            .draft
            .as_ref()
            .unwrap()
            .edited
            .steps
            .is_empty()
    );
    assert_eq!(app.workspace, workspace);
    assert!(app.macro_editor.dirty());
}

fn visible_labels(ctx: &egui::Context, app: &mut DesktopApp, time: f64) -> Vec<String> {
    let mut labels = vec![];
    for _ in 0..3 {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                time: Some(time),
                focused: true,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        if let Some(tree) = output.platform_output.accesskit_update.as_ref() {
            labels.extend(
                tree.nodes
                    .iter()
                    .filter_map(|(_, n)| n.label().or(n.value()))
                    .map(str::to_owned),
            );
        }
        output.textures_delta.clear();
    }
    labels
}

#[test]
fn sidebar_and_banner_follow_observed_native_phase_and_external_stop_trigger() {
    let (mut app, ctx, port, _) = fixture();
    ctx.enable_accesskit();
    let id = ProfileId::new_v4();
    let mut defects = vec![];
    port.borrow_mut()
        .events
        .push_back(status(id, RecordingPhase::Waiting));
    let labels = visible_labels(&ctx, &mut app, 1.);
    if labels.iter().any(|s| s == "Recording") {
        defects.push("sidebar records during Waiting");
    }
    port.borrow_mut()
        .events
        .push_back(status(id, RecordingPhase::Recording));
    let labels = visible_labels(&ctx, &mut app, 2.);
    if !labels.iter().any(|s| {
        s == "Recording the selected global input source. Use Stop to finish, or Cancel to discard."
    }) {
        defects.push("external trigger offers a stop key");
    }
    app.native_recording.as_mut().unwrap().stop().unwrap();
    port.borrow_mut()
        .events
        .push_back(status(id, RecordingPhase::Stopping));
    let labels = visible_labels(&ctx, &mut app, 3.);
    if !labels.iter().any(|s| {
        s == "Finishing the selected recording. Wait for completion, or Cancel to discard."
    }) {
        defects.push("Stopping banner still records");
    }
    port.borrow_mut()
        .events
        .push_back(status(id, RecordingPhase::Completed));
    let labels = visible_labels(&ctx, &mut app, 4.);
    if !labels
        .iter()
        .any(|s| s == "Loading the completed recording into the draft. Cancel to discard.")
    {
        defects.push("Completed transfer banner still records");
    }
    assert!(defects.is_empty(), "{defects:?}");
}
