use super::{
    protocol::{Operation, Reply},
    server::{Driver, serve},
};
#[cfg(feature = "viper-button-write-lab")]
use razinux_core::ipc::{ButtonAssignmentReport, ViperButtonApplyOutcome, ViperButtonEdit};
use razinux_platform::hid::ControlToken;
use razinux_protocol::naga_pro::{Query, Response};
use razinux_service::{
    isolated_worker::{Message, WorkerPool},
    wire::{read_message, write_message},
};
use std::{
    io::Cursor,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
};
#[derive(Default)]
struct Calls {
    opens: usize,
    queries: Vec<Query>,
    #[cfg(feature = "viper-button-write-lab")]
    inventories: usize,
    #[cfg(feature = "viper-button-write-lab")]
    viper_edits: Vec<(serde_json::Value, PathBuf, ViperButtonEdit)>,
}
struct Fake {
    calls: Arc<Mutex<Calls>>,
    fail: bool,
}
impl Driver for Fake {
    #[cfg(feature = "viper-button-write-lab")]
    fn inventory(&mut self) -> Result<Vec<razinux_core::inventory::HidEndpoint>, String> {
        self.calls.lock().unwrap().inventories += 1;
        Ok(Vec::new())
    }

    #[cfg(feature = "viper-button-write-lab")]
    fn apply_viper_button(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        edit: ViperButtonEdit,
    ) -> ViperButtonApplyOutcome {
        self.calls.lock().unwrap().viper_edits.push((
            serde_json::to_value(target).unwrap(),
            runtime.to_owned(),
            edit,
        ));
        let click = match edit {
            ViperButtonEdit::Apply => 3,
            ViperButtonEdit::Restore => 5,
        };
        ViperButtonApplyOutcome::Verified {
            report: ButtonAssignmentReport {
                reported_mode: 1,
                function_id: 1,
                data_size: 1,
                data: [click, 0, 0, 0, 0],
            },
        }
    }

