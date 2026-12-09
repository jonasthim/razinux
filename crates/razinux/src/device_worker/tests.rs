use super::{
    protocol::{Operation, Reply},
    server::{Driver, serve},
};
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
}
struct Fake {
    calls: Arc<Mutex<Calls>>,
    fail: bool,
}
impl Driver for Fake {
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
