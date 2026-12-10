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
                        reports: if stopping { 2 } else { 0 },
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
                        reports: 0,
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

#[test]
fn idle_recording_statuses_back_off_until_timer_requests_stop() {
    // The peer accepts at most 50 operations. A busy loop would exhaust that
    // budget before a 40ms timer can Stop; idle polling must remain bounded.
    let (output, configured, stopped) = timed(&["--stop-after-ms", "40"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(configured, Some(StopTrigger::External {}));
    assert!(stopped);
}

// A protocol peer models an already-ready finite queue. It deliberately sends
// only one complete consumed native report per status, as the service does.
// This tests production CLI pacing without accessing any host input source.
fn ready_backlog(after_stop: bool, ignored: bool) -> (Output, usize) {
    use razinux_core::workspace::LinuxRelativeAxis;
    use std::time::Instant;
    const REPORTS: usize = 600;
    let root = std::env::temp_dir().join(format!("rz-backlog-{}", ProfileId::new_v4()));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(root.join("razinux"))
        .unwrap();
    let socket_path = root.join("razinux/session.sock");
    let listener = UnixListener::bind(&socket_path).unwrap();
    fs::set_permissions(&socket_path, fs::Permissions::from_mode(0o600)).unwrap();
    let worker = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let catalogue = ProfileId::new_v4();
        let source = ProfileId::new_v4();
        let id = ProfileId::new_v4();
        let stop = if after_stop {
            StopTrigger::External {}
        } else {
            StopTrigger::Key { code: 88 }
        };
        let steps: Vec<MacroStep> = (0..if ignored { 0 } else { REPORTS })
            .map(|i| MacroStep {
                at_us: i as u64 * 2 + 1,
                action: StepAction::LinuxInputFrame(LinuxInputFrame {
                    samples: vec![
                        LinuxInputSample {
                            at_us: i as u64 * 2,
                            event: LinuxInputEvent::Relative {
                                axis: LinuxRelativeAxis::X,
                                value: 7,
                            },
                        },
                        LinuxInputSample {
                            at_us: i as u64 * 2 + 1,
                            event: LinuxInputEvent::Relative {
                                axis: LinuxRelativeAxis::WheelHighResolution,
                                value: -15,
                            },
                        },
                    ],
                }),
            })
            .collect();
        let payload = serde_json::to_vec(&steps).unwrap();
        if !ignored {
            assert!(payload.len() > MAX_FRAME);
        }
        let mut consumed = 0;
        let mut stop_until = None;
        let mut first_poll = None;
        let mut chunks = 0;
        while let Ok(Some(request)) = read_message::<Request>(&mut socket) {
            // Stop's original two-second deadline never refreshes. The Recording
            // case uses the same bounded interval to expose the ready-queue cap.
            if stop_until
                .or(first_poll.filter(|_| !after_stop))
                .is_some_and(|until| Instant::now() >= until)
            {
                break;
            }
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
                    stop: configured,
                } => {
                    assert_eq!(selected, source);
                    assert!(consent);
                    assert_eq!(configured, stop);
                    ResponseBody::RecordingStarted { recording: id }
                }
                RequestBody::RecordingStop { recording } => {
                    assert_eq!(recording, id);
                    assert!(after_stop);
                    assert!(stop_until.is_none(), "Stop must not refresh its deadline");
                    stop_until = Some(Instant::now() + razinux_service::recording::STOP_TIMEOUT);
                    ResponseBody::RecordingStatus(RecordingStatus {
                        id,
                        phase: RecordingPhase::Stopping,
                        steps: 0,
                        reports: 0,
                        stop,
                    })
                }
                RequestBody::RecordingPoll { recording } => {
                    assert_eq!(recording, id);
                    first_poll.get_or_insert_with(|| {
                        Instant::now() + razinux_service::recording::STOP_TIMEOUT
                    });
                    if !after_stop || stop_until.is_some() {
                        consumed += 1;
                    }
                    ResponseBody::RecordingStatus(RecordingStatus {
                        id,
                        phase: if consumed == REPORTS {
                            RecordingPhase::Completed
                        } else if stop_until.is_some() {
                            RecordingPhase::Stopping
                        } else {
                            RecordingPhase::Recording
                        },
                        steps: if ignored { 0 } else { consumed as u32 },
                        reports: consumed as u64,
                        stop,
                    })
                }
                RequestBody::RecordingChunk { recording, offset } => {
                    assert_eq!(recording, id);
                    assert_eq!(consumed, REPORTS);
                    assert_eq!(offset as usize, chunks * RECORDING_CHUNK_BYTES);
                    chunks += 1;
                    let begin = offset as usize;
                    ResponseBody::RecordingChunk {
                        recording: id,
                        offset,
                        total: payload.len() as u32,
                        bytes: payload[begin..(begin + RECORDING_CHUNK_BYTES).min(payload.len())]
                            .to_vec(),
                    }
                }
                _ => panic!("unexpected backlog operation"),
            };
            let final_chunk = matches!(&body, ResponseBody::RecordingChunk { offset, bytes, .. } if *offset as usize + bytes.len() == payload.len());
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
            if final_chunk {
                break;
            }
        }
        chunks
    });
    let mut command = Command::new(env!("CARGO_BIN_EXE_razinux"));
    command
        .args([
            "record-input",
            "--source",
            "/authored",
            "--consent",
            "--runtime-dir",
        ])
        .arg(&root);
    if after_stop {
        command.args(["--stop-after-ms", "1"]);
    }
    let output = command.output().unwrap();
    let chunks = worker.join().unwrap();
    fs::remove_dir_all(root).unwrap();
    (output, chunks)
}

