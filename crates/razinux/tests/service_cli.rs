use std::{
    fs,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
struct Run {
    root: PathBuf,
    child: Option<Child>,
}
impl Drop for Run {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}
fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_razinux"))
}

#[test]
fn synapse_macro_import_commits_through_a_storage_only_resident() {
    use razinux_service::session::Client;

    let root = std::env::temp_dir().join(format!(
        "rz-cli-macro-{}",
        razinux_core::ProfileId::new_v4()
    ));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    let mut run = Run { root, child: None };
    run.child = Some(
        command()
            .args(["service", "run", "--devices", "off", "--runtime-dir"])
            .arg(&run.root)
            .arg("--state-dir")
            .arg(run.root.join("state"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let until = Instant::now() + Duration::from_secs(5);
    let mut client = loop {
        if let Ok(client) = Client::connect(&run.root) {
            break client;
        }
        assert!(run.child.as_mut().unwrap().try_wait().unwrap().is_none());
        assert!(
            Instant::now() < until,
            "storage-only resident did not start"
        );
        thread::sleep(Duration::from_millis(10));
    };
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let import = |name| {
        command()
            .arg("import-synapse4-macro")
            .arg(fixture.join(name))
            .args(["1", "--runtime-dir"])
            .arg(&run.root)
            .output()
            .unwrap()
    };
    assert!(client.load_workspace().unwrap().is_none());
    assert!(!import("naga-profile-reference.synapse4").status.success());
    assert!(client.load_workspace().unwrap().is_none());
    let valid = import("recorded-keys.synapse4");
    assert!(
        valid.status.success(),
        "{}",
        String::from_utf8_lossy(&valid.stderr)
    );
    let snapshot = client.load_workspace().unwrap().unwrap();
    assert_eq!(snapshot.generation, 1);
    assert_eq!(snapshot.workspace.macros.len(), 1);
    assert_eq!(snapshot.workspace.macros[0].name, "Recorded keys");
    assert!(snapshot.workspace.profiles.is_empty());
    assert!(!import("recorded-keys.synapse4").status.success());
    assert_eq!(client.load_workspace().unwrap().unwrap().generation, 1);
    client.shutdown().unwrap();
    assert!(run.child.as_mut().unwrap().wait().unwrap().success());
}

#[test]
fn actual_user_service_status_shutdown_and_restart_use_an_isolated_runtime() {
    let root = std::env::temp_dir().join(format!(
        "rz-cli-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    let mut run = Run { root, child: None };
    let mut previous_instance = None;
    for crash in [false, true, false] {
        run.child = Some(
            command()
                .args(["service", "run", "--runtime-dir"])
                .arg(&run.root)
                .arg("--state-dir")
                .arg(run.root.join("state"))
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        if fs::metadata("/proc/self").unwrap().uid() == 0 {
            let status = run.child.as_mut().unwrap().wait().unwrap();
            assert!(!status.success());
            return;
        }
        let until = Instant::now() + Duration::from_secs(5);
        let status = loop {
            let status = command()
                .args(["service", "status", "--runtime-dir"])
                .arg(&run.root)
                .output()
                .unwrap();
            if status.status.success() {
                break status;
            }
            assert!(
                Instant::now() < until,
                "service never became available: {}",
                String::from_utf8_lossy(&status.stderr)
            );
            thread::sleep(Duration::from_millis(10));
        };
        let text = String::from_utf8(status.stdout).unwrap();
        assert!(text.contains("Workspace: connected"));
        assert!(text.contains("Device control: not connected"));
        assert!(text.contains("Instance:"));
        let instance = text
            .lines()
            .find(|line| line.starts_with("Instance:"))
            .unwrap()
            .to_owned();
        assert_ne!(previous_instance.as_ref(), Some(&instance));
        previous_instance = Some(instance);
        if crash {
            let mut child = run.child.take().unwrap();
            child.kill().unwrap();
            child.wait().unwrap();
            assert!(run.root.join("razinux/session.sock").exists());
            continue;
        }
        let stop = command()
            .args(["service", "stop", "--runtime-dir"])
            .arg(&run.root)
            .output()
            .unwrap();
        assert!(
            stop.status.success(),
            "{}",
            String::from_utf8_lossy(&stop.stderr)
        );
        assert!(
            String::from_utf8(stop.stdout)
                .unwrap()
                .contains("Shutdown accepted")
        );
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = run.child.as_mut().unwrap().try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            assert!(Instant::now() < until, "service did not stop");
            thread::sleep(Duration::from_millis(10));
        }
        run.child = None;
        assert!(
            !command()
                .args(["service", "status", "--runtime-dir"])
                .arg(&run.root)
                .status()
                .unwrap()
                .success()
        );
    }
}
#[test]
fn absent_runtime_and_unknown_service_arguments_fail_without_starting_a_service() {
    for args in [
        vec!["service", "status"],
        vec!["service", "run", "--unknown"],
        vec!["service", "other"],
    ] {
        let output = command()
            .args(args)
            .env_remove("XDG_RUNTIME_DIR")
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn actual_service_process_owns_persistence_after_clients_disconnect() {
    let root = std::env::temp_dir().join(format!("rz-cli-storage-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    let state = root.join("state");
    let mut run = Run { root, child: None };
    run.child = Some(
        command()
            .args(["service", "run", "--runtime-dir"])
            .arg(&run.root)
            .arg("--state-dir")
            .arg(&state)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let until = Instant::now() + Duration::from_secs(3);
    let mut client = loop {
        if let Ok(mut c) = razinux_service::session::Client::connect(&run.root)
            && c.status().is_ok_and(|s| s.workspace_ready)
        {
            break c;
        }
        assert!(Instant::now() < until, "storage service did not start");
        thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(client.save_workspace(None, &Default::default()).unwrap(), 1);
    drop(client);
    let snapshot = razinux_service::session::Client::connect(&run.root)
        .unwrap()
        .load_workspace()
        .unwrap()
        .unwrap();
    assert_eq!(snapshot.generation, 1);
    razinux_service::session::Client::connect(&run.root)
        .unwrap()
        .shutdown()
        .unwrap();
    run.child.as_mut().unwrap().wait().unwrap();
    run.child = None;
    assert!(state.join("workspace.sqlite3").exists());
}
#[test]
fn actual_storage_only_service_reports_disabled_inventory_and_does_not_fake_a_scan() {
    let root = std::env::temp_dir().join(format!(
        "rz-cli-inventory-{}",
        razinux_core::ProfileId::new_v4()
    ));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    let mut run = Run { root, child: None };
    run.child = Some(
        command()
            .args(["service", "run", "--devices", "off", "--runtime-dir"])
            .arg(&run.root)
            .arg("--state-dir")
            .arg(run.root.join("state"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let until = Instant::now() + Duration::from_secs(5);
    let status = loop {
        if let Some(exit) = run.child.as_mut().unwrap().try_wait().unwrap() {
            panic!("service exited before startup: {exit}");
        }
        let result = command()
            .args(["service", "status", "--runtime-dir"])
            .arg(&run.root)
            .output()
            .unwrap();
        if result.status.success() {
            break result;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(10));
    };
    assert!(String::from_utf8_lossy(&status.stdout).contains("Inventory: disabled"));
    let inventory = command()
        .args(["service", "inventory", "--runtime-dir"])
        .arg(&run.root)
        .output()
        .unwrap();
    assert!(!inventory.status.success());
    let text = String::from_utf8_lossy(&inventory.stdout);
    assert!(text.contains("Inventory: disabled"));
    assert!(!text.contains("No Razer HID interfaces"));
    let refresh = command()
        .args(["service", "rescan", "--runtime-dir"])
        .arg(&run.root)
        .output()
        .unwrap();
    assert!(!refresh.status.success());
    assert!(
        command()
            .args(["service", "stop", "--runtime-dir"])
            .arg(&run.root)
            .status()
            .unwrap()
            .success()
    );
}

#[test]
fn blackshark_usb_eq_cli_uses_the_selected_parent_and_rechecks_the_graph() {
    use razinux_core::{
        ProfileId,
        audio_inventory::{PlaybackObservation, PlaybackSink, UsbPlaybackParent},
        inventory::{UsbGeneration, UsbParent},
        ipc::{EqualizerRoutePhase, EqualizerRouteStatus},
    };
    use razinux_service::session::Server;
    use std::sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    };

    if fs::metadata("/proc/self").unwrap().uid() == 0 {
        return;
    }
    let root = std::env::temp_dir().join(format!("rz-cli-usb-eq-{}", ProfileId::new_v4()));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    let run = Run { root, child: None };
    let device_path = "/sys/devices/testing/usb6/6-6";
    let device = UsbParent {
        generation: UsbGeneration {
            sysfs_path: device_path.as_bytes().to_vec(),
            device: 23,
            inode: 420,
            changed: 100,
            changed_ns: 7,
        },
        vendor_id: 0x1532,
        product_id: 0x0555,
        product: Some("BlackShark V2 Pro".into()),
    };
    let observation = PlaybackObservation {
        graph_cookie: 8,
        sinks: vec![PlaybackSink {
            serial: 25,
            node_name: "fixture-sink-25".into(),
            stereo: true,
            usb: Some(UsbPlaybackParent {
                alsa_card: 4,
                pipewire_device_serial: 39,
                parent: device.clone(),
            }),
        }],
    };
    let graph = Arc::new(AtomicU8::new(0));
    let read = Arc::clone(&graph);
    let (started, calls) = std::sync::mpsc::channel();
    let server = Server::bind_state(&run.root, &run.root.join("state"))
        .unwrap()
        .with_audio_playback_reader(move || {
            let mut observed = observation.clone();
            match read.load(Ordering::Acquire) {
                1 => read.store(2, Ordering::Release),
                2 => observed.graph_cookie += 1,
                _ => {}
            }
            Ok(observed)
        })
        .with_equalizer_route(move |request, usb, _, ready| {
            started.send((request, usb)).unwrap();
            ready();
            Ok(())
        });
    let stop = server.shutdown_handle();
    let resident = thread::spawn(move || server.run());
    let gains = run.root.join("gains.json");
    fs::write(&gains, serde_json::to_vec(&[0.0; 31]).unwrap()).unwrap();
    let reference = run.root.join("fixture-reference.json");
    let invoke = |path: &str, consent| {
        let mut process = command();
        process
            .env("XDG_RUNTIME_DIR", &run.root)
            .args([
                "blackshark-eq",
                "resident",
                "start-usb",
                path,
                "--target-serial",
                "25",
                "--target-cookie",
                "8",
                "--reference",
            ])
            .arg(&reference)
            .arg("--gains")
            .arg(&gains);
        if consent {
            process.arg("--consent");
        }
        process.output().unwrap()
    };
    assert!(!invoke(device_path, false).status.success());
    assert!(
        !invoke("/sys/devices/testing/usb6/6-7", true)
            .status
            .success()
    );
    graph.store(1, Ordering::Release);
    let stale = invoke(device_path, true);
    assert!(!stale.status.success());
    assert!(
        String::from_utf8_lossy(&stale.stderr)
            .contains("The selected stereo sink or USB connection changed")
    );
    assert!(calls.try_recv().is_err());

    graph.store(0, Ordering::Release);
    let result = invoke(device_path, true);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let status: EqualizerRouteStatus = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(status.phase, EqualizerRoutePhase::Starting);
    let (applied, scope) = calls.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!((applied.graph_cookie, applied.target_serial), (8, 25));
    assert_eq!(scope, Some(device));
    stop.stop().unwrap();
    resident.join().unwrap().unwrap();
}
