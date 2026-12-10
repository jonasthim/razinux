use razinux_core::{
    ProfileId,
    ipc::*,
    recording::{RecordingPhase, RecordingStatus, StopTrigger},
};
use razinux_service::{
    session::Client,
    wire::{read_message, write_message},
};
use std::{
    fs,
    os::unix::{
        fs::{DirBuilderExt, PermissionsExt},
        net::UnixListener,
    },
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
struct Peer {
    root: PathBuf,
    recording: ProfileId,
    thread: Option<thread::JoinHandle<()>>,
}
impl Peer {
    fn new(mut reply: impl FnMut(RequestBody, ProfileId) -> ResponseBody + Send + 'static) -> Self {
        let root = std::env::temp_dir().join(format!("rz-control-{}", ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        fs::DirBuilder::new()
            .mode(0o700)
            .create(root.join("razinux"))
            .unwrap();
        let listener = UnixListener::bind(root.join("razinux/session.sock")).unwrap();
        fs::set_permissions(
            root.join("razinux/session.sock"),
            fs::Permissions::from_mode(0o600),
        )
        .unwrap();
        let recording = ProfileId::new_v4();
        let thread = Some(thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            while let Ok(Some(request)) = read_message::<Request>(&mut socket) {
                let body = reply(request.body, recording);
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
        }));
        Self {
            root,
            recording,
            thread,
        }
    }
    fn start(&self) -> Client {
        let mut c = Client::connect(&self.root).unwrap();
        assert_eq!(
            c.start_recording(ProfileId::new_v4(), true, external())
                .unwrap(),
            self.recording
        );
        c
    }
}
impl Drop for Peer {
    fn drop(&mut self) {
        self.thread.take().unwrap().join().unwrap();
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn external() -> StopTrigger {
    StopTrigger::External {}
}
fn status(id: ProfileId, phase: RecordingPhase, steps: u32) -> ResponseBody {
    ResponseBody::RecordingStatus(RecordingStatus {
        id,
        phase,
        steps,
        reports: u64::from(steps),
        stop: external(),
    })
}

#[test]
fn client_rejects_trigger_changes_and_phase_or_count_regression() {
    for mode in [
        "trigger",
        "phase",
        "count",
        "completed-count",
        "waiting-count",
    ] {
        let mut polls = 0;
        let peer = Peer::new(move |body, id| match body {
            RequestBody::RecordingStart { .. } => ResponseBody::RecordingStarted { recording: id },
            RequestBody::RecordingStop { .. } => status(id, RecordingPhase::Stopping, 0),
            RequestBody::RecordingPoll { .. } => {
                polls += 1;
                if mode == "trigger" {
                    return ResponseBody::RecordingStatus(RecordingStatus {
                        id,
                        phase: RecordingPhase::Recording,
                        steps: 0,
                        reports: 0,
                        stop: StopTrigger::Key { code: 88 },
                    });
                }
                let first = polls == 1;
                match mode {
                    "phase" => status(
                        id,
                        if first {
                            RecordingPhase::Recording
                        } else {
                            RecordingPhase::Waiting
                        },
                        2,
                    ),
                    "count" => status(id, RecordingPhase::Recording, if first { 2 } else { 1 }),
                    "completed-count" => {
                        if first {
                            status(id, RecordingPhase::Recording, 0)
                        } else {
                            status(
                                id,
                                RecordingPhase::Completed,
                                if polls == 2 { 4 } else { 2 },
                            )
                        }
                    }
                    "waiting-count" => {
                        status(id, RecordingPhase::Waiting, if first { 0 } else { 2 })
                    }
                    _ => unreachable!(),
                }
            }
            _ => panic!("unexpected fixture operation"),
        });
        let mut c = peer.start();
        if mode == "completed-count" {
            c.poll_recording(peer.recording).unwrap();
            c.stop_recording(peer.recording).unwrap();
        }
        if mode != "trigger" {
            c.poll_recording(peer.recording).unwrap();
        }
        assert!(c.poll_recording(peer.recording).is_err(), "{mode}");
    }
}
#[test]
fn caller_cannot_forge_completed_state_to_retrieve_live_data() {
    let peer = Peer::new(|body, id| match body {
        RequestBody::RecordingStart { .. } => ResponseBody::RecordingStarted { recording: id },
        RequestBody::RecordingPoll { .. } => status(id, RecordingPhase::Recording, 0),
        RequestBody::RecordingChunk { .. } => ResponseBody::RecordingChunk {
            recording: id,
            offset: 0,
            total: 2,
            bytes: b"[]".to_vec(),
        },
        _ => panic!("unexpected fixture operation"),
    });
    let mut c = peer.start();
    c.poll_recording(peer.recording).unwrap();
    let fake = RecordingStatus {
        id: peer.recording,
        phase: RecordingPhase::Completed,
        steps: 0,
        reports: 0,
        stop: external(),
    };
    assert!(c.recording_steps(&fake).is_err());
}
#[test]
fn repeat_stop_and_unrelated_rpc_share_the_first_stop_deadline() {
    for operation in ["stop", "ping"] {
        let peer = Peer::new(|body, id| match body {
            RequestBody::RecordingStart { .. } => ResponseBody::RecordingStarted { recording: id },
            RequestBody::RecordingPoll { .. } => status(id, RecordingPhase::Recording, 0),
            RequestBody::RecordingStop { .. } => {
                thread::sleep(Duration::from_millis(1100));
                status(id, RecordingPhase::Stopping, 0)
            }
            RequestBody::Ping => {
                thread::sleep(Duration::from_millis(1100));
                ResponseBody::Pong { instance: id }
            }
            _ => panic!("unexpected fixture operation"),
        });
        let mut c = peer.start();
        c.poll_recording(peer.recording).unwrap();
        let began = Instant::now();
        assert_eq!(
            c.stop_recording(peer.recording).unwrap().phase,
            RecordingPhase::Stopping
        );
        let failed = if operation == "stop" {
            c.stop_recording(peer.recording).is_err()
        } else {
            c.ping().is_err()
        };
        assert!(failed, "{operation} renewed the stop budget");
        assert!(began.elapsed() < Duration::from_millis(2180));
    }
}
#[test]
fn unsolicited_stopping_and_stop_before_admission_are_rejected() {
    for mode in ["unsolicited", "before-admission"] {
        let peer = Peer::new(|body, id| match body {
            RequestBody::RecordingStart { .. } => ResponseBody::RecordingStarted { recording: id },
            RequestBody::RecordingPoll { .. } | RequestBody::RecordingStop { .. } => {
                status(id, RecordingPhase::Stopping, 0)
            }
            _ => panic!("unexpected fixture operation"),
        });
        let mut c = peer.start();
        let failed = if mode == "unsolicited" {
            c.poll_recording(peer.recording).is_err()
        } else {
            c.stop_recording(peer.recording).is_err()
        };
        assert!(failed, "{mode}");
    }
}

#[test]
fn external_completion_requires_observed_admission_and_a_stop_request() {
    for admitted in [false, true] {
        let mut polls = 0;
        let peer = Peer::new(move |body, id| match body {
            RequestBody::RecordingStart { .. } => ResponseBody::RecordingStarted { recording: id },
            RequestBody::RecordingPoll { .. } => {
                polls += 1;
                status(
                    id,
                    if admitted && polls == 1 {
                        RecordingPhase::Recording
                    } else {
                        RecordingPhase::Completed
                    },
                    0,
                )
            }
            _ => panic!("unrequested completion must retire before fetching data"),
        });
        let mut c = peer.start();
        if admitted {
            c.poll_recording(peer.recording).unwrap();
        }
        assert!(c.poll_recording(peer.recording).is_err());
    }
}
fn native_payload(frames: usize) -> Vec<u8> {
    use razinux_core::workspace::*;
    let steps = (0..frames)
        .map(|i| MacroStep {
            at_us: i as u64,
            action: StepAction::LinuxInputFrame(LinuxInputFrame {
                samples: vec![
                    LinuxInputSample {
                        at_us: i as u64,
                        event: LinuxInputEvent::Relative {
                            axis: LinuxRelativeAxis::X,
                            value: 1
                        }
                    };
                    200
                ],
            }),
        })
        .collect::<Vec<_>>();
    serde_json::to_vec(&steps).unwrap()
}
#[test]
fn byte_chunk_results_bind_identity_offsets_lengths_totals_and_completed_count() {
    use razinux_core::recording::{MAX_RECORDING_BYTES, RECORDING_CHUNK_BYTES};
    for mode in [
        "identity",
        "offset",
        "zero-total",
        "huge-total",
        "short",
        "count",
        "changed-total",
    ] {
        let payload = native_payload(if mode == "changed-total" { 16 } else { 1 });
        let mut chunks = 0;
        let peer = Peer::new(move |body, id| match body {
            RequestBody::RecordingStart { .. } => ResponseBody::RecordingStarted { recording: id },
            RequestBody::RecordingPoll { .. } => status(id, RecordingPhase::Recording, 0),
            RequestBody::RecordingStop { .. } => status(
                id,
                RecordingPhase::Completed,
                if mode == "changed-total" {
                    16
                } else if mode == "count" {
                    2
                } else {
                    1
                },
            ),
            RequestBody::RecordingChunk { offset, .. } => {
                chunks += 1;
                let begin = offset as usize;
                let mut bytes =
                    payload[begin..(begin + RECORDING_CHUNK_BYTES).min(payload.len())].to_vec();
                if mode == "short" {
                    bytes.pop();
                }
                ResponseBody::RecordingChunk {
                    recording: if mode == "identity" {
                        ProfileId::new_v4()
                    } else {
                        id
                    },
                    offset: if mode == "offset" { offset + 1 } else { offset },
                    total: match mode {
                        "zero-total" => 0,
                        "huge-total" => (MAX_RECORDING_BYTES + 1) as u32,
                        "changed-total" if chunks == 2 => payload.len() as u32 + 1,
                        _ => payload.len() as u32,
                    },
                    bytes,
                }
            }
            _ => panic!("unexpected chunk fixture request"),
        });
        let mut c = peer.start();
        c.poll_recording(peer.recording).unwrap();
        let done = c.stop_recording(peer.recording).unwrap();
        assert!(c.recording_steps(&done).is_err(), "{mode}");
    }
}
#[test]
fn chunked_result_accepts_first_report_after_zero_and_rejects_unbalanced_input() {
    use razinux_core::workspace::*;
    for unbalanced in [false, true] {
        let steps = vec![MacroStep {
            at_us: 10,
            action: StepAction::LinuxInputFrame(LinuxInputFrame {
                samples: vec![LinuxInputSample {
                    at_us: 0,
                    event: if unbalanced {
                        LinuxInputEvent::Key {
                            code: 30,
                            down: true,
                        }
                    } else {
                        LinuxInputEvent::Relative {
                            axis: LinuxRelativeAxis::WheelHighResolution,
                            value: -15,
                        }
                    },
                }],
            }),
        }];
        let expected = steps.clone();
        let bytes = serde_json::to_vec(&steps).unwrap();
        let peer = Peer::new(move |body, id| match body {
            RequestBody::RecordingStart { .. } => ResponseBody::RecordingStarted { recording: id },
            RequestBody::RecordingPoll { .. } => status(id, RecordingPhase::Recording, 0),
            RequestBody::RecordingStop { .. } => status(id, RecordingPhase::Completed, 1),
            RequestBody::RecordingChunk { offset, .. } => ResponseBody::RecordingChunk {
                recording: id,
                offset,
                total: bytes.len() as u32,
                bytes: bytes.clone(),
            },
            _ => panic!("unexpected chunk fixture request"),
        });
        let mut c = peer.start();
        c.poll_recording(peer.recording).unwrap();
        let done = c.stop_recording(peer.recording).unwrap();
        if unbalanced {
            assert!(c.recording_steps(&done).is_err());
        } else {
            assert_eq!(c.recording_steps(&done).unwrap(), expected);
        }
    }
}
#[test]
fn worst_case_chunk_envelope_stays_below_session_wire_limit() {
    let message = Response {
        version: VERSION,
        request_id: u64::MAX,
        body: ResponseBody::RecordingChunk {
            recording: ProfileId::new_v4(),
            offset: u32::MAX,
            total: u32::MAX,
            bytes: vec![255; razinux_core::recording::RECORDING_CHUNK_BYTES],
        },
    };
    assert!(serde_json::to_vec(&message).unwrap().len() < MAX_FRAME);
}
#[test]
fn completed_byte_data_rejects_positional_step_objects() {
    let bytes=br#"[[0,{"LinuxInputFrame":{"samples":[{"at_us":0,"event":{"kind":"relative","axis":"x","value":3}}]}}]]"#.to_vec();
    let peer = Peer::new(move |body, id| match body {
        RequestBody::RecordingStart { .. } => ResponseBody::RecordingStarted { recording: id },
        RequestBody::RecordingPoll { .. } => status(id, RecordingPhase::Recording, 0),
        RequestBody::RecordingStop { .. } => status(id, RecordingPhase::Completed, 1),
        RequestBody::RecordingChunk { offset, .. } => ResponseBody::RecordingChunk {
            recording: id,
            offset,
            total: bytes.len() as u32,
            bytes: bytes.clone(),
        },
        _ => panic!("unexpected shape fixture request"),
    });
    let mut c = peer.start();
    c.poll_recording(peer.recording).unwrap();
    let done = c.stop_recording(peer.recording).unwrap();
    assert!(c.recording_steps(&done).is_err());
}
#[test]
fn completed_byte_data_rejects_positional_events_and_object_axes() {
    for text in [
        r#"[{"at_us":0,"action":{"LinuxInputFrame":{"samples":[{"at_us":0,"event":["key",30,true]},{"at_us":0,"event":["key",30,false]}]}}}]"#,
        r#"[{"at_us":0,"action":{"LinuxInputFrame":{"samples":[{"at_us":0,"event":{"kind":"relative","axis":{"x":null},"value":1}}]}}}]"#,
    ] {
        let bytes = text.as_bytes().to_vec();
        let peer = Peer::new(move |body, id| match body {
            RequestBody::RecordingStart { .. } => ResponseBody::RecordingStarted { recording: id },
            RequestBody::RecordingPoll { .. } => status(id, RecordingPhase::Recording, 0),
            RequestBody::RecordingStop { .. } => status(id, RecordingPhase::Completed, 1),
            RequestBody::RecordingChunk { offset, .. } => ResponseBody::RecordingChunk {
                recording: id,
                offset,
                total: bytes.len() as u32,
                bytes: bytes.clone(),
            },
            _ => panic!("unexpected nested-shape fixture request"),
        });
        let mut c = peer.start();
        c.poll_recording(peer.recording).unwrap();
        let done = c.stop_recording(peer.recording).unwrap();
        assert!(c.recording_steps(&done).is_err(), "{text}");
    }
}
