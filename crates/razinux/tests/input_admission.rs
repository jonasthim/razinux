//! Preflight only; no host input or device stream is opened.
use razinux::input_worker::{RecorderInput, Selection};
use razinux_platform::{input_capture::InputIdentity, input_sources::InputNodeStamp};
use razinux_service::isolated_worker::WorkerPool;
use std::{io, path::Path, sync::atomic::AtomicBool, time::Duration};

#[test]
fn invalid_or_cancelled_admission_cannot_spawn_the_selected_executable() {
    let pool = WorkerPool::new(1).unwrap();
    let selection = Selection {
        path: b"/unused-input".to_vec(),
        identity: InputIdentity {
            bus: 6,
            vendor: 0,
            product: 0,
            version: 1,
        },
        node: InputNodeStamp {
            filesystem: 6,
            inode: 137,
            device: 3394,
        },
    };
    let binary = Path::new("/nonexistent-admission-worker-must-not-spawn");
    for (timeout, cancel, kind) in [
        (Duration::ZERO, false, io::ErrorKind::InvalidInput),
        (Duration::from_secs(31), false, io::ErrorKind::InvalidInput),
        (
            Duration::from_secs(1),
            true,
            io::ErrorKind::ConnectionAborted,
        ),
    ] {
        let error = match RecorderInput::spawn(
            binary,
            &pool,
            "preflight",
            selection.clone(),
            timeout,
            &AtomicBool::new(cancel),
        ) {
            Ok(_) => panic!("invalid/cancelled admission opened"),
            Err(e) => e,
        };
        assert_eq!(error.kind(), kind);
        assert_eq!(pool.active_count(), 0);
    }
}
