use razinux_core::{mock::MOUSE_ID, settings::*, workspace::*};
use razinux_gui::{
    app::{CommitStatus, DesktopApp},
    workspace_io::{Persistence, Snapshot, StoreEvent},
};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
#[derive(Default)]
struct Control {
    events: VecDeque<StoreEvent>,
    requests: Vec<(u64, Workspace)>,
    initial_load_retries: usize,
}
struct Fake(Rc<RefCell<Control>>);
impl Persistence for Fake {
    fn poll(&mut self) -> Option<StoreEvent> {
        self.0.borrow_mut().events.pop_front()
    }
    fn commit(&mut self, g: u64, w: Workspace) -> Result<(), String> {
        self.0.borrow_mut().requests.push((g, w));
        Ok(())
    }
    fn retry_initial_load(&mut self) -> Result<(), String> {
        self.0.borrow_mut().initial_load_retries += 1;
        Ok(())
    }
    fn finish(&mut self) -> Vec<StoreEvent> {
        self.0.borrow_mut().events.drain(..).collect()
    }
}
fn setup() -> (DesktopApp, Rc<RefCell<Control>>) {
    let mut app = DesktopApp::demo();
    let c = Rc::new(RefCell::new(Control::default()));
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Loaded(Ok(Snapshot {
            generation: 1,
            workspace: app.workspace.clone(),
        })));
    app.attach_workspace_store(Box::new(Fake(c.clone())));
    app.poll_workspace();
    (app, c)
}
#[test]
fn macro_save_failure_retains_the_draft_and_success_acknowledges_only_the_committed_value() {
    let (mut app, c) = setup();
    let id = app.workspace.macros[0].id;
    app.macro_editor.select(&app.workspace, id).unwrap();
    app.macro_editor.draft.as_mut().unwrap().edited.name = "Saved macro".into();
    assert_eq!(app.save_macro().unwrap(), CommitStatus::Pending);
    assert_eq!(app.workspace.macros[0].name, "Quick buy");
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Err("disk full".into())));
    app.poll_workspace();
    assert_eq!(app.workspace.macros[0].name, "Quick buy");
    assert!(app.macro_editor.dirty());
    assert_eq!(
        app.macro_editor.draft.as_ref().unwrap().edited.name,
        "Saved macro"
    );
    app.save_macro().unwrap();
    app.macro_editor.draft.as_mut().unwrap().edited.name = "Newer edit".into();
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Ok(2)));
    app.poll_workspace();
    assert_eq!(app.workspace.macros[0].name, "Saved macro");
    assert_eq!(
        app.macro_editor
            .draft
            .as_ref()
            .unwrap()
            .saved
            .as_ref()
            .unwrap()
            .name,
        "Saved macro"
    );
    assert_eq!(
        app.macro_editor.draft.as_ref().unwrap().edited.name,
        "Newer edit"
    );
    assert!(app.macro_editor.dirty());
    assert!(app.activate_profile(app.workspace.profiles[1].id).is_err());
}
#[test]
fn macro_delete_unassigns_only_after_commit_and_does_not_apply_device_settings() {
    let (mut app, c) = setup();
    let id = app.workspace.macros[0].id;
    app.macro_editor.select(&app.workspace, id).unwrap();
    let original = app.backend.read(MOUSE_ID).unwrap();
    let before = app.workspace.clone();
    assert_eq!(app.delete_macro(id).unwrap(), CommitStatus::Pending);
    assert_eq!(app.workspace, before);
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Ok(2)));
    app.poll_workspace();
    assert!(!app.workspace.macros.iter().any(|m| m.id == id));
    app.workspace.validate().unwrap();
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), original);
    assert!(app.macro_editor.selected.is_none_or(|v| v != id));
}
#[test]
fn a_new_profile_preserves_saved_intent_after_macro_deletion_for_unvisited_devices() {
    let mut app = DesktopApp::demo();
    let id = app.workspace.macros[0].id;
    app.delete_macro(id).unwrap();
    let profile = app.workspace.active_profile.unwrap();
    let source = app
        .workspace
        .profiles
        .iter_mut()
        .find(|p| p.id == profile)
        .unwrap();
    let DeviceSettings::Mouse(settings) = source.devices.get_mut(&MOUSE_ID).unwrap() else {
        panic!()
    };
    settings.polling_hz = 4000;
    assert!(app.drafts.is_empty());
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 1000);
    app.save_current_as_profile("Preserved".into(), String::new())
        .unwrap();
    app.workspace.validate().unwrap();
    let saved = app
        .workspace
        .profiles
        .iter()
        .find(|p| p.name == "Preserved")
        .unwrap();
    assert_eq!(rate(&saved.devices[&MOUSE_ID]), 4000);
}
fn rate(s: &DeviceSettings) -> u16 {
    let DeviceSettings::Mouse(s) = s else {
        panic!()
    };
    s.polling_hz
}
#[test]
fn a_pending_or_failed_commit_never_publishes_the_candidate() {
    let (mut app, c) = setup();
    let before = app.workspace.clone();
    let id = before.profiles[0].id;
    assert_eq!(
        app.edit_workspace(WorkspaceEdit::RenameProfile {
            id,
            name: "Work".into(),
            description: String::new()
        })
        .unwrap(),
        CommitStatus::Pending
    );
    assert!(app.workspace_busy());
    assert_eq!(app.workspace, before);
    assert_eq!(c.borrow().requests[0].1.profiles[0].name, "Work");
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Err("disk full".into())));
    app.poll_workspace();
    assert!(!app.workspace_busy());
    assert_eq!(app.workspace, before);
    assert!(
        app.notices
            .items
            .iter()
            .any(|n| n.message.contains("disk full"))
    );
}
#[test]
fn save_waits_for_durability_before_acknowledging_the_draft_or_applying() {
    use razinux_gui::ui::{screens::mouse_edit::MouseEdit, state::*};
    let (mut app, c) = setup();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Performance));
    app.mouse_edit(MOUSE_ID, MouseEdit::Polling(4000)).unwrap();
    let before = app.workspace.clone();
    assert_eq!(
        app.save_device_to_profile(MOUSE_ID).unwrap(),
        CommitStatus::Pending
    );
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 1000);
    assert_eq!(app.workspace, before);
    assert!(app.mouse_edit(MOUSE_ID, MouseEdit::Polling(8000)).is_err());
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Err("save failed".into())));
    app.poll_workspace();
    assert_eq!(app.workspace, before);
    assert_eq!(rate(&app.drafts[&MOUSE_ID].edited), 4000);
    assert_ne!(app.drafts[&MOUSE_ID].dock(true), DockState::Hidden);
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 1000);
    assert_eq!(
        app.save_device_to_profile(MOUSE_ID).unwrap(),
        CommitStatus::Pending
    );
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Ok(2)));
    app.poll_workspace();
    assert_eq!(rate(&app.workspace.profiles[0].devices[&MOUSE_ID]), 4000);
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 4000);
    assert_eq!(app.drafts[&MOUSE_ID].dock(true), DockState::Hidden);
}
#[test]
fn activation_does_not_apply_before_commit_and_rejects_an_unexpected_generation() {
    let (mut app, c) = setup();
    let before = app.workspace.clone();
    let id = app.workspace.profiles[1].id;
    assert_eq!(app.activate_profile(id).unwrap(), CommitStatus::Pending);
    assert_eq!(app.workspace, before);
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 1000);
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Ok(9)));
    app.poll_workspace();
    assert_eq!(app.workspace, before);
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 1000);
    assert!(
        app.notices
            .items
            .iter()
            .any(|n| n.message.contains("generation"))
    );
}
#[test]
fn an_empty_persisted_workspace_does_not_seed_demo_profiles_again() {
    let mut app = DesktopApp::demo();
    let c = Rc::new(RefCell::new(Control::default()));
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Loaded(Ok(Snapshot {
            generation: 2,
            workspace: Workspace::default(),
        })));
    app.attach_workspace_store(Box::new(Fake(c.clone())));
    app.poll_workspace();
    assert!(app.workspace.profiles.is_empty());
    assert_eq!(app.workspace.active_profile, None);
    assert!(c.borrow().requests.is_empty());
}

