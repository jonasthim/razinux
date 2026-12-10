use std::process::Command;
#[test]
fn incomplete_or_duplicate_consent_fails_before_connecting_to_any_service() {
    for args in [
        vec!["record-keys"],
        vec!["record-keys", "--source", "/dev/not-opened"],
        vec!["record-keys", "--consent"],
        vec![
            "record-keys",
            "--source",
            "/dev/not-opened",
            "--consent",
            "--consent",
        ],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
            .env_remove("XDG_RUNTIME_DIR")
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--consent"));
    }
}

fn result_peer(case: &str) -> std::process::Output {
    use razinux_core::{
        ProfileId,
        ipc::*,
        recording::*,
        workspace::{MacroKey, MacroStep, StepAction},
    };
    use razinux_service::wire::{read_message, write_message};
    use std::{
        fs,
        io::Write,
        os::unix::{fs::DirBuilderExt, net::UnixListener},
        thread,
        time::Duration,
    };
    let root = std::env::temp_dir().join(format!("rz-result-{}", ProfileId::new_v4()));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(root.join("razinux"))
        .unwrap();
    let listener = UnixListener::bind(root.join("razinux/session.sock")).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(
        root.join("razinux/session.sock"),
        fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    let mode = case.to_owned();
    let worker = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let catalogue = ProfileId::new_v4();
        let source = ProfileId::new_v4();
        let recording = ProfileId::new_v4();
        let mut admitted = false;
        while let Some(request) = read_message::<Request>(&mut stream).unwrap() {
            let finish = matches!(request.body, RequestBody::RecordingSteps { .. });
            let body = match request.body {
                RequestBody::RecordingSources {} => ResponseBody::RecordingSources {
                    catalogue,
                    count: 1,
                },
                RequestBody::RecordingSource { offset, .. } => ResponseBody::RecordingSource {
                    catalogue,
                    offset,
                    source: RecordingSource {
                        id: source,
                        path: b"/authored".to_vec(),
                        name: None,
                    },
                },
                RequestBody::RecordingStart { .. } => ResponseBody::RecordingStarted { recording },
                RequestBody::RecordingPoll { .. } => {
                    let phase = if admitted {
                        RecordingPhase::Completed
                    } else {
                        RecordingPhase::Recording
                    };
                    let steps = if admitted {
                        if mode == "count-changed" { 4 } else { 2 }
                    } else {
                        0
                    };
                    admitted = true;
                    ResponseBody::RecordingStatus(RecordingStatus {
                        id: recording,
                        phase,
                        steps,
                        stop: StopTrigger::Key { code: 88 },
                    })
                }
                RequestBody::RecordingSteps { offset, .. } => ResponseBody::RecordingSteps {
                    recording,
                    offset,
                    total: 2,
                    steps: vec![
                        MacroStep {
                            at_us: 0,
                            action: StepAction::KeyDown(MacroKey::LinuxEvdev(30)),
                        },
                        MacroStep {
                            at_us: 7,
                            action: StepAction::KeyUp(MacroKey::LinuxEvdev(30)),
                        },
                    ],
                },
                RequestBody::RecordingCancel { .. } => ResponseBody::RecordingCancelled {},
                _ => panic!("unexpected fixture operation"),
            };
            let response = Response {
                version: VERSION,
                request_id: request.request_id,
                body,
            };
            if finish && mode == "truncated-page" {
                let bytes = serde_json::to_vec(&response).unwrap();
                stream
                    .write_all(&(bytes.len() as u32).to_le_bytes())
                    .unwrap();
                stream.write_all(&bytes[..bytes.len() / 2]).unwrap();
                break;
            }
            write_message(&mut stream, &response).unwrap();
            if finish && mode == "closed-after-page" {
                break;
            }
        }
    });
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .args([
            "record-keys",
            "--source",
            "/authored",
            "--consent",
            "--runtime-dir",
        ])
        .arg(&root)
        .output()
        .unwrap();
    worker.join().unwrap();
    fs::remove_dir_all(root).unwrap();
    output
}
#[test]
fn a_valid_completed_draft_survives_eof_after_its_last_page() {
    for mode in ["normal", "closed-after-page"] {
        let output = result_peer(mode);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let steps: Vec<razinux_core::workspace::MacroStep> =
            serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(steps.len(), 2);
    }
}
#[test]
fn changed_completed_count_or_truncated_final_page_returns_no_draft() {
    for mode in ["count-changed", "truncated-page"] {
        let output = result_peer(mode);
        assert!(!output.status.success(), "{mode}");
        assert!(output.stdout.is_empty());
    }
}
