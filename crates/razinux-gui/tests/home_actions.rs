use razinux_core::{
    backend::*,
    mock::{MOUSE_ID, MockBackend},
};
use razinux_gui::{
    app::DesktopApp,
    ui::{screens::home::HomeAction, state::NoticeKind},
};
#[test]
fn rescan_reports_the_current_connected_count() {
    let mut backend = MockBackend::new();
    backend.set_connected(MOUSE_ID, false).unwrap();
    let mut app = DesktopApp::demo();
    app.backend = Box::new(backend);
    app.home_action(HomeAction::Rescan);
    let notice = app.notices.items.last().expect("scan result notice");
    assert_eq!(notice.kind, NoticeKind::Information);
    assert_eq!(notice.message, "2 devices connected");
    assert!(app.drafts.is_empty());
}
#[test]
fn check_again_replaces_a_failed_check_with_the_backends_new_result() {
    let mut app = DesktopApp::demo();
    app.home.setup = Some(Err(BackendError::Disconnected));
    app.home_action(HomeAction::CheckAgain);
    let report = app.home.setup.as_ref().unwrap().as_ref().unwrap();
    assert!(report.demonstration);
    assert_eq!(report.checks.len(), 3);
}
