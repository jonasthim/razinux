use razinux_core::mock::HEADSET_ID;
use razinux_gui::{app::DesktopApp, ui::state::*};
#[test]
fn desktop_retains_capture_on_export_failure_and_finishes_a_successful_export_before_acknowledging()
{
    let mut app = DesktopApp::demo();
    app.begin_capture(HEADSET_ID, 0).unwrap();
    app.poll_capture_tools(900);
    app.stop_capture_and_export(900);
    assert!(app.capture.has_unsaved());
    assert!(!app.capture.active());
    assert!(app.capture_pages.dialog.is_some());
    let file = std::env::temp_dir().join(format!(
        "razinux-desktop-capture-{}.json",
        razinux_core::ProfileId::new_v4()
    ));
    std::fs::write(&file, b"existing user data").unwrap();
    app.write_capture(file.to_str().unwrap().into(), false)
        .unwrap();
    assert!(app.file_write_busy());
    app.finish_capture_files();
    assert_eq!(std::fs::read(&file).unwrap(), b"existing user data");
    assert!(app.capture.has_unsaved());
    assert!(app.capture_pages.error.is_some());
    app.write_capture(file.to_str().unwrap().into(), true)
        .unwrap();
    app.finish_capture_files();
    assert!(!app.capture.has_unsaved());
    assert!(app.capture_pages.error.is_none());
    assert!(app.capture_pages.dialog.is_none());
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("Demonstration")
    );
    std::fs::remove_file(file).unwrap();
}
#[test]
fn leaving_capture_stops_the_backend_and_normal_close_requires_export_or_explicit_discard() {
    let mut app = DesktopApp::demo();
    app.begin_capture(HEADSET_ID, 0).unwrap();
    app.poll_capture_tools(900);
    app.navigate(Route::Page(RailPage::Devices));
    assert!(!app.capture.active());
    assert!(app.capture.has_unsaved());
    assert!(app.guard_capture_close());
    assert_eq!(app.route, Route::Capture(HEADSET_ID));
    assert!(app.capture_pages.dialog.is_some());
    app.capture.discard_completed().unwrap();
    assert!(!app.guard_capture_close());
}
#[test]
fn cancelled_recording_retains_a_previous_exported_capture_and_never_opens_an_export() {
    let mut app = DesktopApp::demo();
    app.begin_capture(HEADSET_ID, 0).unwrap();
    app.poll_capture_tools(100);
    app.cancel_capture();
    assert!(!app.capture.active());
    assert!(app.capture.document().is_none());
    assert!(app.capture_pages.dialog.is_none());
    assert_eq!(app.route, Route::Page(RailPage::Settings));
}
#[test]
fn a_start_capture_action_enters_the_running_capture_in_one_step() {
    let mut app = DesktopApp::demo();
    app.home_action(razinux_gui::ui::screens::home::HomeAction::Capture(
        HEADSET_ID,
    ));
    assert_eq!(app.route, Route::Capture(HEADSET_ID));
    assert!(app.capture.active());
    assert_eq!(app.capture.snapshot().unwrap().device, HEADSET_ID);
}

#[test]
fn normal_close_keeps_reports_due_since_the_last_regular_poll() {
    let mut app = DesktopApp::demo();
    app.begin_capture(HEADSET_ID, 0).unwrap();
    app.poll_capture_tools(100);
    assert_eq!(app.capture.snapshot().unwrap().reports.len(), 2);
    app.started = std::time::Instant::now() - std::time::Duration::from_millis(700);
    assert!(app.guard_capture_close());
    assert!(!app.capture.active());
    assert_eq!(app.capture.document().unwrap().capture.reports.len(), 10);
    assert!(app.capture.has_unsaved());
    assert!(app.capture_pages.dialog.is_some());
}

#[test]
fn navigation_keeps_reports_due_since_the_last_regular_poll() {
    let mut app = DesktopApp::demo();
    app.begin_capture(HEADSET_ID, 0).unwrap();
    app.poll_capture_tools(100);
    app.started = std::time::Instant::now() - std::time::Duration::from_millis(700);
    app.navigate(Route::Page(RailPage::Devices));
    assert_eq!(app.route, Route::Page(RailPage::Devices));
    assert!(!app.capture.active());
    assert_eq!(app.capture.document().unwrap().capture.reports.len(), 10);
    assert!(app.capture.has_unsaved());
}
