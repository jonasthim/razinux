//! Inert driver and controlled-process fault fixtures, never host input nodes.
use super::{
    Selection,
    client::CaptureSession,
    protocol::*,
    server::{self, Driver},
};
use razinux_platform::input_capture::*;
use razinux_service::{
    isolated_worker::{MAX_BODY, Message, WorkerPool},
    wire::{read_message, write_message},
};
use std::{
    collections::VecDeque,
    io::{self, Cursor},
    process::Command,
    sync::{Arc, Mutex, atomic::AtomicBool},
    time::{Duration, Instant},
};

fn selection() -> Selection {
    Selection {
        path: b"/unused-input-fixture".to_vec(),
        node: razinux_platform::input_sources::InputNodeStamp {
            filesystem: 6,
            inode: 137,
            device: 3394,
        },
        identity: InputIdentity {
            bus: 3,
            vendor: 1,
            product: 2,
            version: 3,
        },
    }
}

#[test]
fn pending_requires_and_transfers_explicit_rust_partial_state() {
    let mut ops = start();
    ops.extend([Operation::Poll {}, Operation::Poll {}]);
    let (replies, calls) = execute(
        ops,
        vec![
            CaptureRead::Pending {
                partial_frame: true,
            },
            CaptureRead::Pending {
                partial_frame: false,
            },
        ],
    );
    assert!(matches!(
        replies[2],
        Reply::Pending {
            partial_frame: true
        }
    ));
    assert!(matches!(
        replies[3],
        Reply::Pending {
            partial_frame: false
        }
    ));
    assert_eq!(calls.lock().unwrap().reads, 2);
    for bad in [
        br#"{"result":"pending"}"#.as_slice(),
        br#"{"result":"pending","partial_frame":0}"#,
        br#"{"result":"pending","partial_frame":true,"partial_frame":false}"#,
    ] {
        assert!(decode_reply(bad).is_err());
    }
}

#[test]
fn observation_wire_is_named_bounded_and_preserves_its_clock_interval() {
    let value = InputObservation {
        before_us: u64::MAX,
        after_us: u64::MAX,
        codes: (1..=0x2ff).collect(),
    };
    let bytes = serde_json::to_vec(&Reply::Observed {
        observation: value.clone(),
    })
    .unwrap();
    assert!(bytes.len() <= MAX_BODY);
    let Reply::Observed { observation } = decode_reply(&bytes).unwrap() else {
        panic!()
    };
    assert_eq!(observation, value);
    for bad in [
        br#"{"result":"observed","observation":[1,2,[30]]}"#.as_slice(),
        br#"{"result":"observed","observation":{"before_us":1,"after_us":2,"codes":[],"before_us":1}}"#,
        br#"{"result":"observed","observation":{"before_us":1,"after_us":2,"codes":[],"extra":0}}"#,
        br#"{"result":"observed","observation":{"before_us":1,"after_us":2}}"#,
    ] { assert!(decode_reply(bad).is_err(), "Accepted {bad:?}"); }
}

