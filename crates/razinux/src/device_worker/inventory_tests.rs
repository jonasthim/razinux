use super::{
    inventory_transfer::Snapshot,
    protocol::{Operation, Reply},
    server::{Driver, serve},
};
use razinux_core::{
    ProfileId,
    inventory::{HidEndpoint, HidTransport},
};
use razinux_platform::hid::ControlToken;
use razinux_protocol::naga_pro::{Query, Response};
use razinux_service::{
    inventory_codec::decode_inventory,
    isolated_worker::{Message, WorkerPool},
    wire::{read_message, write_message},
};
use std::{
    io::Cursor,
    path::Path,
    process::Command,
    sync::{Arc, Mutex, atomic::AtomicBool},
    time::{Duration, Instant},
};
fn entries() -> Vec<HidEndpoint> {
    (0..300)
        .map(|i| HidEndpoint {
            association: razinux_core::inventory::HidAssociation::Unresolved,
            path: format!("/dev/hidraw{i}").into_bytes(),
            vendor_id: 0x1532,
            product_id: 0xffff,
            interface: -1,
            transport: HidTransport::Unknown,
            product: Some("x".repeat(256)),
        })
        .collect()
}
#[test]
fn a_large_frozen_metadata_snapshot_requires_identity_order_and_absolute_expiry() {
    let now = Instant::now();
    let expected = entries();
    let mut snapshot = Snapshot::new(&expected, now).unwrap();
    let (id, length) = snapshot.identity();
    assert!(length > 65536);
    assert!(snapshot.read(ProfileId::new_v4(), 0, now).is_err());
    assert!(snapshot.read(id, 1, now).is_err());
    let mut bytes = vec![];
    loop {
        let (reply, done) = snapshot.read(id, bytes.len() as u32, now).unwrap();
        match reply {
            Reply::InventoryChunk {
                snapshot,
                offset,
                bytes: chunk,
                finished,
            } => {
                assert_eq!(snapshot, id);
                assert_eq!(offset, bytes.len() as u32);
                assert!(!chunk.is_empty() && chunk.len() <= 512);
                assert_eq!(finished, done);
                bytes.extend(chunk)
            }
            _ => panic!("wrong reply"),
        }
        if done {
            break;
        }
    }
    assert_eq!(decode_inventory(&bytes).unwrap(), expected);
    let mut snapshot = Snapshot::new(&[], now).unwrap();
    let (id, _) = snapshot.identity();
    assert!(snapshot.read(id, 0, now + Duration::from_secs(16)).is_err());
}
struct Fake {
    calls: Arc<Mutex<(usize, usize, usize)>>,
}
impl Driver for Fake {
    fn open(&mut self, _: &ControlToken, _: &Path) -> Result<(), String> {
        self.calls.lock().unwrap().0 += 1;
        Ok(())
    }
    fn query(&mut self, _: Query) -> Result<Response, String> {
        self.calls.lock().unwrap().1 += 1;
        Err("unexpected getter".into())
    }
    fn inventory(&mut self) -> Result<Vec<HidEndpoint>, String> {
        self.calls.lock().unwrap().2 += 1;
        Ok(entries())
    }
}
#[test]
fn metadata_role_never_opens_a_control_session_and_rejects_later_control_initialisation() {
    for second in [
        Operation::InventoryBegin {},
        Operation::Query {
            query: Query::FirmwareVersion {},
        },
        Operation::Open {
            expected: ControlToken {
                product_id: 0x0090,
                node: "/dev/unused-test-hidraw".into(),
                sysfs_target: "/unused-test-sysfs".into(),
                node_identity: (1, 2, 3),
                sysfs_identity: (4, 5),
            },
            runtime: "/unused-test-runtime".into(),
        },
    ] {
        let calls = Arc::new(Mutex::new((0, 0, 0)));
        let mut input = vec![];
        for (id, operation) in [(1, Operation::InventoryBegin {}), (2, second)] {
            write_message(
                &mut input,
                &Message {
                    version: 1,
                    id,
                    bytes: serde_json::to_vec(&operation).unwrap(),
                },
            )
            .unwrap();
        }
        let mut out = vec![];
        serve(
            &mut Cursor::new(input),
            &mut out,
            Fake {
                calls: calls.clone(),
            },
        )
        .unwrap();
        let mut out = Cursor::new(out);
        let first = read_message::<Message>(&mut out).unwrap().unwrap();
        assert!(matches!(
            serde_json::from_slice::<Reply>(&first.bytes).unwrap(),
            Reply::InventoryStarted { .. }
        ));
        let second = read_message::<Message>(&mut out).unwrap().unwrap();
        assert!(matches!(
            serde_json::from_slice::<Reply>(&second.bytes).unwrap(),
            Reply::Failed { .. }
        ));
        assert_eq!(*calls.lock().unwrap(), (0, 0, 1));
    }
}
#[test]
fn controlled_process_inventory_capture_round_trips_a_large_document() {
    let pool = WorkerPool::new(1).unwrap();
    let code = r#"
import sys,struct,json,os
entries=[{'path':list(('/dev/hidraw'+str(i)).encode()),'vendor_id':5426,'product_id':65535,'interface':-1,'transport':'unknown','product':'x'*256,'association':{'kind':'unresolved'}} for i in range(300)]
doc=json.dumps({'format':'razinux.hid-inventory','version':2,'endpoints':entries}).encode();identity='12345678-1234-4234-8234-123456789abc'
while True:
 h=sys.stdin.buffer.read(4)
 if not h:break
 m=json.loads(sys.stdin.buffer.read(struct.unpack('<I',h)[0]));op=json.loads(bytes(m['bytes']))
 if op['operation']=='hello':reply={'result':'hello','parent_pid':os.getppid(),'termination_guard':True}
 elif op['operation']=='inventory_begin':reply={'result':'inventory_started','snapshot':identity,'length':len(doc)}
 else:
  offset=op['offset'];chunk=doc[offset:offset+512];reply={'result':'inventory_chunk','snapshot':identity,'offset':offset,'bytes':list(chunk),'finished':offset+len(chunk)==len(doc)}
 m['bytes']=list(json.dumps(reply).encode());b=json.dumps(m).encode();sys.stdout.buffer.write(struct.pack('<I',len(b))+b);sys.stdout.buffer.flush()
"#;
    let mut command = Command::new("/usr/bin/python3");
    command.args(["-u", "-c", code]);
    let worker = pool.spawn("fake-inventory", command).unwrap();
    let result = super::inventory_client::from_worker(
        worker,
        &AtomicBool::new(false),
        Duration::from_secs(10),
    )
    .unwrap();
    assert_eq!(result, entries());
}
#[test]
fn native_server_streams_the_frozen_snapshot_without_control_io_then_closes() {
    use std::{os::unix::net::UnixStream, thread};
    let (mut client, mut child) = UnixStream::pair().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    child
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let calls = Arc::new(Mutex::new((0, 0, 0)));
    let observed = calls.clone();
    let join = thread::spawn(move || {
        let mut input = child.try_clone().unwrap();
        serve(&mut input, &mut child, Fake { calls: observed })
    });
    let mut id = 0;
    let mut request = |op: &Operation| {
        id += 1;
        write_message(
            &mut client,
            &Message {
                version: 1,
                id,
                bytes: serde_json::to_vec(op).unwrap(),
            },
        )
        .unwrap();
        let reply = read_message::<Message>(&mut client).unwrap().unwrap();
        assert_eq!(reply.id, id);
        assert!(reply.bytes.len() <= 4096);
        serde_json::from_slice::<Reply>(&reply.bytes).unwrap()
    };
    let (snapshot, length) = match request(&Operation::InventoryBegin {}) {
        Reply::InventoryStarted { snapshot, length } => (snapshot, length),
        _ => panic!("header"),
    };
    let mut bytes = vec![];
    loop {
        match request(&Operation::InventoryRead {
            snapshot,
            offset: bytes.len() as u32,
        }) {
            Reply::InventoryChunk {
                bytes: chunk,
                finished,
                ..
            } => {
                bytes.extend(chunk);
                if finished {
                    break;
                }
            }
            _ => panic!("chunk"),
        }
    }
    assert_eq!(bytes.len(), length as usize);
    assert_eq!(decode_inventory(&bytes).unwrap(), entries());
    assert!(read_message::<Message>(&mut client).unwrap().is_none());
    join.join().unwrap().unwrap();
    assert_eq!(*calls.lock().unwrap(), (0, 0, 1));
}
#[test]
fn malformed_or_incomplete_capture_is_rejected_without_partial_inventory() {
    let code = r#"
import sys,struct,json,os
mode=sys.argv[1];identity='12345678-1234-4234-8234-123456789abc'
doc=json.dumps({'format':'razinux.hid-inventory','version':2,'endpoints':[]}).encode()
while True:
 h=sys.stdin.buffer.read(4)
 if not h:break
 m=json.loads(sys.stdin.buffer.read(struct.unpack('<I',h)[0]));op=json.loads(bytes(m['bytes']))
 if op['operation']=='hello':reply={'result':'hello','parent_pid':os.getppid(),'termination_guard':True}
 elif op['operation']=='inventory_begin':reply={'result':'inventory_started','snapshot':identity,'length':0 if mode=='zero' else 16777217 if mode=='oversize' else len(doc)}
 else:
  if mode=='eof':sys.exit(0)
  reply={'result':'inventory_chunk','snapshot':'ffffffff-ffff-4fff-8fff-ffffffffffff' if mode=='identity' else identity,'offset':1 if mode=='offset' else 0,'bytes':[] if mode=='empty' else list(doc),'finished':mode!='finish'}
 m['bytes']=list(json.dumps(reply).encode());b=json.dumps(m).encode();sys.stdout.buffer.write(struct.pack('<I',len(b))+b);sys.stdout.buffer.flush()
"#;
    for mode in [
        "zero", "oversize", "identity", "offset", "empty", "finish", "eof",
    ] {
        let pool = WorkerPool::new(1).unwrap();
        let mut command = Command::new("/usr/bin/python3");
        command.args(["-u", "-c", code, mode]);
        let worker = pool.spawn("bad-capture", command).unwrap();
        assert!(
            super::inventory_client::from_worker(
                worker,
                &AtomicBool::new(false),
                Duration::from_secs(3)
            )
            .is_err(),
            "accepted {mode}"
        );
    }
}
#[test]
fn total_capture_budget_and_external_cancellation_cover_all_pages() {
    use std::{sync::atomic::Ordering, thread};
    let code = r#"
import sys,struct,json,os,time
doc=json.dumps({'format':'razinux.hid-inventory','version':2,'endpoints':[]}).encode();identity='12345678-1234-4234-8234-123456789abc'
while True:
 h=sys.stdin.buffer.read(4)
 if not h:break
 m=json.loads(sys.stdin.buffer.read(struct.unpack('<I',h)[0]));op=json.loads(bytes(m['bytes']))
 if op['operation']=='hello':reply={'result':'hello','parent_pid':os.getppid(),'termination_guard':True}
 elif op['operation']=='inventory_begin':reply={'result':'inventory_started','snapshot':identity,'length':len(doc)}
 else:
  time.sleep(.12);offset=op['offset'];chunk=doc[offset:offset+32];reply={'result':'inventory_chunk','snapshot':identity,'offset':offset,'bytes':list(chunk),'finished':offset+len(chunk)==len(doc)}
 m['bytes']=list(json.dumps(reply).encode());b=json.dumps(m).encode();sys.stdout.buffer.write(struct.pack('<I',len(b))+b);sys.stdout.buffer.flush()
"#;
    let pool = WorkerPool::new(1).unwrap();
    let mut command = Command::new("/usr/bin/python3");
    command.args(["-u", "-c", code]);
    let mut worker = pool.spawn("budget", command).unwrap();
    worker
        .exchange(
            &serde_json::to_vec(&Operation::Hello {}).unwrap(),
            Duration::from_secs(3),
            &AtomicBool::new(false),
        )
        .unwrap();
    let start = Instant::now();
    let error = super::inventory_client::from_worker(
        worker,
        &AtomicBool::new(false),
        Duration::from_millis(180),
    )
    .unwrap_err();
    assert!(error.contains("deadline"), "{error}");
    assert!(start.elapsed() < Duration::from_secs(2));
    let pool = WorkerPool::new(1).unwrap();
    let mut command = Command::new("/usr/bin/python3");
    command.args(["-u", "-c", "import time;time.sleep(30)"]);
    let worker = pool.spawn("cancel", command).unwrap();
    let cancel = AtomicBool::new(false);
    thread::scope(|s| {
        s.spawn(|| {
            thread::sleep(Duration::from_millis(60));
            cancel.store(true, Ordering::Release);
        });
        let start = Instant::now();
        assert!(
            super::inventory_client::from_worker(worker, &cancel, Duration::from_secs(10)).is_err()
        );
        assert!(start.elapsed() < Duration::from_secs(2));
    });
}

