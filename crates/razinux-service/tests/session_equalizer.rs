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
        .with_equalizer_route(move |request, usb, cancel, ready| {
            assert_eq!(request.gains, gains);
            assert!(usb.is_none());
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

#[test]
fn usb_equalizer_requires_the_selected_blackshark_in_a_fresh_graph() {
    use razinux_core::{
        audio_inventory::{PlaybackObservation, PlaybackSink, UsbPlaybackParent},
        inventory::{UsbGeneration, UsbParent},
    };
    use std::sync::Mutex;

    let runtime = PrivateDirectory::new();
    let state = PrivateDirectory::new();
    // Synthetic BlackShark products use the USB/ALSA relationship measured on
    // Linux and the IDs recovered from the pinned INFs. No hardware is opened.
    let selected = UsbParent {
        generation: UsbGeneration {
            sysfs_path: b"/sys/devices/testing/usb6/6-6".to_vec(),
            device: 23,
            inode: 420,
            changed: 100,
            changed_ns: 7,
        },
        vendor_id: 0x1532,
        product_id: 0x0528,
        product: Some("BlackShark V2 Pro".into()),
    };
    let mut other = selected.clone();
    other.generation.inode += 1;
    let mut next_model = selected.clone();
    next_model.product_id = 0x0555;
    next_model.generation.inode += 2;
    let usb_sink = |serial, parent, stereo| PlaybackSink {
        serial,
        node_name: format!("fixture-sink-{serial}"),
        stereo,
        usb: Some(UsbPlaybackParent {
            alsa_card: 4,
            pipewire_device_serial: 39,
            parent,
        }),
    };
    let inventory = Arc::new(Mutex::new(PlaybackObservation {
        graph_cookie: 8,
        sinks: vec![
            usb_sink(24, selected.clone(), true),
            usb_sink(25, selected.clone(), true),
            usb_sink(26, other, true),
            usb_sink(27, selected.clone(), false),
            usb_sink(28, next_model.clone(), true),
            PlaybackSink {
                serial: 29,
                node_name: "unknown-usb".into(),
                stereo: true,
                usb: None,
            },
        ],
    }));
    let reads = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&inventory);
    let queried = Arc::clone(&reads);
    let (started, calls) = std::sync::mpsc::channel();
    let server = Server::bind_state(&runtime.0, &state.0)
        .unwrap()
        .with_audio_playback_reader(move || {
            queried.fetch_add(1, Ordering::AcqRel);
            Ok(observed.lock().unwrap().clone())
        })
        .with_equalizer_route(move |request, usb, cancel, ready| {
            started.send((request, usb)).unwrap();
            ready();
            while !cancel.load(Ordering::Acquire) {
                thread::park_timeout(Duration::from_millis(10));
            }
            Ok(())
        });
    let shutdown = server.shutdown_handle();
    let resident = thread::spawn(move || server.run());
    let connect = || Client::connect(&runtime.0).unwrap();
    let request = EqualizerRouteRequest {
        target_serial: 25,
        graph_cookie: 8,
        reference: b"/fixture-reference.json".to_vec(),
        gains: EqualizerGains::try_from([0.0; EQUALIZER_BANDS]).unwrap(),
    };
    let mut unknown_model = selected.clone();
    unknown_model.product_id = 0xffff;
    for (device, consent) in [(selected.clone(), false), (unknown_model, true)] {
        assert_eq!(
            connect()
                .start_usb_equalizer(device, request.clone(), consent)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
    }
    assert_eq!(reads.load(Ordering::Acquire), 0);
    for serial in [26, 27, 29, 99] {
        let wrong_sink = EqualizerRouteRequest {
            target_serial: serial,
            ..request.clone()
        };
        assert_eq!(
            connect()
                .start_usb_equalizer(selected.clone(), wrong_sink, true)
                .unwrap_err()
                .kind(),
            io::ErrorKind::Unsupported
        );
    }
    let mut previous = selected.clone();
    previous.generation.changed_ns -= 1;
    assert_eq!(
        connect()
            .start_usb_equalizer(previous, request.clone(), true)
            .unwrap_err()
            .kind(),
        io::ErrorKind::Unsupported
    );
    inventory.lock().unwrap().graph_cookie = 9;
    assert_eq!(
        connect()
            .start_usb_equalizer(selected.clone(), request.clone(), true)
            .unwrap_err()
            .kind(),
        io::ErrorKind::Unsupported
    );
    assert!(calls.try_recv().is_err());
    assert!(connect().observe_equalizer().unwrap().is_none());

    let new_request = EqualizerRouteRequest {
        graph_cookie: 9,
        ..request
    };
    let mut renamed = selected;
    renamed.product = Some("A different display label".into());
    let initial = connect()
        .start_usb_equalizer(renamed.clone(), new_request.clone(), true)
        .unwrap();
    assert_eq!(initial.phase, Phase::Starting);
    assert_eq!(
        calls.recv_timeout(Duration::from_secs(2)).unwrap(),
        (new_request.clone(), Some(renamed))
    );
    connect().stop_equalizer(initial.job).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while connect().observe_equalizer().unwrap().unwrap().phase != Phase::Stopped {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(5));
    }
    let newer_model = EqualizerRouteRequest {
        target_serial: 28,
        ..new_request
    };
    let initial = connect()
        .start_usb_equalizer(next_model.clone(), newer_model.clone(), true)
        .unwrap();
    assert_eq!(initial.target_serial, 28);
    assert_eq!(
        calls.recv_timeout(Duration::from_secs(2)).unwrap(),
        (newer_model, Some(next_model))
    );
    shutdown.stop().unwrap();
    resident.join().unwrap().unwrap();
}

#[test]
fn leviathan_route_shares_resident_ownership_and_validates_kind_and_level() {
    use razinux_core::ipc::{
        EqualizerRouteStatus, LeviathanStereoRouteRequest, PlaybackEqualizerSettings,
        PlaybackRouteKind,
    };

    let runtime = PrivateDirectory::new();
    let state = PrivateDirectory::new();
    let starts = Arc::new(AtomicUsize::new(0));
    let stopped = Arc::new(AtomicUsize::new(0));
    let provider_starts = starts.clone();
    let provider_stops = stopped.clone();
    let server = Server::bind_state(&runtime.0, &state.0)
        .unwrap()
        .with_equalizer_route(|_, _, _, _| panic!("the wrong route provider was invoked"))
        .with_leviathan_stereo_route(move |request, usb, cancel, ready| {
            assert_eq!(request.dialogue_level, Some(100));
            assert!(usb.is_none());
            let index = provider_starts.fetch_add(1, Ordering::Release);
            if index == 0 {
                assert!(request.equalizer.is_none());
            } else {
                let settings = request.equalizer.unwrap();
                assert_eq!(settings.reference, b"/reference.json");
                assert_eq!(
                    <[f32; EQUALIZER_BANDS]>::from(settings.gains),
                    [6.0; EQUALIZER_BANDS]
                );
            }
            ready();
            while !cancel.load(Ordering::Acquire) {
                thread::park_timeout(Duration::from_millis(10));
            }
            provider_stops.fetch_add(1, Ordering::Release);
            Ok(())
        });
    let shutdown = server.shutdown_handle();
    let worker = thread::spawn(move || server.run());
    let connect = || Client::connect(&runtime.0).unwrap();
    let request = LeviathanStereoRouteRequest {
        graph_cookie: 8,
        target_serial: 25,
        dialogue_level: Some(100),
        equalizer: None,
    };
    assert!(
        connect()
            .start_leviathan_stereo(request.clone(), false)
            .is_err()
    );
    assert!(
        connect()
            .start_leviathan_stereo(
                LeviathanStereoRouteRequest {
                    dialogue_level: Some(101),
                    ..request.clone()
                },
                true
            )
            .is_err()
    );
    let invalid = LeviathanStereoRouteRequest {
        equalizer: Some(PlaybackEqualizerSettings {
            reference: b"relative.json".to_vec(),
            gains: EqualizerGains::try_from([6.0; EQUALIZER_BANDS]).unwrap(),
        }),
        ..request.clone()
    };
    assert!(connect().start_leviathan_stereo(invalid, true).is_err());
    assert_eq!(starts.load(Ordering::Acquire), 0);
    let route = connect()
        .start_leviathan_stereo(request.clone(), true)
        .unwrap();
    assert_eq!(route.processor, PlaybackRouteKind::LeviathanStereo);
    assert_eq!(route.phase, Phase::Starting);
    let wait = |route: &EqualizerRouteStatus, phase| {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let status = connect().observe_equalizer().unwrap().unwrap();
            assert_eq!(status.job, route.job);
            assert_eq!(status.processor, route.processor);
            if status.phase == phase {
                return;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(10));
        }
    };
    wait(&route, Phase::FilterLoaded);
    let other = EqualizerRouteRequest {
        graph_cookie: 8,
        target_serial: 25,
        reference: b"/reference.json".to_vec(),
        gains: EqualizerGains::try_from([0.0; EQUALIZER_BANDS]).unwrap(),
    };
    assert_eq!(
        connect().start_equalizer(other, true).unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
    connect().stop_equalizer(route.job).unwrap();
    wait(&route, Phase::Stopped);
    assert_eq!(stopped.load(Ordering::Acquire), 1);
    let request = LeviathanStereoRouteRequest {
        equalizer: Some(PlaybackEqualizerSettings {
            reference: b"/reference.json".to_vec(),
            gains: EqualizerGains::try_from([6.0; EQUALIZER_BANDS]).unwrap(),
        }),
        ..request
    };
    let nonflat = connect().start_leviathan_stereo(request, true).unwrap();
    assert_eq!(
        nonflat.processor,
        PlaybackRouteKind::LeviathanStereoEqualizer
    );
    wait(&nonflat, Phase::FilterLoaded);
    connect().stop_equalizer(nonflat.job).unwrap();
    wait(&nonflat, Phase::Stopped);
    assert_eq!(stopped.load(Ordering::Acquire), 2);
    shutdown.stop().unwrap();
    worker.join().unwrap().unwrap();
}