    fn open(&mut self, _: &ControlToken, _: &Path) -> Result<(), String> {
        self.calls.lock().unwrap().opens += 1;
        Ok(())
    }
    fn query(&mut self, query: Query) -> Result<Response, String> {
        self.calls.lock().unwrap().queries.push(query);
        if self.fail {
            Err("x".repeat(10_000))
        } else {
            Ok(Response::Firmware { major: 1, minor: 2 })
        }
    }
}
fn token() -> ControlToken {
    ControlToken {
        product_id: 0x0090,
        node: "/dev/unused-test-hidraw".into(),
        sysfs_target: "/unused-test-sysfs".into(),
        node_identity: (1, 2, 3),
        sysfs_identity: (4, 5),
    }
}
fn open() -> Operation {
    Operation::Open {
        expected: token(),
        runtime: PathBuf::from("/unused-test-runtime"),
    }
}
fn frame(id: u64, op: &Operation) -> Message {
    Message {
        version: 1,
        id,
        bytes: serde_json::to_vec(op).unwrap(),
    }
}
fn execute(
    messages: Vec<Message>,
    fail: bool,
) -> (std::io::Result<()>, Vec<Reply>, Arc<Mutex<Calls>>) {
    let mut input = vec![];
    for message in messages {
        write_message(&mut input, &message).unwrap();
    }
    let calls = Arc::new(Mutex::new(Calls::default()));
    let mut output = vec![];
    let result = serve(
        &mut Cursor::new(input),
        &mut output,
        Fake {
            calls: calls.clone(),
            fail,
        },
    );
    let mut cursor = Cursor::new(output);
    let mut replies = vec![];
    while let Some(message) = read_message::<Message>(&mut cursor).unwrap() {
        replies.push(serde_json::from_slice(&message.bytes).unwrap());
    }
    (result, replies, calls)
}
#[test]
fn typed_server_initialises_once_and_dispatches_serial_read_only_queries() {
    let (result, replies, calls) = execute(
        vec![
            frame(1, &open()),
            frame(
                2,
                &Operation::Query {
                    query: Query::FirmwareVersion {},
                },
            ),
            frame(
                3,
                &Operation::Query {
                    query: Query::FirmwareVersion {},
                },
            ),
        ],
        false,
    );
    result.unwrap();
    assert_eq!(replies.len(), 3);
    assert!(matches!(replies[0], Reply::Ready {}));
    assert_eq!(calls.lock().unwrap().opens, 1);
    assert_eq!(calls.lock().unwrap().queries.len(), 2);
}
#[test]
fn preinit_unknown_setter_and_bad_headers_never_reach_device_operations() {
    let good = frame(
        1,
        &Operation::Query {
            query: Query::FirmwareVersion {},
        },
    );
    let mut setter = frame(1, &open());
    setter.bytes = br#"{"operation":"query","query":{"query":"set_dpi","x":800,"y":800}}"#.to_vec();
    let mut bad_version = frame(
        1,
        &Operation::Query {
            query: Query::FirmwareVersion {},
        },
    );
    bad_version.version = 99;
    let mut bad_id = frame(
        1,
        &Operation::Query {
            query: Query::FirmwareVersion {},
        },
    );
    bad_id.id = 2;
    let mut unknown = frame(
        1,
        &Operation::Query {
            query: Query::FirmwareVersion {},
        },
    );
    unknown.bytes = br#"{"operation":"unknown"}"#.to_vec();
    for message in [good, setter, bad_version, bad_id, unknown] {
        let (_, _, calls) = execute(vec![message], false);
        let calls = calls.lock().unwrap();
        assert_eq!(calls.opens, 0);
        assert!(calls.queries.is_empty());
    }
}
#[cfg(not(any(
    feature = "naga-dpi-write-lab",
    feature = "viper-dpi-write-lab",
    feature = "naga-dpi-wired"
)))]
#[test]
fn default_worker_treats_the_lab_apply_operation_as_unknown() {
    let request = Message {
        version: 1,
        id: 1,
        bytes: br#"{"operation":"apply_wired_dpi"}"#.to_vec(),
    };
    let (result, replies, calls) = execute(vec![request], false);
    result.unwrap();
    assert!(matches!(
        replies.as_slice(),
        [Reply::Failed { message }] if message.contains("unknown variant")
    ));
    let calls = calls.lock().unwrap();
    assert_eq!(calls.opens, 0);
    assert!(calls.queries.is_empty());
}

#[cfg(not(any(
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab"
)))]
#[test]
fn default_worker_rejects_polling_apply_before_opening_a_device() {
    let request = Message {
        version: 1,
        id: 1,
        bytes: br#"{"operation":"apply_wired_polling"}"#.to_vec(),
    };
    let (result, replies, calls) = execute(vec![request], false);
    result.unwrap();
    assert!(matches!(
        replies.as_slice(),
        [Reply::Failed { message }] if message.contains("unknown variant")
    ));
    assert_eq!(calls.lock().unwrap().opens, 0);
    assert!(calls.lock().unwrap().queries.is_empty());
}

#[cfg(not(feature = "naga-power-write-lab"))]
#[test]
fn default_worker_rejects_power_apply_before_opening_a_device() {
    let request = Message {
        version: razinux_service::isolated_worker::VERSION,
        id: 1,
        bytes: br#"{"operation":"apply_wired_power"}"#.to_vec(),
    };
    let (result, replies, calls) = execute(vec![request], false);
    result.unwrap();
    assert!(matches!(
        replies.as_slice(),
        [Reply::Failed { message }] if message.contains("unknown variant")
    ));
    let calls = calls.lock().unwrap();
    assert_eq!(calls.opens, 0);
    assert!(calls.queries.is_empty());
}