#[test]
fn an_observation_requires_an_open_capture_and_is_not_an_event_read() {
    let (closed, calls) = execute(vec![Operation::Hello {}, Operation::Observe {}], vec![]);
    assert!(matches!(closed.last(), Some(Reply::Failed { .. })));
    {
        let counts = calls.lock().unwrap();
        assert_eq!((counts.reads, counts.snapshots), (0, 0));
    }
    let mut ops = start();
    ops.extend([Operation::Observe {}, Operation::Poll {}]);
    let (replies, calls) = execute(ops, vec![]);
    assert!(
        matches!(&replies[2], Reply::Observed { observation } if observation.before_us==100_000 && observation.after_us==100_001 && observation.codes==[28,96])
    );
    let counts = calls.lock().unwrap();
    assert_eq!((counts.opens, counts.reads, counts.snapshots), (1, 1, 1));
}
#[test]
fn selection_node_stamp_requires_named_fields_in_the_private_protocol() {
    let bytes=br#"{"operation":"open","selection":{"path":[47,120],"identity":{"bus":6,"vendor":0,"product":0,"version":1},"node":[6,137,3394]}}"#;
    assert!(
        decode_operation(bytes).is_err(),
        "A positional node stamp bypassed the named-object contract"
    );
}
fn sample(at_us: u64) -> InputSample {
    InputSample {
        at_us,
        event_type: 65535,
        code: 65535,
        value: i32::MIN,
    }
}
#[derive(Default)]
struct Calls {
    opens: usize,
    reads: usize,
    snapshots: usize,
}
struct Fake {
    calls: Arc<Mutex<Calls>>,
    frames: VecDeque<CaptureRead>,
}
impl Driver for Fake {
    fn observe(&self) -> io::Result<InputObservation> {
        self.calls.lock().unwrap().snapshots += 1;
        Ok(InputObservation {
            before_us: 100000,
            after_us: 100001,
            codes: vec![28, 96],
        })
    }
    fn inventory(&mut self) -> io::Result<razinux_platform::input_sources::InputInventory> {
        panic!("An active capture must not start metadata enumeration")
    }
    fn parent_state(&self) -> io::Result<(u32, bool)> {
        Ok((std::process::id(), true))
    }
    fn open(&mut self, _: &Selection) -> io::Result<()> {
        self.calls.lock().unwrap().opens += 1;
        Ok(())
    }
    fn read_frame(&mut self) -> io::Result<CaptureRead> {
        self.calls.lock().unwrap().reads += 1;
        Ok(self.frames.pop_front().unwrap_or(CaptureRead::Pending {
            partial_frame: false,
        }))
    }
    fn key_state(&self) -> io::Result<Vec<u16>> {
        self.calls.lock().unwrap().snapshots += 1;
        Ok(vec![28, 96])
    }
}

