use razinux_core::{
    ProfileId,
    ipc::*,
    recording::*,
    workspace::{LinuxInputEvent, LinuxInputFrame, LinuxInputSample, MacroStep, StepAction},
};
use razinux_service::wire::{read_message, write_message};
use std::{
    fs, io,
    os::unix::{
        fs::{DirBuilderExt, PermissionsExt},
        net::UnixListener,
    },
    process::{Command, Output},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
fn timed(args: &[&str]) -> (Output, Option<StopTrigger>, bool) {
    let root = std::env::temp_dir().join(format!("rz-timed-{}", ProfileId::new_v4()));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(root.join("razinux"))
        .unwrap();
    let listener = UnixListener::bind(root.join("razinux/session.sock")).unwrap();
    listener.set_nonblocking(true).unwrap();
    fs::set_permissions(
        root.join("razinux/session.sock"),
        fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    let done = Arc::new(AtomicBool::new(false));
    let cancelled = done.clone();
    let seen = Arc::new(Mutex::new((None, false)));
    let observation = seen.clone();
    let worker = thread::spawn(move || {
        let mut socket = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    if cancelled.load(Ordering::Acquire) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(1));
                }
                Err(e) => panic!("fixture accept: {e}"),
            }
        };
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let catalogue = ProfileId::new_v4();
        let source = ProfileId::new_v4();
        let id = ProfileId::new_v4();
        let mut stop = StopTrigger::Key { code: 88 };
        let mut stopping = false;
        for _ in 0..50 {
            let Ok(Some(request)) = read_message::<Request>(&mut socket) else {
                break;
            };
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
                    stop: configured, ..
                } => {
                    stop = configured;
                    observation.lock().unwrap().0 = Some(stop);
                    ResponseBody::RecordingStarted { recording: id }
                }
                RequestBody::RecordingPoll { .. } => {
                    ResponseBody::RecordingStatus(RecordingStatus {
                        id,
                        phase: if stopping {
                            RecordingPhase::Completed
                        } else {
                            RecordingPhase::Recording
                        },
                        steps: if stopping { 2 } else { 0 },
                        stop,
                    })
                }
                RequestBody::RecordingStop { .. } => {
                    stopping = true;
                    observation.lock().unwrap().1 = true;
                    ResponseBody::RecordingStatus(RecordingStatus {
                        id,
                        phase: RecordingPhase::Stopping,
                        steps: 0,
                        stop,
                    })
                }
                RequestBody::RecordingChunk { offset, .. } => {
                    let steps = vec![
                        MacroStep {
                            at_us: 0,
                            action: StepAction::LinuxInputFrame(LinuxInputFrame {
                                samples: vec![LinuxInputSample {
                                    at_us: 0,
                                    event: LinuxInputEvent::Key {
                                        code: 88,
                                        down: true,
                                    },
                                }],
                            }),
                        },
                        MacroStep {
                            at_us: 7,
                            action: StepAction::LinuxInputFrame(LinuxInputFrame {
                                samples: vec![LinuxInputSample {
                                    at_us: 7,
                                    event: LinuxInputEvent::Key {
                                        code: 88,
                                        down: false,
                                    },
                                }],
                            }),
                        },
                    ];
                    let payload = serde_json::to_vec(&steps).unwrap();
                    let begin = offset as usize;
                    ResponseBody::RecordingChunk {
                        recording: id,
                        offset,
                        total: payload.len() as u32,
                        bytes: payload[begin..(begin + RECORDING_CHUNK_BYTES).min(payload.len())]
                            .to_vec(),
                    }
                }
                _ => panic!("unexpected timed fixture operation"),
            };
            if write_message(
                &mut socket,
                &Response {
                    version: VERSION,
                    request_id: request.request_id,
                    body,
                },
            )
            .is_err()
            {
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
        .args(args)
        .output()
        .unwrap();
    done.store(true, Ordering::Release);
    worker.join().unwrap();
    let recorded = *seen.lock().unwrap();
    fs::remove_dir_all(root).unwrap();
    (output, recorded.0, recorded.1)
}
#[test]
fn timer_requests_external_completion_and_records_f12_with_no_reserved_key() {
    for (args, expected) in [
        (vec!["--stop-after-ms", "1"], StopTrigger::External {}),
        (
            vec!["--stop-after-ms", "1", "--stop-key", "none"],
            StopTrigger::External {},
        ),
        (
            vec!["--stop-after-ms", "1", "--stop-key", "272"],
            StopTrigger::Key { code: 272 },
        ),
    ] {
        let (output, configured, stopped) = timed(&args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(configured, Some(expected));
        assert!(stopped);
        let steps: Vec<MacroStep> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(steps.len(), 2);
        let StepAction::LinuxInputFrame(frame) = &steps[0].action else {
            panic!("lost frame")
        };
        assert_eq!(
            frame.samples[0].event,
            LinuxInputEvent::Key {
                code: 88,
                down: true
            }
        );
        let progress = String::from_utf8_lossy(&output.stderr);
        assert!(progress.contains("Stopping"));
        if expected == (StopTrigger::External {}) {
            assert!(progress.contains("Recording global input; timed Stop is enabled."));
        } else {
            assert!(progress.contains("Recording global input; Linux code 272 stops."));
        }
    }
}
#[test]
fn invalid_timer_and_trigger_arguments_fail_before_connecting() {
    for extra in [
        vec!["--stop-after-ms", "0"],
        vec!["--stop-after-ms", "86400001"],
        vec!["--stop-after-ms", "18446744073709551615"],
        vec!["--stop-after-ms", "-1"],
        vec!["--stop-after-ms", "1", "--stop-after-ms", "2"],
        vec!["--stop-key", "none"],
        vec!["--stop-key", "0"],
        vec!["--stop-key", "768"],
        vec!["--stop-key", "88", "--stop-key", "89"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
            .env_remove("XDG_RUNTIME_DIR")
            .args(["record-input", "--source", "/never-opened", "--consent"])
            .args(extra)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.starts_with("Recording: "));
        assert!(error.contains("--stop-after-ms"));
    }
}
