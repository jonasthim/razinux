//! Inert source observations and owned pipe peers; no input node access.
use super::{
    protocol::*,
    server::{self, Driver},
    sources_codec::{MAX_CATALOG_BYTES, decode_inventory, encode_inventory},
};
use razinux_platform::{
    input_capture::{CaptureRead, InputIdentity},
    input_sources::*,
};
use razinux_service::isolated_worker::WorkerPool;
use razinux_service::{
    isolated_worker::{MAX_BODY, Message},
    wire::{read_message, write_message},
};
use std::{
    io::{self, Cursor},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use std::{
    process::Command,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};
fn inventory(count: usize) -> InputInventory {
    InputInventory {
        sources: (0..count)
            .map(|i| InputSource {
                selection: InputSelection {
                    path: format!("/inert/source/{i:03}").into_bytes(),
                    identity: InputIdentity {
                        bus: 6,
                        vendor: 0,
                        product: 0,
                        version: 1,
                    },
                    node: InputNodeStamp {
                        filesystem: 6,
                        inode: 137 + i as u64,
                        device: 3394,
                    },
                },
                name: Some(b"authored\nline\n\xff".to_vec()),
                phys: Some(b"slot0".to_vec()),
                capabilities: RawInputCapabilities {
                    ev: Some(b"7".to_vec()),
                    key: Some(b"8000000000000000 0 0 0 0 0 0 10000 0 0 0 40000000".to_vec()),
                    ..Default::default()
                },
            })
            .collect(),
        unavailable_entries: 1,
    }
}
struct Metadata {
    calls: Arc<AtomicUsize>,
    value: InputInventory,
}
impl Driver for Metadata {
    fn observe(&self) -> io::Result<razinux_platform::input_capture::InputObservation> {
        panic!("Source discovery must not observe input state")
    }
    fn parent_state(&self) -> io::Result<(u32, bool)> {
        Ok((std::process::id(), true))
    }
    fn inventory(&mut self) -> io::Result<InputInventory> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.value.clone())
    }
    fn open(&mut self, _: &super::Selection) -> io::Result<()> {
        panic!("Source discovery opened a capture")
    }
    fn read_frame(&mut self) -> io::Result<CaptureRead> {
        panic!("Source discovery read input")
    }
    fn key_state(&self) -> io::Result<Vec<u16>> {
        panic!("Source discovery queried held keys")
    }
}
fn exchange(ops: Vec<Operation>, value: InputInventory) -> (Vec<Reply>, usize) {
    let mut input = vec![];
    for (i, operation) in ops.iter().enumerate() {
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
    let calls = Arc::new(AtomicUsize::new(0));
    let mut output = vec![];
    server::serve(
        &mut Cursor::new(input),
        &mut output,
        Metadata {
            calls: calls.clone(),
            value,
        },
    )
    .unwrap();
    let mut input = Cursor::new(output);
    let mut replies = vec![];
    while let Some(m) = read_message::<Message>(&mut input).unwrap() {
        assert!(m.bytes.len() <= MAX_BODY);
        replies.push(decode_reply(&m.bytes).unwrap());
    }
    (replies, calls.load(Ordering::SeqCst))
}
#[test]
fn catalogue_is_observed_once_and_frozen_across_all_bounded_chunks() {
    let value = inventory(4);
    let expected = serde_json::to_vec(&value).unwrap();
    assert!(expected.len() > 512);
    let mut ops = vec![Operation::Hello {}, Operation::SourcesBegin {}];
    for offset in (0..expected.len()).step_by(512) {
        ops.push(Operation::SourcesRead {
            offset: offset as u32,
        });
    }
    let (replies, calls) = exchange(ops, value.clone());
    assert_eq!(calls, 1);
    assert!(matches!(replies[1],Reply::SourcesStarted{length} if length as usize==expected.len()));
    let mut bytes = vec![];
    for reply in &replies[2..] {
        let Reply::SourcesChunk {
            offset,
            bytes: chunk,
            finished,
        } = reply
        else {
            panic!("Wrong source response")
        };
        assert_eq!(*offset as usize, bytes.len());
        assert!(!chunk.is_empty() && chunk.len() <= 512);
        bytes.extend_from_slice(chunk);
        assert_eq!(*finished, bytes.len() == expected.len());
    }
    assert_eq!(bytes, expected);
    assert_eq!(decode_inventory(&bytes).unwrap(), value);
}
#[test]
fn catalogue_rejects_restarts_capture_interleaving_and_noncontiguous_reads() {
    let selection = inventory(1).sources[0].selection.clone();
    for bad in [
        Operation::SourcesBegin {},
        Operation::Open { selection },
        Operation::Poll {},
        Operation::Keys {},
        Operation::Observe {},
        Operation::SourcesRead { offset: 3 },
    ] {
        let (replies, calls) = exchange(
            vec![Operation::Hello {}, Operation::SourcesBegin {}, bad],
            inventory(2),
        );
        assert_eq!(calls, 1);
        assert!(matches!(replies.last(), Some(Reply::Failed { .. })));
    }
    let (replies, calls) = exchange(
        vec![Operation::Hello {}, Operation::SourcesRead { offset: 0 }],
        inventory(1),
    );
    assert_eq!(calls, 0);
    assert!(matches!(replies.last(), Some(Reply::Failed { .. })));
}
#[test]
fn catalogue_codec_rejects_positional_nested_shapes_duplicates_and_invalid_fields() {
    let value = inventory(1);
    let valid = encode_inventory(&value).unwrap();
    assert_eq!(decode_inventory(&valid).unwrap(), value);
    let json: serde_json::Value = serde_json::from_slice(&valid).unwrap();
    let mut variants = vec![serde_json::json!([json["sources"], 1])];
    for (pointer, fields) in [
        (
            "/sources/0",
            vec!["selection", "name", "phys", "capabilities"],
        ),
        ("/sources/0/selection", vec!["path", "identity", "node"]),
        (
            "/sources/0/selection/identity",
            vec!["bus", "vendor", "product", "version"],
        ),
        (
            "/sources/0/selection/node",
            vec!["filesystem", "inode", "device"],
        ),
        (
            "/sources/0/capabilities",
            vec!["ev", "key", "rel", "abs", "msc", "led", "snd", "ff", "sw"],
        ),
    ] {
        let mut bad = json.clone();
        let object = bad.pointer_mut(pointer).unwrap();
        let values = fields
            .iter()
            .map(|field| object[*field].clone())
            .collect::<Vec<_>>();
        *object = serde_json::Value::Array(values);
        variants.push(bad);
    }
    let mut bad = json.clone();
    bad["sources"][0]["selection"]["path"] = serde_json::json!([47, 0]);
    variants.push(bad);
    let mut bad = json.clone();
    bad["sources"][0]["capabilities"]["key"] = serde_json::json!([103]);
    variants.push(bad);
    let mut bad = json.clone();
    bad["sources"][0]["extra"] = serde_json::json!(1);
    variants.push(bad);
    for bad in variants {
        assert!(decode_inventory(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    let duplicate = String::from_utf8(valid).unwrap().replace(
        "\"unavailable_entries\":1",
        "\"unavailable_entries\":1,\"unavailable_entries\":1",
    );
    assert!(decode_inventory(duplicate.as_bytes()).is_err());
    assert!(decode_inventory(&vec![b' '; MAX_CATALOG_BYTES + 1]).is_err());
}
#[test]
fn worst_allowed_catalogue_and_chunk_fit_the_document_and_existing_message_bounds() {
    let mut value = inventory(256);
    let mask = [
        std::iter::repeat_n("ffffffffffffffff", 15)
            .collect::<Vec<_>>()
            .join(" ")
            .into_bytes(),
        b"  ".to_vec(),
    ]
    .concat();
    assert_eq!(mask.len(), 256);
    for (i, s) in value.sources.iter_mut().enumerate() {
        s.selection.path = [vec![b'/'], vec![255; 508], format!("{i:03}").into_bytes()].concat();
        s.selection.node = InputNodeStamp {
            filesystem: u64::MAX,
            inode: u64::MAX,
            device: u64::MAX,
        };
        s.name = Some(vec![255; 256]);
        s.phys = Some(vec![255; 256]);
        s.capabilities = RawInputCapabilities {
            ev: Some(mask.clone()),
            key: Some(mask.clone()),
            rel: Some(mask.clone()),
            abs: Some(mask.clone()),
            msc: Some(mask.clone()),
            led: Some(mask.clone()),
            snd: Some(mask.clone()),
            ff: Some(mask.clone()),
            sw: Some(mask.clone()),
        };
    }
    let bytes = encode_inventory(&value).unwrap();
    assert!(bytes.len() <= MAX_CATALOG_BYTES);
    assert_eq!(decode_inventory(&bytes).unwrap(), value);
    assert!(
        serde_json::to_vec(&Reply::SourcesChunk {
            offset: u32::MAX,
            bytes: vec![255; 512],
            finished: false
        })
        .unwrap()
        .len()
            <= MAX_BODY
    );
}

const PEER: &str = r#"import json,sys,struct,os,time
doc=bytes.fromhex(sys.argv[1]);mode=sys.argv[2];marker=sys.argv[3]
if mode=='document':doc=b'[]'
while True:
 h=sys.stdin.buffer.read(4)
 if not h:break
 m=json.loads(sys.stdin.buffer.read(struct.unpack('<I',h)[0]));q=json.loads(bytes(m['bytes']));op=q['operation']
 if op=='hello':r={'result':'hello','parent_pid':os.getppid(),'termination_guard':mode!='guard'}
 elif op=='sources_begin':r={'result':'sources_started','length':0 if mode=='zero' else 4194305 if mode=='large' else len(doc)}
 else:
  if mode=='wait':time.sleep(60)
  offset=q['offset'];chunk=list(doc[offset:offset+512]);end=offset+len(chunk)==len(doc)
  if mode=='offset':offset+=1
  if mode=='empty':chunk=[]
  if mode=='oversize':chunk=[1]*513
  if mode=='finished':end=not end
  r={'result':'sources_chunk','offset':offset,'bytes':chunk,'finished':end}
 body=json.dumps({'version':1,'id':m['id'],'bytes':list(json.dumps(r,separators=(',',':')).encode())},separators=(',',':')).encode()
 sys.stdout.buffer.write(struct.pack('<I',len(body))+body);sys.stdout.buffer.flush()
 if op=='sources_begin' and marker!='-':open(marker,'w').write('ready')
"#;
fn peer(
    pool: &razinux_service::isolated_worker::WorkerPool,
    mode: &str,
    marker: &std::path::Path,
) -> razinux_service::isolated_worker::ProcessWorker {
    let bytes = serde_json::to_vec(&inventory(4)).unwrap();
    let hex = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let mut command = std::process::Command::new("python3");
    command
        .args(["-I", "-B", "-c", PEER, &hex, mode])
        .arg(marker);
    pool.spawn("inert-source-catalogue", command).unwrap()
}
fn reaped(pool: &razinux_service::isolated_worker::WorkerPool) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while pool.active_count() != 0 && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(pool.active_count(), 0);
}
#[test]
fn parent_accepts_only_complete_guarded_contiguous_catalogues_and_reaps_every_peer() {
    use std::{
        sync::atomic::AtomicBool,
        time::{Duration, Instant},
    };
    for mode in [
        "good", "guard", "zero", "large", "offset", "empty", "oversize", "finished", "document",
    ] {
        let pool = razinux_service::isolated_worker::WorkerPool::new(1).unwrap();
        let worker = peer(&pool, mode, std::path::Path::new("-"));
        let result = super::sources_client::from_worker(
            worker,
            Instant::now() + Duration::from_secs(2),
            &AtomicBool::new(false),
        );
        if mode == "good" {
            assert_eq!(result.unwrap(), inventory(4));
        } else {
            assert!(result.is_err(), "Accepted malformed source peer: {mode}");
        }
        reaped(&pool);
    }
}
#[test]
fn catalogue_deadline_and_mid_transfer_cancellation_retire_owned_children() {
    use std::{
        sync::atomic::AtomicBool,
        time::{Duration, Instant},
    };
    let pool = razinux_service::isolated_worker::WorkerPool::new(1).unwrap();
    let worker = peer(&pool, "good", std::path::Path::new("-"));
    assert_eq!(
        super::sources_client::from_worker(
            worker,
            Instant::now() - Duration::from_millis(1),
            &AtomicBool::new(false)
        )
        .unwrap_err()
        .kind(),
        io::ErrorKind::TimedOut
    );
    reaped(&pool);
    let root = std::env::temp_dir().join(format!("rz-source-cancel-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let marker = root.join("header-seen");
    let worker = peer(&pool, "wait", &marker);
    let cancel = Arc::new(AtomicBool::new(false));
    let child_cancel = cancel.clone();
    let thread = std::thread::spawn(move || {
        super::sources_client::from_worker(
            worker,
            Instant::now() + Duration::from_secs(5),
            &child_cancel,
        )
    });
    let until = Instant::now() + Duration::from_secs(2);
    while !marker.exists() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(2));
    }
    let observed = marker.exists();
    cancel.store(true, Ordering::Release);
    let result = thread.join().unwrap();
    reaped(&pool);
    std::fs::remove_dir_all(root).unwrap();
    assert!(
        observed,
        "Peer never reached the actual catalogue header boundary"
    );
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::ConnectionAborted);
}

#[test]
fn one_shot_completion_observes_original_deadline_and_cancellation_before_success() {
    let pool = WorkerPool::new(1).unwrap();
    let mut command = Command::new("python3");
    command.args(["-I", "-B", "-c", "import time; time.sleep(30)"]);
    let worker = pool.spawn("held-one-shot", command).unwrap();
    let cancel = AtomicBool::new(false);
    let result = super::sources_client::wait_for_retirement(
        &pool,
        Instant::now() + Duration::from_millis(20),
        &cancel,
    );
    drop(worker);
    super::sources_client::wait_for_retirement(
        &pool,
        Instant::now() + Duration::from_secs(2),
        &cancel,
    )
    .unwrap();
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
    assert_eq!(pool.active_count(), 0);
    cancel.store(true, Ordering::Release);
    assert_eq!(
        super::sources_client::wait_for_retirement(
            &pool,
            Instant::now() + Duration::from_secs(2),
            &cancel
        )
        .unwrap_err()
        .kind(),
        io::ErrorKind::ConnectionAborted
    );
    cancel.store(false, Ordering::Release);
    assert_eq!(
        super::sources_client::wait_for_retirement(
            &pool,
            Instant::now() - Duration::from_millis(1),
            &cancel
        )
        .unwrap_err()
        .kind(),
        io::ErrorKind::TimedOut
    );
}
#[test]
fn one_shot_completion_confirms_collection_of_retiring_owned_child() {
    let pool = WorkerPool::new(1).unwrap();
    let mut command = Command::new("python3");
    command.args(["-I", "-B", "-c", "import time; time.sleep(30)"]);
    let worker = pool.spawn("retiring-one-shot", command).unwrap();
    drop(worker);
    super::sources_client::wait_for_retirement(
        &pool,
        Instant::now() + Duration::from_secs(2),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(pool.active_count(), 0);
}