#[test]
fn an_open_capture_cannot_switch_into_source_catalogue_mode() {
    let mut input = vec![];
    for (i, operation) in [
        Operation::Hello {},
        Operation::Open {
            selection: selection(),
        },
        Operation::SourcesBegin {},
    ]
    .iter()
    .enumerate()
    {
        write_message(
            &mut input,
            &Message {
                version: 1,
                id: i as u64 + 1,
                bytes: serde_json::to_vec(operation).unwrap(),
            },
        )
        .unwrap();
    }
    let calls = Arc::new(Mutex::new(Calls::default()));
    let mut out = vec![];
    server::serve(
        &mut Cursor::new(input),
        &mut out,
        Fake {
            calls: calls.clone(),
            frames: VecDeque::new(),
        },
    )
    .unwrap();
    assert_eq!(calls.lock().unwrap().opens, 1);
    let mut out = Cursor::new(out);
    let mut last = None;
    while let Some(m) = read_message::<Message>(&mut out).unwrap() {
        last = Some(decode_reply(&m.bytes).unwrap());
    }
    assert!(matches!(last, Some(Reply::Failed { .. })));
}
fn execute(ops: Vec<Operation>, frames: Vec<CaptureRead>) -> (Vec<Reply>, Arc<Mutex<Calls>>) {
    let mut input = vec![];
    for (i, op) in ops.iter().enumerate() {
        write_message(
            &mut input,
            &Message {
                version: 1,
                id: i as u64 + 1,
                bytes: serde_json::to_vec(op).unwrap(),
            },
        )
        .unwrap();
    }
    let calls = Arc::new(Mutex::new(Calls::default()));
    let mut out = vec![];
    server::serve(
        &mut Cursor::new(input),
        &mut out,
        Fake {
            calls: calls.clone(),
            frames: frames.into(),
        },
    )
    .unwrap();
    let mut c = Cursor::new(out);
    let mut replies = vec![];
    while let Some(m) = read_message::<Message>(&mut c).unwrap() {
        assert!(m.bytes.len() <= MAX_BODY);
        replies.push(serde_json::from_slice(&m.bytes).unwrap());
    }
    (replies, calls)
}
fn start() -> Vec<Operation> {
    vec![
        Operation::Hello {},
        Operation::Open {
            selection: selection(),
        },
    ]
}
#[test]
fn complete_frames_are_frozen_across_pages_and_key_snapshots() {
    let frame = InputFrame {
        report_at_us: 1000,
        events: (0..67).map(sample).collect(),
    };
    let mut ops = start();
    ops.extend([
        Operation::Poll {},
        Operation::Keys {},
        Operation::Continue {
            frame: 1,
            offset: 32,
        },
        Operation::Continue {
            frame: 1,
            offset: 64,
        },
        Operation::Poll {},
        Operation::Poll {},
    ]);
    let (replies, calls) = execute(
        ops,
        vec![
            CaptureRead::Frame(frame.clone()),
            CaptureRead::Frame(InputFrame {
                report_at_us: 2000,
                events: vec![],
            }),
            CaptureRead::Ended {
                reason: InputEnd::Eof,
                partial_frame_discarded: true,
            },
        ],
    );
    let pages: Vec<_> = replies
        .iter()
        .filter_map(|r| {
            if let Reply::Frame {
                frame,
                offset,
                total,
                report_at_us,
                events,
            } = r
            {
                Some((*frame, *offset, *total, *report_at_us, events))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        pages
            .iter()
            .map(|p| (p.0, p.1, p.2, p.3, p.4.len()))
            .collect::<Vec<_>>(),
        [
            (1, 0, 67, 1000, 32),
            (1, 32, 67, 1000, 32),
            (1, 64, 67, 1000, 3),
            (2, 0, 0, 2000, 0)
        ]
    );
    assert_eq!(
        pages[..3]
            .iter()
            .flat_map(|p| p.4.iter().copied())
            .collect::<Vec<_>>(),
        frame.events
    );
    assert!(matches!(&replies[3],Reply::Keys{codes} if codes==&[28,96]));
    assert!(matches!(
        replies.last(),
        Some(Reply::Ended {
            reason: InputEnd::Eof,
            partial_frame_discarded: true
        })
    ));
    let c = calls.lock().unwrap();
    assert_eq!((c.opens, c.reads, c.snapshots), (1, 3, 1));
}
#[test]
fn wrong_transitions_or_page_offsets_never_read_another_frame() {
    let mut cases = vec![
        vec![Operation::Poll {}],
        vec![Operation::Keys {}],
        vec![Operation::Open {
            selection: selection(),
        }],
    ];
    for invalid in [
        Operation::Open {
            selection: selection(),
        },
        Operation::Poll {},
        Operation::Continue {
            frame: 1,
            offset: 31,
        },
        Operation::Continue {
            frame: 2,
            offset: 32,
        },
    ] {
        let mut ops = start();
        ops.push(Operation::Poll {});
        ops.push(invalid);
        ops.push(Operation::Poll {});
        cases.push(ops);
    }
    for ops in cases {
        let (r, c) = execute(
            ops,
            vec![CaptureRead::Frame(InputFrame {
                report_at_us: 1000,
                events: (0..40).map(sample).collect(),
            })],
        );
        assert!(matches!(r.last(), Some(Reply::Failed { .. })));
        assert!(c.lock().unwrap().reads <= 1);
    }
}
#[test]
fn terminal_loss_is_not_successful_empty_input_and_stops_the_server() {
    let mut ops = start();
    ops.extend([Operation::Poll {}, Operation::Poll {}]);
    let (r, c) = execute(ops, vec![CaptureRead::Lost(InputLoss::SynDropped)]);
    assert_eq!(r.len(), 3);
    assert!(matches!(
        r[2],
        Reply::Lost {
            reason: InputLoss::SynDropped
        }
    ));
    assert_eq!(c.lock().unwrap().reads, 1);
}
#[test]
fn worst_case_pages_and_key_snapshots_fit_the_existing_body_bound() {
    let p = Reply::Frame {
        frame: u64::MAX,
        offset: u32::MAX,
        total: u32::MAX,
        report_at_us: u64::MAX,
        events: vec![sample(u64::MAX); PAGE_EVENTS],
    };
    assert!(serde_json::to_vec(&p).unwrap().len() <= MAX_BODY);
    assert!(
        serde_json::to_vec(&Reply::Keys {
            codes: (1..=0x2ff).collect()
        })
        .unwrap()
        .len()
            <= MAX_BODY
    );
    let s = Selection {
        path: vec![255; 512],
        node: selection().node,
        identity: selection().identity,
    };
    assert!(
        serde_json::to_vec(&Operation::Open { selection: s })
            .unwrap()
            .len()
            <= MAX_BODY
    );
}
const PYTHON: &str = r#"import json,struct,sys,os,time
mode=MODE
def read():
 h=sys.stdin.buffer.read(4)
 if not h:return None
 return json.loads(sys.stdin.buffer.read(struct.unpack('<I',h)[0]))
while True:
 m=read()
 if m is None:break
 q=json.loads(bytes(m['bytes']));op=q['operation']
 if op=='hello':r={'result':'hello','parent_pid':os.getppid(),'termination_guard':mode!='guard'}
 elif op=='open':r={'result':'ready'}
 elif op=='keys':r={'result':'keys','codes':[96,28] if mode=='badkeys' else [28,96]}
 elif op=='observe':
  before=time.monotonic_ns()//1000;after=time.monotonic_ns()//1000
  if mode=='future-observation':before=after=18446744073709551615
  if mode=='past-observation':before=after=0
  observation={'before_us':after+1 if mode=='bad-observation-clock' else before,'after_us':after,'codes':[30,28] if mode=='bad-observation-keys' else [28,96]}
  if mode=='observation-array':observation=[before,after,[28,96]]
  r={'result':'observed','observation':observation}
 elif mode=='lost':r={'result':'lost','reason':'syn_dropped'}
 else:
  if mode=='slow':time.sleep(.08)
  offset=0 if op=='poll' else q['offset'];count=32 if offset==0 else 1
  if mode=='empty' and offset:count=0
  if mode=='large' and offset==0:count=33
  r={'result':'frame','frame':1,'offset':offset-1 if mode=='offset' and offset else offset,'total':33,'report_at_us':201 if mode=='tick' and offset else 200,'events':[{'at_us':201 if mode=='time' else i,'event_type':65535,'code':65535,'value':-2147483648} for i in range(offset,offset+count)]}
 if mode=='array' and r['result']=='frame':r['events']=[[x['at_us'],x['event_type'],x['code'],x['value']] for x in r['events']]
 if mode=='outer-array' and r['result']=='frame':r=['frame',r['frame'],r['offset'],r['total'],r['report_at_us'],[[x['at_us'],x['event_type'],x['code'],x['value']] for x in r['events']]]
 payload=json.dumps(r).encode();envelope={'version':1,'id':m['id'],'bytes':list(payload)}
 if mode=='envelope' and op=='poll':envelope=[1,m['id'],list(payload)]
 out=json.dumps(envelope).encode()
 sys.stdout.buffer.write(struct.pack('<I',len(out))+out);sys.stdout.buffer.flush()
"#;
fn client(mode: &str) -> (CaptureSession, WorkerPool) {
    let pool = WorkerPool::new(1).unwrap();
    let mut c = Command::new("/usr/bin/python3");
    c.args(["-u", "-c", &PYTHON.replace("MODE", &format!("{mode:?}"))]);
    let worker = pool.spawn("input-fixture", c).unwrap();
    let session = CaptureSession::from_worker(
        worker,
        &selection(),
        Instant::now() + Duration::from_secs(3),
        &AtomicBool::new(false),
    )
    .unwrap();
    (session, pool)
}
fn empty(pool: &WorkerPool) {
    let until = Instant::now() + Duration::from_secs(3);
    while pool.active_count() != 0 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(pool.active_count(), 0);
}
#[test]
fn parent_reassembles_exact_raw_values_and_retires_on_drop() {
    let (mut c, pool) = client("good");
    let cancel = AtomicBool::new(false);
    assert_eq!(
        c.key_state(Duration::from_secs(1), &cancel)
            .unwrap()
            .iter()
            .map(|k| k.code())
            .collect::<Vec<_>>(),
        [28, 96]
    );
    let CaptureRead::Frame(f) = c.poll(Duration::from_secs(1), &cancel).unwrap() else {
        panic!("frame required")
    };
    assert_eq!(f.report_at_us, 200);
    assert_eq!(f.events, (0..33).map(sample).collect::<Vec<_>>());
    // Reused frame ID cannot start another frame.
    assert!(c.poll(Duration::from_secs(1), &cancel).is_err());
    drop(c);
    empty(&pool);
}
#[test]
fn parent_rejects_mismatched_nonprogress_or_out_of_range_pages_and_bad_snapshots() {
    for mode in [
        "offset",
        "tick",
        "empty",
        "large",
        "time",
        "badkeys",
        "array",
        "outer-array",
        "envelope",
    ] {
        let (mut c, pool) = client(mode);
        let cancel = AtomicBool::new(false);
        let r = if mode == "badkeys" {
            c.key_state(Duration::from_secs(1), &cancel).map(|_| ())
        } else {
            c.poll(Duration::from_secs(1), &cancel).map(|_| ())
        };
        assert!(r.is_err(), "accepted {mode}");
        assert!(c.poll(Duration::from_secs(1), &cancel).is_err());
        drop(c);
        empty(&pool);
    }
}
#[test]
fn all_pages_share_one_deadline_and_cancellation_retires_the_child() {
    let (mut c, pool) = client("slow");
    let start = Instant::now();
    assert_eq!(
        c.poll(Duration::from_millis(120), &AtomicBool::new(false))
            .unwrap_err()
            .kind(),
        io::ErrorKind::TimedOut
    );
    assert!(start.elapsed() < Duration::from_secs(2));
    drop(c);
    empty(&pool);
    let (mut c, pool) = client("good");
    assert!(
        c.poll(Duration::from_secs(1), &AtomicBool::new(true))
            .is_err()
    );
    drop(c);
    empty(&pool);
}
#[test]
fn parent_preserves_terminal_loss_then_returns_closed_without_more_io() {
    let (mut c, pool) = client("lost");
    let cancel = AtomicBool::new(false);
    assert_eq!(
        c.poll(Duration::from_secs(1), &cancel).unwrap(),
        CaptureRead::Lost(InputLoss::SynDropped)
    );
    assert_eq!(
        c.poll(Duration::from_secs(1), &cancel).unwrap(),
        CaptureRead::Closed
    );
    assert!(c.key_state(Duration::from_secs(1), &cancel).is_err());
    drop(c);
    empty(&pool);
}

#[test]
fn private_open_requires_named_objects_not_positional_arrays() {
    let mut input = vec![];
    write_message(
        &mut input,
        &Message {
            version: 1,
            id: 1,
            bytes: serde_json::to_vec(&Operation::Hello {}).unwrap(),
        },
    )
    .unwrap();
    write_message(&mut input,&Message{version:1,id:2,bytes:br#"{"operation":"open","selection":[[47,120],{"bus":3,"vendor":1,"product":2,"version":3},{"filesystem":6,"inode":137,"device":3394}]}"#.to_vec()}).unwrap();
    let calls = Arc::new(Mutex::new(Calls::default()));
    let mut out = vec![];
    server::serve(
        &mut Cursor::new(input),
        &mut out,
        Fake {
            calls: calls.clone(),
            frames: VecDeque::new(),
        },
    )
    .unwrap();
    assert_eq!(calls.lock().unwrap().opens, 0);
}

#[test]
fn malformed_envelopes_never_reach_a_driver_and_duplicate_fields_are_rejected() {
    for message in [
        Message {
            version: 2,
            id: 1,
            bytes: serde_json::to_vec(&Operation::Hello {}).unwrap(),
        },
        Message {
            version: 1,
            id: 2,
            bytes: serde_json::to_vec(&Operation::Hello {}).unwrap(),
        },
        Message {
            version: 1,
            id: 1,
            bytes: vec![0; MAX_BODY + 1],
        },
    ] {
        let mut bytes = vec![];
        write_message(&mut bytes, &message).unwrap();
        let calls = Arc::new(Mutex::new(Calls::default()));
        assert!(
            server::serve(
                &mut Cursor::new(bytes),
                &mut vec![],
                Fake {
                    calls: calls.clone(),
                    frames: VecDeque::new()
                }
            )
            .is_err()
        );
        assert_eq!(calls.lock().unwrap().opens, 0);
    }
    assert!(decode_operation(br#"{"operation":"hello","operation":"hello"}"#).is_err());
    assert!(decode_reply(br#"{"result":"pending","result":"pending"}"#).is_err());
}
#[test]
fn maximum_frame_is_paged_without_truncation_or_an_extra_read() {
    let mut ops = start();
    ops.push(Operation::Poll {});
    for offset in (PAGE_EVENTS..MAX_CAPTURE_FRAME_EVENTS).step_by(PAGE_EVENTS) {
        ops.push(Operation::Continue {
            frame: 1,
            offset: offset as u32,
        });
    }
    let events = (0..MAX_CAPTURE_FRAME_EVENTS as u64)
        .map(sample)
        .collect::<Vec<_>>();
    let (replies, calls) = execute(
        ops,
        vec![CaptureRead::Frame(InputFrame {
            report_at_us: 10000,
            events: events.clone(),
        })],
    );
    let actual = replies
        .into_iter()
        .filter_map(|r| {
            if let Reply::Frame { events, .. } = r {
                Some(events)
            } else {
                None
            }
        })
        .flatten()
        .collect::<Vec<_>>();
    assert_eq!(actual, events);
    assert_eq!(calls.lock().unwrap().reads, 1);
}
#[test]
fn a_false_parent_guard_refuses_open_and_releases_the_pool_slot() {
    let pool = WorkerPool::new(1).unwrap();
    let mut command = Command::new("/usr/bin/python3");
    command.args(["-u", "-c", &PYTHON.replace("MODE", "\"guard\"")]);
    let worker = pool.spawn("false-guard", command).unwrap();
    assert!(
        CaptureSession::from_worker(
            worker,
            &selection(),
            Instant::now() + Duration::from_secs(2),
            &AtomicBool::new(false)
        )
        .is_err()
    );
    empty(&pool);
}

#[test]
fn top_level_positional_typed_messages_and_envelopes_are_rejected() {
    assert!(decode_operation(br#"["hello"]"#).is_err());
    assert!(decode_operation(br#"["open",[[47,120],[3,1,2,3]]]"#).is_err());
    assert!(decode_reply(br#"["frame",1,0,1,20,[[1,2,3,4]]]"#).is_err());
    assert!(serde_json::from_slice::<Message>(br#"[1,1,[1,2,3]]"#).is_err());
    let mut input = vec![];
    write_message(
        &mut input,
        &Message {
            version: 1,
            id: 1,
            bytes: serde_json::to_vec(&Operation::Hello {}).unwrap(),
        },
    )
    .unwrap();
    write_message(
        &mut input,
        &Message {
            version: 1,
            id: 2,
            bytes: br#"["open",[[47,120],[3,1,2,3]]]"#.to_vec(),
        },
    )
    .unwrap();
    let calls = Arc::new(Mutex::new(Calls::default()));
    let mut out = vec![];
    server::serve(
        &mut Cursor::new(input),
        &mut out,
        Fake {
            calls: calls.clone(),
            frames: VecDeque::new(),
        },
    )
    .unwrap();
    assert_eq!(calls.lock().unwrap().opens, 0);
}

#[test]
fn parent_observation_validates_the_interval_and_keys_before_returning_and_retires_bad_peers() {
    for mode in [
        "good",
        "bad-observation-clock",
        "bad-observation-keys",
        "observation-array",
    ] {
        let (mut client, pool) = client(mode);
        let result = client.observe(Duration::from_secs(1), &AtomicBool::new(false));
        if mode == "good" {
            let observation = result.unwrap();
            observation.validate().unwrap();
            assert_eq!(observation.codes, [28, 96]);
        } else {
            assert!(result.is_err(), "Accepted {mode}");
        }
        drop(client);
        empty(&pool);
    }
}

#[test]
fn live_observation_rejects_future_and_pre_request_clock_values_before_returning() {
    for mode in ["future-observation", "past-observation"] {
        let (mut client, pool) = client(mode);
        assert_eq!(
            client
                .observe(Duration::from_secs(1), &AtomicBool::new(false))
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        empty(&pool); // Observe failure retires while the client is still alive.
    }
}
