use razinux_core::{ProfileId, ipc::ForegroundProfile, workspace::*};
use razinux_service::{
    session::{Client, ForegroundSample, Server, Shutdown},
    workspace_repository::{MAX_DOCUMENT, Repository, encode_workspace},
};
use std::{fs, os::unix::fs::DirBuilderExt, path::PathBuf, thread};
struct Running {
    root: PathBuf,
    stop: Shutdown,
    thread: Option<thread::JoinHandle<std::io::Result<()>>>,
}
impl Running {
    fn new() -> Self {
        Self::with_server(|server| server)
    }
    fn with_server(configure: impl FnOnce(Server) -> Server) -> Self {
        let root = std::env::temp_dir().join(format!("rz-transfer-{}", ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let repo = Repository::open(&root.join("workspace.sqlite3")).unwrap();
        let server = configure(Server::bind(&root).unwrap().with_workspace(repo));
        let stop = server.shutdown_handle();
        let thread = Some(thread::spawn(move || server.run()));
        Self { root, stop, thread }
    }
    fn client(&self) -> Client {
        Client::connect(&self.root).unwrap()
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.stop.stop();
        if let Some(t) = self.thread.take() {
            t.join().unwrap().unwrap();
        }
        fs::remove_dir_all(&self.root).unwrap();
    }
}
#[test]
fn native_workspace_cas_initialisation_and_conflicts_preserve_saved_intent() {
    let r = Running::new();
    let mut a = r.client();
    assert!(a.status().unwrap().workspace_ready);
    assert!(!a.status().unwrap().device_control_ready);
    assert_eq!(a.load_workspace().unwrap(), None);
    let mut w = Workspace::default();
    assert_eq!(a.save_workspace(None, &w).unwrap(), 1);
    w.app_switching = true;
    assert_eq!(a.save_workspace(Some(1), &w).unwrap(), 2);
    let loaded = a.load_workspace().unwrap().unwrap();
    assert_eq!(loaded.generation, 2);
    assert_eq!(loaded.workspace, w);
    let mut b = r.client();
    assert_eq!(
        b.save_workspace(Some(1), &Workspace::default())
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::AlreadyExists
    );
    assert_eq!(r.client().load_workspace().unwrap().unwrap(), loaded);
}
#[test]
fn a_valid_exactly_sixteen_mebibyte_workspace_round_trips_without_frame_truncation() {
    let r = Running::new();
    let id = ProfileId::new_v4();
    let mut w = Workspace {
        profiles: vec![SavedProfile {
            id,
            name: "Large".into(),
            description: String::new(),
            devices: Default::default(),
            device_names: Default::default(),
            imported_keyboards: Default::default(),
            imported_headsets: Default::default(),
            imported_mats: Default::default(),
            imported_mice: Default::default(),
            mouse_macros: Default::default(),
            mouse_keys: Default::default(),
            mouse_buttons: Default::default(),
            mouse_layer_triggers: Default::default(),
        }],
        active_profile: Some(id),
        fallback_profile: Some(id),
        ..Default::default()
    };
    let step = MacroStep {
        at_us: 0,
        action: StepAction::KeyDown(razinux_core::workspace::MacroKey::DesktopPhysical(
            "K".repeat(64),
        )),
    };
    let stride = serde_json::to_vec(&step).unwrap().len() + 1;
    for i in 0..2 {
        w.macros.push(Macro {
            id: ProfileId::new_v4(),
            name: format!("Large {i}"),
            steps: if i == 0 {
                vec![step.clone(); 65536]
            } else {
                vec![]
            },
            run: RunMode::Once,
            speed_pct: 100,
            keep_delays: true,
        });
    }
    let base = encode_workspace(&w).unwrap().len();
    let count = (MAX_DOCUMENT - base) / stride - 1;
    assert!(count < 65536);
    w.macros[1].steps = vec![step; count];
    let remaining = MAX_DOCUMENT - encode_workspace(&w).unwrap().len();
    assert!(remaining <= 512);
    w.profiles[0].description = "x".repeat(remaining);
    w.validate().unwrap();
    assert_eq!(encode_workspace(&w).unwrap().len(), MAX_DOCUMENT);
    assert_eq!(r.client().save_workspace(None, &w).unwrap(), 1);
    let loaded = r.client().load_workspace().unwrap().unwrap();
    assert_eq!(loaded.generation, 1);
    assert_eq!(loaded.workspace, w);
}

fn raw(r: &Running) -> std::os::unix::net::UnixStream {
    let s = std::os::unix::net::UnixStream::connect(r.root.join("razinux/session.sock")).unwrap();
    s.set_read_timeout(Some(std::time::Duration::from_secs(15)))
        .unwrap();
    s
}
fn exchange(
    s: &mut std::os::unix::net::UnixStream,
    body: razinux_core::ipc::RequestBody,
) -> razinux_core::ipc::ResponseBody {
    use razinux_core::ipc::*;
    use razinux_service::wire::*;
    write_message(
        s,
        &Request {
            version: VERSION,
            request_id: 17,
            body,
        },
    )
    .unwrap();
    let reply: Response = read_message(s).unwrap().unwrap();
    assert_eq!(reply.request_id, 17);
    assert_eq!(reply.version, VERSION);
    reply.body
}
fn begin_upload(
    s: &mut std::os::unix::net::UnixStream,
    expected: Option<u64>,
    length: u32,
) -> ProfileId {
    use razinux_core::ipc::*;
    match exchange(s, RequestBody::WorkspaceBeginWrite { expected, length }) {
        ResponseBody::WorkspaceWriteStarted { transfer, .. } => transfer,
        other => panic!("{other:?}"),
    }
}
#[test]
fn a_frozen_read_retains_its_generation_while_another_peer_commits() {
    use razinux_core::ipc::*;
    let r = Running::new();
    let original = Workspace::default();
    r.client().save_workspace(None, &original).unwrap();
    let mut reader = raw(&r);
    let (id, generation, length) = match exchange(&mut reader, RequestBody::WorkspaceBeginRead) {
        ResponseBody::WorkspaceReadStarted {
            transfer,
            generation,
            length,
        } => (transfer, generation, length),
        other => panic!("{other:?}"),
    };
    assert_eq!(generation, 1);
    let mut updated = original.clone();
    updated.app_switching = true;
    r.client().save_workspace(Some(1), &updated).unwrap();
    let bytes = match exchange(
        &mut reader,
        RequestBody::WorkspaceRead {
            transfer: id,
            offset: 0,
        },
    ) {
        ResponseBody::WorkspaceChunk { bytes, .. } => bytes,
        other => panic!("{other:?}"),
    };
    assert_eq!(bytes.len(), length as usize);
    assert_eq!(
        razinux_service::workspace_repository::decode_workspace(&bytes).unwrap(),
        original
    );
    assert_eq!(
        r.client().load_workspace().unwrap().unwrap().workspace,
        updated
    );
}
#[test]
fn transfer_capacity_abort_and_disconnect_release_buffers_without_initialising_storage() {
    use razinux_core::ipc::*;
    let r = Running::new();
    let mut a = raw(&r);
    let mut b = raw(&r);
    let mut c = raw(&r);
    let ta = begin_upload(&mut a, None, 10);
    let tb = begin_upload(&mut b, None, 10);
    assert!(matches!(
        exchange(
            &mut c,
            RequestBody::WorkspaceBeginWrite {
                expected: None,
                length: 10
            }
        ),
        ResponseBody::Error {
            code: ErrorCode::Busy,
            ..
        }
    ));
    assert!(matches!(
        exchange(&mut a, RequestBody::WorkspaceAbort { transfer: ta }),
        ResponseBody::WorkspaceAborted
    ));
    let tc = begin_upload(&mut c, None, 10);
    assert!(matches!(
        exchange(&mut c, RequestBody::WorkspaceAbort { transfer: tc }),
        ResponseBody::WorkspaceAborted
    ));
    assert!(matches!(
        exchange(&mut b, RequestBody::WorkspaceAbort { transfer: tb }),
        ResponseBody::WorkspaceAborted
    ));
    // EOF drops an incomplete upload. It must not consume a transfer slot forever.
    let _ = begin_upload(&mut a, None, 10);
    drop(a);
    let _ = begin_upload(&mut b, None, 10);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let tc = loop {
        match exchange(
            &mut c,
            RequestBody::WorkspaceBeginWrite {
                expected: None,
                length: 10,
            },
        ) {
            ResponseBody::WorkspaceWriteStarted { transfer, .. } => break transfer,
            ResponseBody::Error {
                code: ErrorCode::Busy,
                ..
            } if std::time::Instant::now() < until => {
                std::thread::sleep(std::time::Duration::from_millis(5))
            }
            other => panic!("{other:?}"),
        }
    };
    exchange(&mut c, RequestBody::WorkspaceAbort { transfer: tc });
    drop(b);
    drop(c);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match r.client().load_workspace() {
            Ok(None) => break,
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    && std::time::Instant::now() < until =>
            {
                std::thread::sleep(std::time::Duration::from_millis(5))
            }
            other => panic!("{other:?}"),
        }
    }
}
#[test]
fn invalid_chunks_and_incomplete_uploads_preserve_the_previous_snapshot() {
    use razinux_core::ipc::*;
    use razinux_service::session::CHUNK_BYTES;
    let r = Running::new();
    let original = Workspace::default();
    r.client().save_workspace(None, &original).unwrap();
    for fault in 0..5 {
        let mut s = raw(&r);
        let transfer = begin_upload(&mut s, Some(1), 10);
        let body = match fault {
            0 => RequestBody::WorkspaceWrite {
                transfer,
                offset: 1,
                bytes: vec![0],
            },
            1 => RequestBody::WorkspaceWrite {
                transfer,
                offset: 0,
                bytes: vec![0; CHUNK_BYTES + 1],
            },
            2 => RequestBody::WorkspaceWrite {
                transfer: ProfileId::new_v4(),
                offset: 0,
                bytes: vec![0],
            },
            3 => RequestBody::WorkspaceWrite {
                transfer,
                offset: 0,
                bytes: vec![],
            },
            _ => RequestBody::WorkspaceCommit { transfer },
        };
        assert!(matches!(exchange(&mut s, body), ResponseBody::Error { .. }));
        assert!(matches!(
            exchange(&mut s, RequestBody::WorkspaceCommit { transfer }),
            ResponseBody::Error { .. }
        ));
        let loaded = r.client().load_workspace().unwrap().unwrap();
        assert_eq!(loaded.generation, 1);
        assert_eq!(loaded.workspace, original);
    }
    let mut s = raw(&r);
    assert!(matches!(
        exchange(
            &mut s,
            RequestBody::WorkspaceBeginWrite {
                expected: Some(1),
                length: MAX_DOCUMENT as u32 + 1
            }
        ),
        ResponseBody::Error {
            code: ErrorCode::Limit,
            ..
        }
    ));
}
#[test]
fn duplicate_keys_and_invalid_documents_never_commit() {
    use razinux_core::ipc::*;
    use razinux_service::session::CHUNK_BYTES;
    let r = Running::new();
    let original = Workspace::default();
    r.client().save_workspace(None, &original).unwrap();
    let valid = String::from_utf8(encode_workspace(&original).unwrap()).unwrap();
    let duplicate = valid.replacen(
        "\"format\":",
        "\"format\":\"razinux-workspace\",\"format\":",
        1,
    );
    let mut unsupported: serde_json::Value = serde_json::from_str(&valid).unwrap();
    unsupported["version"] = serde_json::json!(99);
    for bytes in [
        duplicate.into_bytes(),
        b"not json".to_vec(),
        serde_json::to_vec(&unsupported).unwrap(),
    ] {
        let mut s = raw(&r);
        let transfer = begin_upload(&mut s, Some(1), bytes.len() as u32);
        for (offset, chunk) in bytes.chunks(CHUNK_BYTES).enumerate() {
            assert!(matches!(
                exchange(
                    &mut s,
                    RequestBody::WorkspaceWrite {
                        transfer,
                        offset: (offset * CHUNK_BYTES) as u32,
                        bytes: chunk.to_vec()
                    }
                ),
                ResponseBody::WorkspaceOffset { .. }
            ));
        }
        assert!(matches!(
            exchange(&mut s, RequestBody::WorkspaceCommit { transfer }),
            ResponseBody::Error { .. }
        ));
        assert_eq!(r.client().load_workspace().unwrap().unwrap().generation, 1);
    }
}

#[test]
fn corrupt_saved_documents_are_storage_failures_and_are_never_reseeded() {
    let r = Running::new();
    r.client()
        .save_workspace(None, &Workspace::default())
        .unwrap();
    let path = r.root.join("workspace.sqlite3");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute("UPDATE workspace_snapshot SET document='not json'", [])
        .unwrap();
    drop(db);
    let before = fs::read(&path).unwrap();
    assert_eq!(
        r.client().load_workspace().unwrap_err().kind(),
        std::io::ErrorKind::Other
    );
    assert_eq!(
        r.client()
            .save_workspace(Some(1), &Workspace::default())
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::Other
    );
    assert_eq!(fs::read(path).unwrap(), before);
}

#[test]
fn the_resident_resolves_saved_rules_without_a_gui_and_clears_lost_focus() {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicU8, Ordering},
        },
        time::{Duration, Instant},
    };

    let observing = Arc::new(AtomicBool::new(false));
    let focus = Arc::new(AtomicU8::new(0));
    let observed = observing.clone();
    let sample = focus.clone();
    let resident = Running::with_server(move |server| {
        server
            .with_foreground_reader(move |enabled| {
                observed.store(enabled, Ordering::Release);
                match sample.load(Ordering::Acquire) {
                    0 => ForegroundSample::Waiting,
                    1 => ForegroundSample::Focused(Some("Fixture.Editor".into())),
                    2 => ForegroundSample::Focused(None),
                    _ => ForegroundSample::Unavailable,
                }
            })
            .unwrap()
    });
    let mut client = resident.client();
    let mut wait_for = |expected| {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let status = client.observe_foreground_profile(None).unwrap();
            if status == expected {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "Expected {expected:?}; got {status:?}"
            );
            thread::sleep(Duration::from_millis(20));
        }
    };
    wait_for(ForegroundProfile::Disabled);
    assert!(!observing.load(Ordering::Acquire));

    let desktop = ProfileId::new_v4();
    let editor = ProfileId::new_v4();
    let mut workspace = Workspace {
        profiles: [(desktop, "Desktop"), (editor, "Editor")]
            .into_iter()
            .map(|(id, name)| SavedProfile {
                id,
                name: name.into(),
                description: String::new(),
                devices: Default::default(),
                device_names: Default::default(),
                imported_keyboards: Default::default(),
                imported_headsets: Default::default(),
                imported_mats: Default::default(),
                imported_mice: Default::default(),
                mouse_macros: Default::default(),
                mouse_keys: Default::default(),
                mouse_buttons: Default::default(),
                mouse_layer_triggers: Default::default(),
            })
            .collect(),
        active_profile: Some(desktop),
        fallback_profile: Some(desktop),
        app_switching: true,
        ..Workspace::default()
    };
    let mut writer = resident.client();
    let generation = writer.save_workspace(None, &workspace).unwrap();
    wait_for(ForegroundProfile::NoEnabledRules);
    assert!(!observing.load(Ordering::Acquire));

    workspace.rules.push(AppRule {
        id: ProfileId::new_v4(),
        label: "Editor".into(),
        window_class: "Fixture.*".into(),
        profile: editor,
        enabled: true,
    });
    let generation = writer.save_workspace(Some(generation), &workspace).unwrap();
    focus.store(1, Ordering::Release);
    wait_for(ForegroundProfile::Resolved {
        profile: Some(editor),
    });
    assert!(observing.load(Ordering::Acquire));

    focus.store(2, Ordering::Release);
    wait_for(ForegroundProfile::Resolved {
        profile: Some(desktop),
    });
    focus.store(3, Ordering::Release);
    wait_for(ForegroundProfile::Unavailable);
    focus.store(1, Ordering::Release);
    wait_for(ForegroundProfile::Resolved {
        profile: Some(editor),
    });
    let snapshot = writer.load_workspace().unwrap().unwrap();
    assert_eq!(snapshot.generation, generation);
    assert_eq!(snapshot.workspace, workspace);

    workspace.rules[0].profile = desktop;
    let generation = writer.save_workspace(Some(generation), &workspace).unwrap();
    let immediately = resident.client().observe_foreground_profile(None).unwrap();
    assert!(
        immediately == ForegroundProfile::Waiting
            || immediately
                == ForegroundProfile::Resolved {
                    profile: Some(desktop)
                },
        "{immediately:?}"
    );
    wait_for(ForegroundProfile::Resolved {
        profile: Some(desktop),
    });
    let mut focused = resident.client();
    assert_eq!(
        focused
            .observe_foreground_profile(Some(generation - 1))
            .unwrap(),
        ForegroundProfile::WorkspaceChanged
    );
    assert_eq!(
        focused
            .observe_foreground_profile(Some(generation))
            .unwrap(),
        ForegroundProfile::Resolved {
            profile: Some(desktop)
        }
    );
    workspace.app_switching = false;
    writer.save_workspace(Some(generation), &workspace).unwrap();
    wait_for(ForegroundProfile::Disabled);
    assert!(!observing.load(Ordering::Acquire));
}