#[cfg(not(any(
    feature = "naga-side-button-write-lab",
    feature = "naga-side-button-wired-trial"
)))]
#[test]
fn default_worker_rejects_side_button_apply_before_opening_a_device() {
    let request = Message {
        version: razinux_service::isolated_worker::VERSION,
        id: 1,
        bytes: br#"{"operation":"apply_wired_side_button"}"#.to_vec(),
    };
    let (result, replies, calls) = execute(vec![request], false);
    result.unwrap();
    assert!(matches!(
        replies.as_slice(),
        [Reply::Failed { message }] if message.contains("unknown variant")
    ));
    let calls = calls.lock().unwrap();
    assert_eq!(calls.opens, 0);
    assert!(calls.queries.is_empty());
}

#[cfg(not(feature = "viper-button-write-lab"))]
#[test]
fn default_worker_rejects_viper_button_apply() {
    let request = Message {
        version: razinux_service::isolated_worker::VERSION,
        id: 1,
        bytes: br#"{"operation":"apply_viper_button"}"#.to_vec(),
    };
    let (result, replies, calls) = execute(vec![request], false);
    result.unwrap();
    assert!(matches!(
        replies.as_slice(),
        [Reply::Failed { message }] if message.contains("unknown variant")
    ));
    let calls = calls.lock().unwrap();
    assert_eq!(calls.opens, 0);
    assert!(calls.queries.is_empty());
}

#[cfg(feature = "viper-button-write-lab")]
fn viper_target() -> serde_json::Value {
    serde_json::json!({
        "product_id": razinux_core::inventory::VIPER_MINI_PID,
        "node": &b"/dev/unused-test-viper-hidraw"[..],
        "generation": {
            "sysfs_path": &b"/sys/devices/platform/dummy_hcd.0/usb1/1-1"[..],
            "device": 1,
            "inode": 2,
            "changed": 3,
            "changed_ns": 4,
        },
    })
}

#[cfg(feature = "viper-button-write-lab")]
fn viper_apply(runtime: &Path, edit: ViperButtonEdit) -> Operation {
    Operation::ApplyViperButton {
        target: serde_json::from_value(viper_target()).unwrap(),
        runtime: runtime.into(),
        edit,
    }
}

#[cfg(feature = "viper-button-write-lab")]
#[test]
fn viper_button_worker_dispatches_either_edit_and_stops_after_the_reply() {
    let runtime = Path::new("/unused-test-runtime");
    for (edit, next) in [
        (ViperButtonEdit::Apply, ViperButtonEdit::Restore),
        (ViperButtonEdit::Restore, ViperButtonEdit::Apply),
    ] {
        let (result, replies, calls) = execute(
            vec![
                frame(1, &Operation::Hello {}),
                frame(2, &viper_apply(runtime, edit)),
                frame(3, &viper_apply(runtime, next)),
            ],
            false,
        );
        result.unwrap();
        assert!(matches!(
            replies.as_slice(),
            [
                Reply::Hello { .. },
                Reply::ViperButtonApplied {
                    outcome: ViperButtonApplyOutcome::Verified { report }
                },
            ] if edit.verifies(report)
        ));
        let calls = calls.lock().unwrap();
        assert_eq!(
            calls.viper_edits,
            [(viper_target(), runtime.to_owned(), edit)]
        );
        assert_eq!(calls.opens, 0);
        assert_eq!(calls.inventories, 0);
        assert!(calls.queries.is_empty());
    }
}