#[test]
fn observed_parent_identity_and_labels_survive_worker_snapshot_with_scoped_handles() {
    use razinux_core::inventory::{HidAssociation, UsbConnectionId};
    use razinux_platform::hid::{HidBus, HidEntry, UsbParentObservation};
    use std::{ffi::CString, path::PathBuf};
    let input: Vec<_> = (0..9)
        .map(|i| HidEntry {
            path: CString::new(format!("/dev/hidraw{i}")).unwrap(),
            vendor_id: 0x1532,
            product_id: 0x0090,
            interface: i,
            bus: if i == 8 {
                HidBus::Bluetooth
            } else {
                HidBus::Usb
            },
            product: Some("Razer Razer raw".into()),
            usb_parent: if i == 8 {
                None
            } else {
                Some(UsbParentObservation {
                    sysfs_path: PathBuf::from(if i < 5 {
                        "/sys/devices/pci/usb1/1-2.3.2"
                    } else {
                        "/sys/devices/pci/usb6/6-2"
                    }),
                    device: 27,
                    inode: if i < 5 { 483229 } else { 565919 },
                    changed: 123,
                    changed_ns: 456,
                    vendor_id: 0x1532,
                    product_id: 0x0090,
                    product: Some("USB product".into()),
                })
            },
        })
        .collect();
    let mapped = super::host::map_inventory(input.clone()).unwrap();
    let association = |i: usize| match &mapped[i].association {
        HidAssociation::Usb { handle, parent } => (*handle, parent),
        _ => panic!("missing observed parent"),
    };
    let (a, parent) = association(0);
    assert!(!a.is_nil());
    assert_eq!(parent.product.as_deref(), Some("USB product"));
    assert_eq!(parent.generation.inode, 483229);
    for i in 1..5 {
        assert_eq!(association(i).0, a);
    }
    let b = association(5).0;
    assert_ne!(a, b);
    for i in 6..8 {
        assert_eq!(association(i).0, b);
    }
    assert_eq!(mapped[8].association, HidAssociation::Unresolved);
    assert_eq!(mapped[0].product.as_deref(), Some("Razer Razer raw"));
    let second = super::host::map_inventory(input).unwrap();
    assert_ne!(mapped[0].association, second[0].association);
    let now = Instant::now();
    let mut snapshot = Snapshot::new(&mapped, now).unwrap();
    let (id, _) = snapshot.identity();
    let mut bytes = vec![];
    loop {
        let (reply, done) = snapshot.read(id, bytes.len() as u32, now).unwrap();
        if let Reply::InventoryChunk { bytes: chunk, .. } = reply {
            bytes.extend(chunk);
        } else {
            panic!("chunk");
        }
        if done {
            break;
        }
    }
    assert_eq!(decode_inventory(&bytes).unwrap(), mapped);
    assert_ne!(a, UsbConnectionId::nil());
}