#[test]
fn a_durable_offline_save_keeps_intent_and_reports_the_failed_application() {
    use razinux_gui::ui::{screens::mouse_edit::MouseEdit, state::*};
    let (mut app, c) = setup();
    let mut b = razinux_core::mock::MockBackend::new();
    b.set_connected(MOUSE_ID, false).unwrap();
    app.backend = Box::new(b);
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Performance));
    app.mouse_edit(MOUSE_ID, MouseEdit::Polling(4000)).unwrap();
    app.save_device_to_profile(MOUSE_ID).unwrap();
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Ok(2)));
    app.poll_workspace();
    assert_eq!(rate(&app.workspace.profiles[0].devices[&MOUSE_ID]), 4000);
    assert!(
        app.notices
            .items
            .iter()
            .any(|n| n.kind == NoticeKind::Failure && n.message == "Device not connected")
    );
}
#[test]
fn activation_keeps_the_current_device_page_populated() {
    use razinux_gui::ui::state::*;
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Performance));
    let id = app.workspace.profiles[1].id;
    app.activate_profile(id).unwrap();
    assert_eq!(
        app.route,
        Route::Device(MOUSE_ID, DeviceSection::Performance)
    );
    assert_eq!(rate(&app.drafts[&MOUSE_ID].edited), 4000);
}