#[cfg(feature = "viper-button-write-lab")]
#[test]
fn viper_button_worker_refuses_other_roles_and_relative_runtime_before_dispatch() {
    for (first, runtime, opens, inventories) in [
        (Some(open()), "/unused-test-runtime", 1, 0),
        (
            Some(Operation::InventoryBegin {}),
            "/unused-test-runtime",
            0,
            1,
        ),
        (None, "unused-test-relative-runtime", 0, 0),
    ] {
        let mut messages: Vec<_> = first.iter().map(|operation| frame(1, operation)).collect();
        let id = messages.len() as u64 + 1;
        messages.extend([
            frame(id, &viper_apply(Path::new(runtime), ViperButtonEdit::Apply)),
            frame(id + 1, &Operation::Hello {}),
        ]);
        let (result, replies, calls) = execute(messages, false);
        result.unwrap();
        assert_eq!(replies.len(), id as usize);
        match first {
            Some(Operation::Open { .. }) => assert!(matches!(replies[0], Reply::Ready {})),
            Some(Operation::InventoryBegin {}) => {
                assert!(matches!(replies[0], Reply::InventoryStarted { .. }));
            }
            None => (),
            _ => unreachable!("unexpected test setup"),
        }
        assert!(matches!(
            replies.last().unwrap(),
            Reply::Failed { message } if message.contains("Viper Mini button worker role or runtime directory")
        ));
        let calls = calls.lock().unwrap();
        assert_eq!(calls.opens, opens);
        assert_eq!(calls.inventories, inventories);
        assert!(calls.queries.is_empty());
        assert!(calls.viper_edits.is_empty());
    }
}

#[test]
fn duplicate_open_repeated_ids_and_provider_failures_stop_without_replay() {
    for second in [
        frame(2, &open()),
        frame(
            1,
            &Operation::Query {
                query: Query::FirmwareVersion {},
            },
        ),
    ] {
        let (_, replies, calls) = execute(
            vec![
                frame(1, &open()),
                second,
                frame(
                    3,
                    &Operation::Query {
                        query: Query::FirmwareVersion {},
                    },
                ),
            ],
            false,
        );
        assert_eq!(calls.lock().unwrap().opens, 1);
        assert!(calls.lock().unwrap().queries.is_empty());
        assert!(replies.len() <= 2);
    }
    let (_, replies, calls) = execute(
        vec![
            frame(1, &open()),
            frame(
                2,
                &Operation::Query {
                    query: Query::FirmwareVersion {},
                },
            ),
            frame(
                3,
                &Operation::Query {
                    query: Query::FirmwareVersion {},
                },
            ),
        ],
        true,
    );
    assert_eq!(calls.lock().unwrap().queries.len(), 1);
    match &replies[1] {
        Reply::Failed { message } => assert!(message.len() <= 256),
        _ => panic!("missing failure"),
    }
}
#[test]
fn fixed_client_initialises_and_rejects_mismatched_typed_replies_without_reuse() {
    let pool = WorkerPool::new(1).unwrap();
    let code = r#"
import sys,struct,json,os
while True:
 h=sys.stdin.buffer.read(4)
 if not h:break
 m=json.loads(sys.stdin.buffer.read(struct.unpack('<I',h)[0]))
 op=json.loads(bytes(m['bytes']))
 reply={'result':'hello','parent_pid':os.getppid(),'termination_guard':True} if op['operation']=='hello' else {'result':'ready'} if op['operation']=='open' else {'result':'data','value':{'response':'firmware','major':1,'minor':2}} if op['query']['query']=='firmware_version' else {'result':'data','value':{'response':'dpi','class_id':99,'x':100,'y':100,'z':0}}
 m['bytes']=list(json.dumps(reply).encode());b=json.dumps(m).encode();sys.stdout.buffer.write(struct.pack('<I',len(b))+b);sys.stdout.buffer.flush()
"#;
    let mut command = Command::new("/usr/bin/python3");
    command.args(["-u", "-c", code]);
    let worker = pool.spawn("fake-typed-reply", command).unwrap();
    let mut session =
        super::client::Session::from_worker(worker, &token(), Path::new("/unused-test-runtime"))
            .unwrap();
    assert_eq!(
        session.query(Query::FirmwareVersion {}).unwrap(),
        Response::Firmware { major: 1, minor: 2 }
    );
    assert!(session.query(Query::Dpi { class_id: 0 }).is_err());
    assert!(session.query(Query::FirmwareVersion {}).is_err());
}

