use razinux_core::{
    ProfileId,
    ipc::{EQUALIZER_BANDS, EqualizerGains, EqualizerRoutePhase as Phase, EqualizerRouteRequest},
};
use razinux_service::session::{Client, Server};
use std::{
    fs, io,
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

struct PrivateDirectory(PathBuf);

impl PrivateDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("rz-equalizer-{}", ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
        Self(path)
    }
}

impl Drop for PrivateDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_resident_owns_the_filter_after_client_disconnect_and_until_stop_or_shutdown() {
    let runtime = PrivateDirectory::new();
    let state = PrivateDirectory::new();
    let starts = Arc::new(AtomicUsize::new(0));
    let stops = Arc::new(AtomicUsize::new(0));
    let started = Arc::clone(&starts);
    let stopped = Arc::clone(&stops);
    let mut bands = [0.0; EQUALIZER_BANDS];
    bands[3] = 3.125;
    let gains = EqualizerGains::try_from(bands).unwrap();
    let server = Server::bind_state(&runtime.0, &state.0)
        .unwrap()
        .with_equalizer_route(move |request, cancel, ready| {
            assert_eq!(request.gains, gains);
            started.fetch_add(1, Ordering::Release);
            if request.graph_cookie == 9 {
                return Err(io::Error::other("PipeWire graph changed\nRead again"));
            }
            ready();
            while !cancel.load(Ordering::Acquire) {
                thread::park_timeout(Duration::from_millis(10));
            }
            stopped.fetch_add(1, Ordering::Release);
            Ok(())
        });
    let shutdown = server.shutdown_handle();
    let worker = thread::spawn(move || server.run());
    let connect = || Client::connect(&runtime.0).unwrap();
    let request = EqualizerRouteRequest {
        target_serial: 25,
        graph_cookie: 8,
        reference: b"/reference.json".to_vec(),
        gains,
    };
    assert!(connect().observe_equalizer().unwrap().is_none());
    assert_eq!(
        connect()
            .start_equalizer(request.clone(), false)
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(starts.load(Ordering::Acquire), 0);

    let initial = connect().start_equalizer(request.clone(), true).unwrap();
    assert_eq!(initial.phase, Phase::Starting);
    let wait = |job, expected| {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let status = connect().observe_equalizer().unwrap().unwrap();
            assert_eq!(status.job, job);
            if status.phase == expected {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "Expected {expected:?}; got {status:?}"
            );
            thread::sleep(Duration::from_millis(10));
        }
    };
    wait(initial.job, Phase::FilterLoaded);
    assert_eq!(
        connect()
            .stop_equalizer(ProfileId::new_v4())
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(
        connect()
            .start_equalizer(request.clone(), true)
            .unwrap_err()
            .kind(),
        io::ErrorKind::WouldBlock
    );

    let mut maintenance = connect();
    let status = maintenance.status().unwrap();
    assert_eq!(
        maintenance
            .shutdown_idle(status.instance, status.workspace_directory.unwrap())
            .unwrap_err()
            .kind(),
        io::ErrorKind::WouldBlock
    );

    connect().stop_equalizer(initial.job).unwrap();
    wait(initial.job, Phase::Stopped);
    assert_eq!(stops.load(Ordering::Acquire), 1);

    let rejected = connect()
        .start_equalizer(
            EqualizerRouteRequest {
                graph_cookie: 9,
                ..request.clone()
            },
            true,
        )
        .unwrap();
    wait(
        rejected.job,
        Phase::Failed {
            message: "PipeWire graph changed Read again".into(),
        },
    );

    let last = connect().start_equalizer(request, true).unwrap();
    wait(last.job, Phase::FilterLoaded);
    shutdown.stop().unwrap();
    worker.join().unwrap().unwrap();
    assert_eq!(stops.load(Ordering::Acquire), 2);
}