#[test]
fn ready_recording_backlog_preserves_600_reports_without_poll_sleep_cap() {
    let (output, chunks) = ready_backlog(false, false);
    assert_ready_backlog(output, chunks);
}

#[test]
fn external_stop_drains_600_reports_within_original_two_second_deadline() {
    let (output, chunks) = ready_backlog(true, false);
    assert_ready_backlog(output, chunks);
}

fn assert_ready_backlog(output: Output, chunks: usize) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        chunks > 8,
        "wide result must use multiple bounded byte chunks"
    );
    let steps: Vec<MacroStep> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(steps.len(), 600);
    for (i, step) in steps.iter().enumerate() {
        assert_eq!(step.at_us, i as u64 * 2 + 1);
        let StepAction::LinuxInputFrame(frame) = &step.action else {
            panic!("native report flattened")
        };
        assert_eq!(frame.samples.len(), 2);
        assert_eq!(frame.samples[0].at_us, i as u64 * 2);
        assert_eq!(
            frame.samples[0].event,
            LinuxInputEvent::Relative {
                axis: razinux_core::workspace::LinuxRelativeAxis::X,
                value: 7
            }
        );
        assert_eq!(frame.samples[1].at_us, i as u64 * 2 + 1);
        assert_eq!(
            frame.samples[1].event,
            LinuxInputEvent::Relative {
                axis: razinux_core::workspace::LinuxRelativeAxis::WheelHighResolution,
                value: -15
            }
        );
    }
}

#[test]
fn consumed_600_ignored_reports_drain_while_recording_result_stays_empty() {
    assert_ignored_backlog(false);
}

#[test]
fn external_stop_drains_600_ignored_reports_within_original_deadline() {
    assert_ignored_backlog(true);
}

fn assert_ignored_backlog(after_stop: bool) {
    // Complete consumed reports may contain only filtered MSC/repeat input.
    // Their report count advances while every stored-step count remains zero.
    let (output, chunks) = ready_backlog(after_stop, true);
    assert!(
        output.status.success(),
        "after_stop={after_stop}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(chunks, 1);
    assert_eq!(output.stdout, b"[]\n");
}
