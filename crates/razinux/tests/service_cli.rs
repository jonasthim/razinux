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
