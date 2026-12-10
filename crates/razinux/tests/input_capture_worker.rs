//! Host-safe process/protocol tests. No input node is opened.
use razinux::input_worker::{CaptureSession, Selection};
use razinux_platform::{input_capture::InputIdentity, input_sources::InputNodeStamp};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

fn identity() -> InputIdentity {
    InputIdentity {
        bus: 3,
        vendor: 0x1234,
        product: 1,
        version: 1,
    }
}
#[test]
fn selection_preserves_byte_paths_and_rejects_ambiguous_or_unbounded_paths() {
    let s = Selection {
        path: vec![b'/', b'x', 255],
        node: InputNodeStamp {
            filesystem: 6,
            inode: 137,
            device: 3394,
        },
        identity: identity(),
    };
    s.validate().unwrap();
    let bytes = serde_json::to_vec(&s).unwrap();
    assert_eq!(serde_json::from_slice::<Selection>(&bytes).unwrap(), s);
    for path in [
        vec![],
        b"relative".to_vec(),
        b"/x\0y".to_vec(),
        vec![b'/'; 513],
    ] {
        assert!(
            Selection {
                path,
                node: s.node,
                identity: identity()
            }
            .validate()
            .is_err()
        );
    }
    assert!(
        serde_json::from_slice::<Selection>(
            br#"{"path":[47],"identity":{"bus":3,"vendor":1,"product":1,"version":1},"node":{"filesystem":6,"inode":137,"device":3394},"extra":1}"#
        )
        .is_err()
    );
}
#[test]
fn actual_guarded_child_refuses_a_private_regular_file_without_changing_it() {
    let root = std::env::temp_dir().join(format!("razinux-input-role-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("inert-regular-file");
    std::fs::write(&path, b"not an input device").unwrap();
    let pool = WorkerPool::new(1).unwrap();
    let selection = Selection::new(
        &path,
        identity(),
        InputNodeStamp::from_metadata(&std::fs::metadata(&path).unwrap()),
    )
    .unwrap();
    let result = CaptureSession::spawn(
        Path::new(env!("CARGO_BIN_EXE_razinux")),
        &pool,
        "inert-file",
        selection,
        Duration::from_secs(3),
        &AtomicBool::new(false),
    );
    let error = match result {
        Err(error) => error,
        Ok(_) => panic!("A regular file must not become an input source"),
    };
    if razinux_platform::hid::current_user_id() == 0 {
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(
            error.to_string(),
            "Input workers must run as the ordinary desktop user"
        );
    } else {
        assert_eq!(error.to_string(), "Expected a character input device");
    }
    let until = Instant::now() + Duration::from_secs(3);
    while pool.active_count() != 0 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(pool.active_count(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), b"not an input device");
    std::fs::remove_dir_all(root).unwrap();
}
