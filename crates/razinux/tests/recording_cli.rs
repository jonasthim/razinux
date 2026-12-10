use std::process::Command;

#[test]
fn help_advertises_global_input_with_consent_and_no_legacy_command() {
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("record-input --source PATH --consent"));
    assert!(!help.contains("record-keys"));
    assert!(help.contains("global input: Linux keys/buttons and raw relative motion/wheel frames"));
    assert!(help.contains("Keep the source idle and release all keys/buttons before admission."));
}

#[test]
fn legacy_record_keys_is_not_a_dispatch_alias() {
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .env_remove("XDG_RUNTIME_DIR")
        .args(["record-keys", "--source", "/never-opened", "--consent"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn incomplete_or_duplicate_consent_fails_before_connecting_to_any_service() {
    for args in [
        vec!["record-input"],
        vec!["record-input", "--source", "/dev/not-opened"],
        vec!["record-input", "--consent"],
        vec![
            "record-input",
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
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.starts_with("Recording: "));
        assert!(error.contains("--consent"));
    }
}

fn result_peer(case: &str) -> std::process::Output {
    use razinux_core::{
        ProfileId,
        ipc::*,
        recording::*,
        workspace::{
            LinuxInputEvent, LinuxInputFrame, LinuxInputSample, LinuxRelativeAxis, MacroStep,
            StepAction,
        },
    };
    use razinux_service::wire::{read_message, write_message};
    use std::{
        fs,
        io::Write,
        os::unix::{fs::DirBuilderExt, net::UnixListener},
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        },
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
    listener.set_nonblocking(true).unwrap();
    let done = Arc::new(AtomicBool::new(false));
    let cancelled = done.clone();
    let mode = case.to_owned();
    let worker = thread::spawn(move || {
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    if cancelled.load(Ordering::Acquire) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(1));
                }
                Err(error) => panic!("fixture accept: {error}"),
            }
        };
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let catalogue = ProfileId::new_v4();
        let source = ProfileId::new_v4();
        let recording = ProfileId::new_v4();
        let mut polls = 0;
        while let Some(request) = read_message::<Request>(&mut stream).unwrap() {
            let finish = matches!(request.body, RequestBody::RecordingChunk { .. });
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
                RequestBody::RecordingStart {
                    source: selected,
                    consent,
                    stop,
                } => {
                    assert_eq!(selected, source);
                    assert!(consent);
                    assert_eq!(stop, StopTrigger::Key { code: 88 });
                    ResponseBody::RecordingStarted { recording }
                }
                RequestBody::RecordingPoll { .. } => {
                    let phase = match polls {
                        0 => RecordingPhase::Waiting,
                        1 => RecordingPhase::Recording,
                        _ => RecordingPhase::Completed,
                    };
                    let steps = if polls >= 2 {
                        if mode == "count-changed" { 4 } else { 2 }
                    } else {
                        0
                    };
                    polls += 1;
                    ResponseBody::RecordingStatus(RecordingStatus {
                        id: recording,
                        phase,
                        steps,
                        reports: u64::from(steps),
                        stop: StopTrigger::Key { code: 88 },
                    })
                }
                RequestBody::RecordingChunk { offset, .. } => {
                    let steps = vec![
                        MacroStep {
                            at_us: 6,
                            action: StepAction::LinuxInputFrame(LinuxInputFrame {
                                // Synthetic CLI policy fixture using the six measured Linux axes;
                                // counts stay raw and sample times differ from report time.
                                samples: vec![
                                    LinuxInputSample {
                                        at_us: 0,
                                        event: LinuxInputEvent::Key {
                                            code: 272,
                                            down: true,
                                        },
                                    },
                                    LinuxInputSample {
                                        at_us: 1,
                                        event: LinuxInputEvent::Relative {
                                            axis: LinuxRelativeAxis::X,
                                            value: 7,
                                        },
                                    },
                                    LinuxInputSample {
                                        at_us: 2,
                                        event: LinuxInputEvent::Relative {
                                            axis: LinuxRelativeAxis::Y,
                                            value: -5,
                                        },
                                    },
                                    LinuxInputSample {
                                        at_us: 3,
                                        event: LinuxInputEvent::Relative {
                                            axis: LinuxRelativeAxis::Wheel,
                                            value: 1,
                                        },
                                    },
                                    LinuxInputSample {
                                        at_us: 4,
                                        event: LinuxInputEvent::Relative {
                                            axis: LinuxRelativeAxis::HWheel,
                                            value: -1,
                                        },
                                    },
                                    LinuxInputSample {
                                        at_us: 5,
                                        event: LinuxInputEvent::Relative {
                                            axis: LinuxRelativeAxis::WheelHighResolution,
                                            value: 15,
                                        },
                                    },
                                    LinuxInputSample {
                                        at_us: 6,
                                        event: LinuxInputEvent::Relative {
                                            axis: LinuxRelativeAxis::HWheelHighResolution,
                                            value: -40,
                                        },
                                    },
                                ],
                            }),
                        },
                        MacroStep {
                            at_us: 7,
                            action: StepAction::LinuxInputFrame(LinuxInputFrame {
                                samples: vec![LinuxInputSample {
                                    at_us: 7,
                                    event: LinuxInputEvent::Key {
                                        code: 272,
                                        down: false,
                                    },
                                }],
                            }),
                        },
                    ];
                    let payload = serde_json::to_vec(&steps).unwrap();
                    let begin = offset as usize;
                    ResponseBody::RecordingChunk {
                        recording,
                        offset,
                        total: payload.len() as u32,
                        bytes: payload[begin..(begin + RECORDING_CHUNK_BYTES).min(payload.len())]
                            .to_vec(),
                    }
                }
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
            "record-input",
            "--source",
            "/authored",
            "--consent",
            "--runtime-dir",
        ])
        .arg(&root)
        .output()
        .unwrap();
    done.store(true, Ordering::Release);
    worker.join().unwrap();
    fs::remove_dir_all(root).unwrap();
    output
}
#[test]
fn nested_input_frames_survive_complete_output_and_eof_after_last_chunk() {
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
        let progress = String::from_utf8_lossy(&output.stderr);
        assert!(progress.contains(
            "Waiting for source admission; keep the source idle and release all keys/buttons."
        ));
        assert!(progress.contains("Recording global input; press F12 to stop."));
        assert!(progress.contains("raw relative motion/wheel frames"));
        assert!(!progress.contains("Recording global keys"));
        let output: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            output,
            serde_json::json!([
                {"at_us": 6, "action": {"LinuxInputFrame": {"samples": [
                    {"at_us": 0, "event": {"kind": "key", "code": 272, "down": true}},
                    {"at_us": 1, "event": {"kind": "relative", "axis": "x", "value": 7}},
                    {"at_us": 2, "event": {"kind": "relative", "axis": "y", "value": -5}},
                    {"at_us": 3, "event": {"kind": "relative", "axis": "wheel", "value": 1}},
                    {"at_us": 4, "event": {"kind": "relative", "axis": "h_wheel", "value": -1}},
                    {"at_us": 5, "event": {"kind": "relative", "axis": "wheel_high_resolution", "value": 15}},
                    {"at_us": 6, "event": {"kind": "relative", "axis": "h_wheel_high_resolution", "value": -40}}
                ]}}},
                {"at_us": 7, "action": {"LinuxInputFrame": {"samples": [
                    {"at_us": 7, "event": {"kind": "key", "code": 272, "down": false}}
                ]}}}
            ])
        );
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

#[test]
fn invalid_record_input_arguments_describe_raw_motion_and_wheel_scope() {
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .env_remove("XDG_RUNTIME_DIR")
        .args(["record-input", "--unknown"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let usage = String::from_utf8(output.stderr).unwrap();
    assert!(usage.contains("record-input --source PATH --consent"));
    assert!(
        usage.contains("global input: Linux keys/buttons and raw relative motion/wheel frames")
    );
    assert!(usage.contains("Default F12 stops; a timer defaults to no reserved key"));
    assert!(usage.contains("No automatic save"));
    assert!(usage.contains("Keep the source idle and release all keys/buttons before admission."));
}