#[test]
fn wheel_browsing_tracks_the_active_saved_profile_and_observed_linux_class() {
    use razinux_core::{
        ipc::{ForegroundWheelBrowsing as Browsing, WheelBrowsingEntry},
        synapse4::Synapse4File,
    };
    use std::{
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicUsize, Ordering},
        },
        time::{Duration, Instant},
    };

    let classes: Vec<Option<String>> = serde_json::from_str(include_str!(
        "../../razinux/tests/fixtures/naga-v2-linux-browser-classes.json"
    ))
    .unwrap();
    let source = Synapse4File::from_bytes(include_bytes!(
        "../../razinux/tests/fixtures/naga-v2-pro-wheel.synapse4"
    ))
    .unwrap();
    let mut profile = source.draft_naga_v2_pro_profile(5).unwrap().bundle.profile;
    let profile_id = profile.id;
    let (&entry, mouse) = profile.imported_mice.first_key_value().unwrap();
    let other_entry = ProfileId::new_v4();
    let other_mouse = mouse.clone();
    let mut matching_rule = profile.clone();
    matching_rule.id = ProfileId::new_v4();
    matching_rule.name = "Other profile".into();
    let rule_target = matching_rule.id;

    let focus = Arc::new(AtomicUsize::new(0));
    let observing = Arc::new(AtomicBool::new(false));
    let resident = Running::with_server(|server| {
        let focus = focus.clone();
        let observing = observing.clone();
        let classes = classes.clone();
        server
            .with_foreground_reader(move |enabled| {
                observing.store(enabled, Ordering::Release);
                match focus.load(Ordering::Acquire) {
                    index @ 0..=3 => ForegroundSample::Focused(classes[index].clone()),
                    4 => ForegroundSample::Waiting,
                    _ => ForegroundSample::Unavailable,
                }
            })
            .unwrap()
    });
    let mut reader = resident.client();
    let mut writer = resident.client();
    let mut wait_browsing = |expected| {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let actual = reader.observe_foreground_wheel_browsing(None).unwrap();
            if actual == expected {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "Expected {expected:?}; got {actual:?}"
            );
            thread::sleep(Duration::from_millis(20));
        }
    };
    let resolved = |entries: &[(ProfileId, bool)]| {
        let mut entries: Vec<_> = entries
            .iter()
            .map(|&(entry, browsing)| WheelBrowsingEntry { entry, browsing })
            .collect();
        entries.sort_by_key(|item| item.entry);
        Browsing::Resolved {
            profile: profile_id,
            entries,
        }
    };

    wait_browsing(Browsing::Inactive);
    let mut workspace = Workspace {
        active_profile: Some(profile_id),
        fallback_profile: Some(profile_id),
        profiles: vec![profile.clone(), matching_rule],
        ..Workspace::default()
    };
    let generation = writer.save_workspace(None, &workspace).unwrap();
    wait_browsing(resolved(&[(entry, false)]));
    assert!(!observing.load(Ordering::Acquire));

    profile.imported_mice.insert(other_entry, other_mouse);
    for (id, index) in [(entry, 0), (other_entry, 2)] {
        profile
            .imported_mice
            .get_mut(&id)
            .unwrap()
            .naga_v2_wheel
            .as_mut()
            .unwrap()
            .add_browsing_window_class(classes[index].as_deref().unwrap())
            .unwrap();
    }
    workspace.profiles[0] = profile;
    let generation = writer.save_workspace(Some(generation), &workspace).unwrap();
    wait_browsing(resolved(&[(entry, true), (other_entry, false)]));
    assert!(observing.load(Ordering::Acquire));
    assert_eq!(
        writer.observe_foreground_profile(None).unwrap(),
        ForegroundProfile::Disabled
    );
    focus.store(1, Ordering::Release);
    wait_browsing(resolved(&[(entry, false), (other_entry, false)]));
    focus.store(2, Ordering::Release);
    wait_browsing(resolved(&[(entry, false), (other_entry, true)]));
    focus.store(3, Ordering::Release);
    wait_browsing(resolved(&[(entry, false), (other_entry, false)]));
    focus.store(4, Ordering::Release);
    wait_browsing(Browsing::Waiting);
    focus.store(5, Ordering::Release);
    wait_browsing(Browsing::Unavailable);

    workspace.app_switching = true;
    workspace.rules.push(AppRule {
        id: ProfileId::new_v4(),
        label: "Focused app".into(),
        window_class: classes[0].clone().unwrap(),
        profile: rule_target,
        enabled: true,
    });
    focus.store(0, Ordering::Release);
    let new_generation = writer.save_workspace(Some(generation), &workspace).unwrap();
    wait_browsing(resolved(&[(entry, true), (other_entry, false)]));
    assert_eq!(
        writer.observe_foreground_profile(None).unwrap(),
        ForegroundProfile::Resolved {
            profile: Some(rule_target)
        }
    );
    assert_eq!(
        writer
            .observe_foreground_wheel_browsing(Some(generation))
            .unwrap(),
        Browsing::WorkspaceChanged
    );
    assert_eq!(
        writer.load_workspace().unwrap().unwrap().workspace,
        workspace
    );
    assert!(!writer.status().unwrap().device_control_ready);

    workspace.app_switching = false;
    for mouse in workspace.profiles[0].imported_mice.values_mut() {
        mouse
            .naga_v2_wheel
            .as_mut()
            .unwrap()
            .browsing_window_classes
            .clear();
    }
    let generation = writer
        .save_workspace(Some(new_generation), &workspace)
        .unwrap();
    wait_browsing(resolved(&[(entry, false), (other_entry, false)]));
    assert!(!observing.load(Ordering::Acquire));
    workspace.active_profile = Some(rule_target);
    writer.save_workspace(Some(generation), &workspace).unwrap();
    wait_browsing(Browsing::Resolved {
        profile: rule_target,
        entries: vec![WheelBrowsingEntry {
            entry,
            browsing: false,
        }],
    });
}