#[test]
fn a_committed_earlier_draft_does_not_apply_or_erase_newer_edits() {
    use razinux_gui::ui::{screens::mouse_edit::MouseEdit, state::*};
    let (mut app, c) = setup();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Performance));
    app.mouse_edit(MOUSE_ID, MouseEdit::Polling(4000)).unwrap();
    app.save_device_to_profile(MOUSE_ID).unwrap();
    let DeviceSettings::Mouse(s) = &mut app.drafts.get_mut(&MOUSE_ID).unwrap().edited else {
        panic!()
    };
    s.polling_hz = 8000;
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Ok(2)));
    app.poll_workspace();
    assert_eq!(rate(&app.workspace.profiles[0].devices[&MOUSE_ID]), 4000);
    assert_eq!(rate(&app.drafts[&MOUSE_ID].edited), 8000);
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 1000);
    assert_ne!(app.drafts[&MOUSE_ID].dock(true), DockState::Hidden);
    assert!(app.workspace_error().is_some());
}
#[test]
fn storage_worker_loss_keeps_the_workspace_and_unsaved_draft() {
    use razinux_gui::ui::{screens::mouse_edit::MouseEdit, state::*};
    let (mut app, c) = setup();
    let before = app.workspace.clone();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Performance));
    app.mouse_edit(MOUSE_ID, MouseEdit::Polling(4000)).unwrap();
    app.save_device_to_profile(MOUSE_ID).unwrap();
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Stopped("worker stopped".into()));
    app.poll_workspace();
    assert_eq!(app.workspace, before);
    assert_eq!(rate(&app.drafts[&MOUSE_ID].edited), 4000);
    assert_eq!(rate(&app.backend.read(MOUSE_ID).unwrap()), 1000);
    assert!(!app.workspace_busy());
    assert!(app.save_device_to_profile(MOUSE_ID).is_err());
}

#[test]
fn a_failed_new_profile_save_keeps_the_old_profile_and_owned_preview_until_retry() {
    use razinux_gui::ui::{screens::mouse_edit::LightingEdit, state::*};
    let (mut app, c) = setup();
    let before = app.workspace.clone();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
    let zones = app.drafts[&MOUSE_ID]
        .edited
        .lighting()
        .zones
        .iter()
        .map(|z| z.zone.clone())
        .collect::<Vec<_>>();
    app.lighting_edit(MOUSE_ID, &zones, LightingEdit::Colour([1, 2, 3]))
        .unwrap();
    app.save_current_as_profile("Work".into(), String::new())
        .unwrap();
    assert_eq!(app.workspace, before);
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Err("disk full".into())));
    app.poll_workspace();
    assert_eq!(app.workspace, before);
    assert!(app.drafts[&MOUSE_ID].has_preview());
    app.save_current_as_profile("Work".into(), String::new())
        .unwrap();
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Committed(Ok(2)));
    app.poll_workspace();
    assert_eq!(app.workspace.profiles.len(), 4);
    assert_eq!(
        app.workspace.active_profile,
        Some(app.workspace.profiles[3].id)
    );
    assert!(!app.drafts[&MOUSE_ID].has_preview());
    assert_eq!(app.drafts[&MOUSE_ID].dock(true), DockState::Hidden);
}
#[test]
fn profile_application_retains_all_results_beyond_the_toast_limit() {
    use razinux_core::ProfileId;
    let mut app = DesktopApp::demo();
    let settings = app.workspace.profiles[0].devices[&MOUSE_ID].clone();
    for index in 0..5 {
        app.workspace.profiles[0]
            .devices
            .insert(ProfileId::from_u128(900 + index), settings.clone());
    }
    let id = app.workspace.profiles[0].id;
    app.activate_profile(id).unwrap();
    let report = app.profile_application.as_ref().unwrap();
    assert_eq!(report.outcomes.len(), 8);
    assert_eq!(
        report.outcomes.iter().filter(|(_, r)| r.is_err()).count(),
        5
    );
    assert!(app.workspace_error().is_some());
}

#[test]
fn rescan_retries_only_initial_failure_and_never_reloads_a_previously_loaded_workspace() {
    use razinux_gui::ui::screens::home::HomeAction;
    let mut app = DesktopApp::demo();
    let c = Rc::new(RefCell::new(Control::default()));
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Loaded(Err("outdated resident".into())));
    app.attach_workspace_store(Box::new(Fake(c.clone())));
    app.poll_workspace();
    app.home_action(HomeAction::Rescan);
    assert_eq!(c.borrow().initial_load_retries, 1);
    assert!(app.workspace_busy());
    app.home_action(HomeAction::Rescan);
    assert_eq!(
        c.borrow().initial_load_retries,
        1,
        "pending retry must not be queued twice"
    );
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Loaded(Ok(Snapshot {
            generation: 1,
            workspace: app.workspace.clone(),
        })));
    app.poll_workspace();
    c.borrow_mut()
        .events
        .push_back(StoreEvent::Stopped("resident replaced".into()));
    app.poll_workspace();
    let workspace = app.workspace.clone();
    app.home_action(HomeAction::Rescan);
    assert_eq!(
        c.borrow().initial_load_retries,
        1,
        "already loaded intent needs explicit reopen rather than replacement"
    );
    assert!(!app.workspace_busy());
    assert_eq!(app.workspace, workspace);
    assert!(app.workspace_error().is_some());
}
