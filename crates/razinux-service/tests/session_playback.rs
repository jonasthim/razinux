use razinux_core::{
    ProfileId,
    ipc::{MacroPlaybackPhase, SavedTextAssignment},
    settings::Sensitivity,
    workspace::{
        ImportedMouseProfile, Macro, MacroKey, MacroStep, MouseBindingInput, MouseButtonAction,
        MouseButtonBinding, MouseButtonLayer, MouseSideplate, RunMode, SavedProfile, StepAction,
        Workspace,
    },
};
use razinux_service::{
    session::{Client, PlaybackCancel, PlaybackOutcome, Server, Shutdown},
    workspace_repository::Repository,
};
use std::{
    fs,
    io::ErrorKind,
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const SAVED_TEXT: &str = "  Ž字é 🙂\nlast  ";

struct Fixture {
    root: PathBuf,
    stop: Shutdown,
    server: Option<thread::JoinHandle<std::io::Result<()>>>,
    entered: Arc<AtomicUsize>,
    exited: Arc<AtomicUsize>,
    workspace: Workspace,
    text_assignment: SavedTextAssignment,
    pasted: Arc<AtomicUsize>,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("rz-playback-{}", ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let entered = Arc::new(AtomicUsize::new(0));
        let exited = Arc::new(AtomicUsize::new(0));
        let provider_entered = entered.clone();
        let provider_exited = exited.clone();
        let pasted = Arc::new(AtomicUsize::new(0));
        let provider_pasted = pasted.clone();
        let repository = Repository::open(&root.join("workspace.sqlite3")).unwrap();
        let server = Server::bind(&root)
            .unwrap()
            .with_workspace(repository)
            .with_macro_playback(
                move |_: ProfileId, program: Macro, cancel: &PlaybackCancel| {
                    assert_eq!(program.name, "Saved test");
                    assert_eq!(program.run, RunMode::Once);
                    assert!(matches!(
                        program.steps[0].action,
                        StepAction::KeyDown(MacroKey::LinuxEvdev(30))
                    ));
                    provider_entered.fetch_add(1, Ordering::AcqRel);
                    let until = Instant::now() + Duration::from_secs(3);
                    while !cancel.requested() {
                        assert!(
                            Instant::now() < until,
                            "sandbox provider did not see cancellation"
                        );
                        thread::sleep(Duration::from_millis(1));
                    }
                    provider_exited.fetch_add(1, Ordering::AcqRel);
                    Ok(PlaybackOutcome::Cancelled)
                },
            )
            .with_saved_text_playback(move |_, text, cancel| {
                assert!(!cancel.requested());
                assert_eq!(text, SAVED_TEXT);
                provider_pasted.fetch_add(1, Ordering::AcqRel);
                Ok(PlaybackOutcome::Completed)
            });
        let stop = server.shutdown_handle();
        let server = Some(thread::spawn(move || server.run()));
        let mut workspace = Workspace::default();
        workspace.macros.push(Macro {
            id: ProfileId::new_v4(),
            name: "Saved test".into(),
            run: RunMode::Toggle,
            speed_pct: 100,
            keep_delays: true,
            steps: vec![MacroStep {
                at_us: 0,
                action: StepAction::KeyDown(MacroKey::LinuxEvdev(30)),
            }],
        });
        let text_assignment = SavedTextAssignment {
            profile: ProfileId::new_v4(),
            device: ProfileId::new_v4(),
            input: MouseBindingInput::Side {
                plate: MouseSideplate::SixButtons,
                position: 1,
            },
            layer: MouseButtonLayer::Second,
        };
        workspace.profiles.push(SavedProfile {
            id: text_assignment.profile,
            name: "Saved text".into(),
            description: String::new(),
            devices: Default::default(),
            device_names: Default::default(),
            imported_keyboards: Default::default(),
            imported_headsets: Default::default(),
            imported_mats: Default::default(),
            imported_mice: [(
                text_assignment.device,
                ImportedMouseProfile {
                    model: "Razer Naga Pro".into(),
                    source_product_id: None,
                    sensitivity: Some(Sensitivity {
                        stages: vec![[800, 800]],
                        active: 0,
                        separate_xy: false,
                    }),
                    polling_hz: Some(500),
                    application_profile: None,
                    brightness: None,
                    smart_dimming: None,
                    quick_effect: None,
                    performance: None,
                    scroll_wheel: None,
                    naga_v2_wheel: None,
                    sensor: None,
                    target: None,
                },
            )]
            .into(),
            mouse_macros: Default::default(),
            mouse_keys: Default::default(),
            mouse_buttons: [(
                text_assignment.device,
                vec![
                    MouseButtonBinding {
                        input: text_assignment.input,
                        layer: MouseButtonLayer::Base,
                        action: MouseButtonAction::Disabled,
                        turbo: None,
                    },
                    MouseButtonBinding {
                        input: text_assignment.input,
                        layer: text_assignment.layer,
                        action: MouseButtonAction::Text(SAVED_TEXT.into()),
                        turbo: None,
                    },
                ],
            )]
            .into(),
            mouse_layer_triggers: Default::default(),
        });
        workspace.active_profile = Some(text_assignment.profile);
        workspace.fallback_profile = Some(text_assignment.profile);
        let out = Self {
            root,
            stop,
            server,
            entered,
            exited,
            workspace,
            text_assignment,
            pasted,
        };
        assert_eq!(
            out.client().save_workspace(None, &out.workspace).unwrap(),
            1
        );
        out
    }

    fn client(&self) -> Client {
        Client::connect(&self.root).unwrap()
    }

    fn macro_id(&self) -> ProfileId {
        self.workspace.macros[0].id
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.stop.stop().unwrap();
        self.server.take().unwrap().join().unwrap().unwrap();
        fs::remove_dir_all(&self.root).unwrap();
    }
}

fn wait_until(mut condition: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(2);
    while !condition() {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(1));
    }
}