#[test]
fn malformed_typed_queries_after_init_do_not_reach_the_driver() {
    for body in [
        br#"{"operation":"query","query":{"query":"firmware_version","extra":true}}"#.as_slice(),
        br#"{"operation":"query","query":{"query":"firmware_version","query":"device_mode"}}"#
            .as_slice(),
        br#"{"operation":"query","query":{"query":"firmware_version"},"extra":true}"#.as_slice(),
    ] {
        let (_, replies, calls) = execute(
            vec![
                frame(1, &open()),
                Message {
                    version: 1,
                    id: 2,
                    bytes: body.into(),
                },
            ],
            false,
        );
        assert_eq!(calls.lock().unwrap().opens, 1);
        assert!(calls.lock().unwrap().queries.is_empty());
        assert!(matches!(replies[1], Reply::Failed { .. }));
    }
}

#[test]
fn real_worker_client_carries_read_state_and_rejects_bad_nested_stage_without_reuse() {
    let code = r#"
import sys,struct,json,os
values={
 'firmware_version':{'response':'firmware','major':2,'minor':1},
 'device_mode':{'response':'device_mode','mode':0,'parameter':0},
 'dpi':{'response':'dpi','class_id':0,'x':1800,'y':1800,'z':0},
 'polling':{'response':'polling','rate':'hz500'},
 'profile_polling':{'response':'profile_polling','profile_id':1,'rate':'hz500'},
 'serial':{'response':'serial','value':{'raw':[0]*22}},
 'edition':{'response':'edition','keyboard_layout':0,'edition':0,'firmware_id':0},
 'sideplate':{'response':'sideplate','status':4},
 'active_profile':{'response':'active_profile','profile_id':1},
 'profile_count':{'response':'profile_count','count':1},
 'profile_list':{'response':'profile_list','value':{'reported_total':5,'returned':[1]}},
 'normal_stages':{'response':'normal_stages','bank':{'class_id':1,'active_stage':1,'stages':[{'id':1,'x':400,'y':800,'z':0}],'padding_bytes':70}}}
stage_calls=0
while True:
 h=sys.stdin.buffer.read(4)
 if not h:break
 m=json.loads(sys.stdin.buffer.read(struct.unpack('<I',h)[0]));op=json.loads(bytes(m['bytes']))
 if op['operation']=='hello':reply={'result':'hello','parent_pid':os.getppid(),'termination_guard':True}
 elif op['operation']=='open':reply={'result':'ready'}
 else:
  name=op['query']['query'];value=values[name]
  if name=='normal_stages':
   stage_calls+=1
   if stage_calls>1:value['bank']['active_stage']=0
  reply={'result':'data','value':value}
 m['bytes']=list(json.dumps(reply).encode());b=json.dumps(m).encode()
 sys.stdout.buffer.write(struct.pack('<I',len(b))+b);sys.stdout.buffer.flush()
"#;
    let pool = WorkerPool::new(1).unwrap();
    let mut command = Command::new("/usr/bin/python3");
    command.args(["-u", "-c", code]);
    let worker = pool.spawn("read-state-fixture", command).unwrap();
    let mut session =
        super::client::Session::from_worker(worker, &token(), Path::new("/unused-test-runtime"))
            .unwrap();
    let mut output = Vec::new();
    let mut dispatched = Vec::new();
    crate::diagnostics::report_status(&mut output, |query| {
        dispatched.push(query);
        session.query(query)
    })
    .unwrap();
    assert_eq!(
        dispatched,
        vec![
            Query::FirmwareVersion {},
            Query::DeviceMode {},
            Query::Dpi { class_id: 0 },
            Query::Polling {},
            Query::ProfilePolling { profile_id: 1 },
            Query::Serial {},
            Query::Edition {},
            Query::Sideplate {},
            Query::ActiveProfile {},
            Query::ProfileCount {},
            Query::ProfileList {},
            Query::NormalStages {},
            Query::DeviceMode {},
        ]
    );
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("reported total 5, IDs [1] (incomplete)"));
    assert!(text.contains("class 1, active 1, count 1"));
    assert!(text.contains("ID 1: X=400, Y=800, Z=0"));
    assert!(session.query(Query::NormalStages {}).is_err());
    assert!(session.query(Query::Serial {}).is_err());
}