fn wait_for_cancellation(client: &mut Client, job: ProfileId) {
    wait_until(|| match client.poll_macro_playback(job).unwrap() {
        MacroPlaybackPhase::Running | MacroPlaybackPhase::Stopping => false,
        MacroPlaybackPhase::Cancelled => true,
        unexpected => panic!("unexpected terminal phase {unexpected:?}"),
    });
}

#[test]
fn start_checks_consent_generation_and_peer_ownership_before_output() {
    let fixture = Fixture::new();
    let mut owner = fixture.client();
    assert_eq!(
        fixture
            .client()
            .start_macro_playback(fixture.macro_id(), 1, false)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(
        fixture
            .client()
            .start_macro_playback(fixture.macro_id(), 0, true)
            .unwrap_err()
            .kind(),
        ErrorKind::AlreadyExists
    );
    assert_eq!(fixture.entered.load(Ordering::Acquire), 0);
    let job = owner
        .start_macro_playback(fixture.macro_id(), 1, true)
        .unwrap();
    wait_until(|| fixture.entered.load(Ordering::Acquire) == 1);
    assert_eq!(
        fixture
            .client()
            .start_macro_playback(fixture.macro_id(), 1, true)
            .unwrap_err()
            .kind(),
        ErrorKind::WouldBlock
    );
    assert!(fixture.client().stop_macro_playback(job).is_err());
    assert_eq!(
        owner.poll_macro_playback(job).unwrap(),
        MacroPlaybackPhase::Running
    );
    owner.stop_macro_playback(job).unwrap();
    wait_for_cancellation(&mut owner, job);
    assert_eq!(fixture.exited.load(Ordering::Acquire), 1);
}

#[test]
fn workspace_change_and_each_socket_disconnect_cancel_the_owned_run() {
    let fixture = Fixture::new();
    let mut owner = fixture.client();
    let first = owner
        .start_macro_playback(fixture.macro_id(), 1, true)
        .unwrap();
    wait_until(|| fixture.entered.load(Ordering::Acquire) == 1);
    let mut updated = fixture.workspace.clone();
    updated.app_switching = true;
    assert_eq!(
        fixture.client().save_workspace(Some(1), &updated).unwrap(),
        2
    );
    wait_for_cancellation(&mut owner, first);
    assert_eq!(fixture.exited.load(Ordering::Acquire), 1);

    owner
        .start_macro_playback(fixture.macro_id(), 2, true)
        .unwrap();
    wait_until(|| fixture.entered.load(Ordering::Acquire) == 2);
    drop(owner);
    wait_until(|| fixture.exited.load(Ordering::Acquire) == 2);
}

#[test]
fn saved_text_uses_the_exact_binding_generation_and_shared_playback_slot() {
    let fixture = Fixture::new();
    let assignment = fixture.text_assignment;
    let wrong = SavedTextAssignment {
        layer: MouseButtonLayer::Base,
        ..assignment
    };
    assert_eq!(
        fixture
            .client()
            .start_saved_text_playback(assignment, 1, false)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData,
    );
    assert_eq!(
        fixture
            .client()
            .start_saved_text_playback(assignment, 0, true)
            .unwrap_err()
            .kind(),
        ErrorKind::AlreadyExists,
    );
    assert_eq!(
        fixture
            .client()
            .start_saved_text_playback(wrong, 1, true)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData,
    );
    assert_eq!(fixture.pasted.load(Ordering::Acquire), 0);

    let mut macro_client = fixture.client();
    let macro_job = macro_client
        .start_macro_playback(fixture.macro_id(), 1, true)
        .unwrap();
    wait_until(|| fixture.entered.load(Ordering::Acquire) == 1);
    assert_eq!(
        fixture
            .client()
            .start_saved_text_playback(assignment, 1, true)
            .unwrap_err()
            .kind(),
        ErrorKind::WouldBlock,
    );
    macro_client.stop_macro_playback(macro_job).unwrap();
    wait_for_cancellation(&mut macro_client, macro_job);

    let mut client = fixture.client();
    let text_job = client
        .start_saved_text_playback(assignment, 1, true)
        .unwrap();
    wait_until(|| match client.poll_macro_playback(text_job).unwrap() {
        MacroPlaybackPhase::Running => false,
        MacroPlaybackPhase::Completed => true,
        unexpected => panic!("unexpected terminal phase {unexpected:?}"),
    });
    assert_eq!(fixture.pasted.load(Ordering::Acquire), 1);
    assert_eq!(client.load_workspace().unwrap().unwrap().generation, 1);
}
