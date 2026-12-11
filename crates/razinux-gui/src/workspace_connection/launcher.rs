//! Own and reap only the helper this launcher starts.
use super::ServiceConfig;
use std::{
    ffi::OsStr,
    fs,
    io::{self, Read},
    os::unix::{fs::DirBuilderExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::{Duration, Instant},
};
pub(super) struct Startup {
    pub exited: Receiver<String>,
    control: Option<SyncSender<()>>,
}
impl Startup {
    pub fn detach(&mut self) {
        self.control = None;
    }
    fn cancel(&mut self) {
        if let Some(control) = self.control.take() {
            let _ = control.send(());
        }
    }
}
impl Drop for Startup {
    fn drop(&mut self) {
        self.cancel();
    }
}

pub(super) fn launch(config: &ServiceConfig) -> Result<Startup, String> {
    let (children, child_rx) = mpsc::sync_channel::<(Child, Option<PathBuf>)>(1);
    let (exited, exit_rx) = mpsc::sync_channel(1);
    let (control, cancel) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("razinux-service-reaper".into())
        .spawn(move || {
            let Ok((child, cache)) = child_rx.recv() else {
                return;
            };
            let message = reap(child, cancel);
            if let Some(cache) = cache {
                let _ = fs::remove_dir_all(cache);
            }
            let _ = exited.send(message);
        })
        .map_err(|e| e.to_string())?;
    let child = spawn_child(config).map_err(|e| {
        format!("Cannot start the sibling razinux session helper; build/install the complete workspace: {e}")
    })?;
    children.send(child).map_err(|mut e| {
        terminate(&mut e.0.0);
        if let Some(cache) = e.0.1 {
            let _ = fs::remove_dir_all(cache);
        }
        "Session reaper stopped before taking ownership".to_owned()
    })?;
    Ok(Startup {
        exited: exit_rx,
        control: Some(control),
    })
}
pub(crate) fn in_appimage(executable: &Path, appdir: Option<&OsStr>) -> bool {
    appdir
        .map(Path::new)
        .filter(|path| path.is_absolute())
        .is_some_and(|path| {
            executable
                .parent()
                .and_then(|parent| parent.canonicalize().ok())
                .zip(path.join("usr/bin").canonicalize().ok())
                .is_some_and(|(binary, bundle)| binary == bundle)
        })
}

fn service_command(
    config: &ServiceConfig,
    image: Option<&OsStr>,
    appdir: Option<&OsStr>,
) -> io::Result<(Command, Option<PathBuf>)> {
    // APPIMAGE may belong to a terminal that launched a native installation.
    let own_appdir = in_appimage(&config.executable, appdir);
    let image = image.filter(|_| own_appdir).map(Path::new);
    let mut command;
    let cache;
    if let Some(image) = image {
        if !image.is_absolute() || !image.is_file() {
            return Err(io::Error::other(
                "The original Razinux AppImage is unavailable; reopen it from its saved location",
            ));
        }
        let owned = config
            .state
            .join(format!(".appimage-{}", razinux_core::ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&owned)?;
        // This supervisor remains alive after GUI exit. Its runtime extraction
        // is separate from the window's mount/cache, and is retired on stop.
        command = Command::new("/bin/sh");
        command.args(["-c", "cache=$1; shift; trap '/bin/rm -rf -- \"$cache\"' EXIT; trap 'exit 143' HUP INT TERM; \"$@\"", "razinux-appimage-service"])
            .arg(&owned).arg(image).args(["--appimage-extract-and-run", "--razinux-cli"])
            .env("TMPDIR", &owned).env_remove("APPDIR").env_remove("NO_CLEANUP").env_remove("TARGET_APPIMAGE");
        cache = Some(owned);
    } else {
        command = Command::new(&config.executable);
        cache = None;
    }
    command
        .args(["service", "run", "--runtime-dir"])
        .arg(&config.runtime)
        .arg("--state-dir")
        .arg(&config.state)
        .args(["--devices", if config.devices { "native" } else { "off" }])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .process_group(0);
    Ok((command, cache))
}
fn spawn_child(config: &ServiceConfig) -> io::Result<(Child, Option<PathBuf>)> {
    let (mut command, cache) = service_command(
        config,
        std::env::var_os("APPIMAGE").as_deref(),
        std::env::var_os("APPDIR").as_deref(),
    )?;
    let deadline = Instant::now() + Duration::from_millis(200);
    loop {
        let result = command.spawn();
        match result {
            // A concurrent fork can briefly inherit a just-closed writable fd.
            // Retry only exec's ETXTBSY; no successful child is ever replayed.
            Err(ref error)
                if error.raw_os_error() == Some(rustix::io::Errno::TXTBSY.raw_os_error())
                    && Instant::now() < deadline =>
            {
                thread::sleep(Duration::from_millis(10));
            }
            Ok(child) => return Ok((child, cache)),
            Err(error) => {
                if let Some(cache) = cache {
                    let _ = fs::remove_dir_all(cache);
                }
                return Err(error);
            }
        }
    }
}
fn terminate(child: &mut Child) {
    // The unreaped direct child reserves this fresh group ID until wait().
    if let Some(pid) =
        rustix::process::Pid::from_raw(child.id() as i32).filter(|p| p.as_raw_nonzero().get() > 1)
    {
        let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::TERM);
        thread::sleep(Duration::from_millis(30));
        let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
    }
    let _ = child.wait();
}
fn capture(stderr: &mut impl Read, message: &mut Vec<u8>, bounded: bool) -> io::Result<()> {
    let mut chunk = [0; 1024];
    let mut reads = 0;
    loop {
        match stderr.read(&mut chunk) {
            Ok(0) => return Ok(()),
            Ok(n) => {
                let take = n.min(4096 - message.len());
                message.extend_from_slice(&chunk[..take]);
                reads += 1;
                if bounded && reads >= 16 {
                    return Ok(());
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(()),
            Err(e) => return Err(e),
        }
    }
}
fn reap(mut child: Child, control: Receiver<()>) -> String {
    let mut message = Vec::new();
    let Some(mut stderr) = child.stderr.take() else {
        terminate(&mut child);
        return "Session helper diagnostic pipe is unavailable".into();
    };
    let flags = match rustix::fs::fcntl_getfl(&stderr).and_then(|flags| {
        rustix::fs::fcntl_setfl(&stderr, flags | rustix::fs::OFlags::NONBLOCK)?;
        Ok(flags)
    }) {
        Ok(flags) => flags,
        Err(e) => {
            terminate(&mut child);
            return format!("Session helper pipe setup failed: {e}");
        }
    };
    let result = loop {
        if capture(&mut stderr, &mut message, true).is_err() {
            terminate(&mut child);
            break child.wait();
        }
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => {}
            Err(e) => {
                terminate(&mut child);
                break Err(e);
            }
        }
        match control.try_recv() {
            Ok(()) => {
                terminate(&mut child);
                break child.wait();
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                if rustix::fs::fcntl_setfl(&stderr, flags).is_err() {
                    terminate(&mut child);
                } else {
                    let _ = capture(&mut stderr, &mut message, false);
                }
                break child.wait();
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
        thread::sleep(Duration::from_millis(10));
    };
    let text = String::from_utf8_lossy(&message);
    if text.trim().is_empty() {
        format!("Session helper exited before it became available: {result:?}")
    } else {
        text.trim().into()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::DirBuilderExt;
    use std::{fs, os::unix::fs::PermissionsExt};
    #[test]
    fn appimage_service_uses_an_owned_extraction_and_keeps_native_launches_separate() {
        use std::{ffi::OsStr, path::PathBuf};
        let root = std::env::temp_dir().join(format!(
            "rz-appimage-launch-{}",
            razinux_core::ProfileId::new_v4()
        ));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let appdir = root.join("mount");
        fs::create_dir_all(appdir.join("usr/bin")).unwrap();
        let helper = appdir.join("usr/bin/razinux");
        fs::write(&helper, "unused").unwrap();
        let image = root.join("Razinux.AppImage");
        fs::write(&image, "#!/bin/sh\n[ \"$1\" = --appimage-extract-and-run ] || exit 30\n[ \"$2\" = --razinux-cli ] || exit 31\n[ -z \"${APPDIR:-}\" ] || exit 32\nprintf '%s' \"$TMPDIR\" > \"$TMPDIR/extraction\"\n").unwrap();
        fs::set_permissions(&image, fs::Permissions::from_mode(0o700)).unwrap();
        let config = ServiceConfig {
            runtime: root.clone(),
            state: root.clone(),
            executable: helper,
            devices: false,
        };
        let (mut command, cache) =
            service_command(&config, Some(image.as_os_str()), Some(appdir.as_os_str())).unwrap();
        let cache = cache.unwrap();
        assert_eq!(cache.parent(), Some(root.as_path()));
        assert_eq!(
            fs::metadata(&cache).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert!(command.status().unwrap().success());
        assert!(
            !cache.exists(),
            "supervisor must remove its own extraction after service exit"
        );
        let mut native = config.clone();
        native.executable = PathBuf::from("/usr/bin/razinux");
        let (command, cache) =
            service_command(&native, Some(image.as_os_str()), Some(appdir.as_os_str())).unwrap();
        assert_eq!(command.get_program(), OsStr::new("/usr/bin/razinux"));
        assert!(
            cache.is_none(),
            "native binary inherited an unrelated AppImage"
        );
        assert!(
            service_command(
                &config,
                Some(OsStr::new("relative-image")),
                Some(appdir.as_os_str())
            )
            .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_failed_startup_cancels_and_reaps_only_its_owned_helper() {
        let root = std::env::temp_dir().join(format!(
            "rz-owned-startup-{}",
            razinux_core::ProfileId::new_v4()
        ));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let helper = root.join("helper");
        fs::write(&helper, b"#!/bin/sh\nexec /usr/bin/sleep 30\n").unwrap();
        fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
        let mut startup = launch(&ServiceConfig {
            runtime: root.clone(),
            state: root.clone(),
            executable: helper,
            devices: false,
        })
        .unwrap();
        startup.cancel();
        assert!(startup.exited.recv_timeout(Duration::from_secs(2)).is_ok());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn cancelling_a_wrapper_terminates_its_owned_descendants() {
        let root = std::env::temp_dir().join(format!(
            "rz-wrapper-startup-{}",
            razinux_core::ProfileId::new_v4()
        ));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let helper = root.join("helper");
        fs::write(&helper, "#!/bin/sh\n/usr/bin/sleep 30 &\nworker=$!\ntrap 'wait \"$worker\"; exit 0' TERM\nprintf '%s' \"$worker\" > \"$0.pid\"\nwait \"$worker\"\n").unwrap();
        fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
        let mut startup = launch(&ServiceConfig {
            runtime: root.clone(),
            state: root.clone(),
            executable: helper.clone(),
            devices: false,
        })
        .unwrap();
        let pidfile = helper.with_extension("pid");
        let deadline = Instant::now() + Duration::from_secs(2);
        while !pidfile.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        let pid: i32 = fs::read_to_string(pidfile).unwrap().parse().unwrap();
        startup.cancel();
        assert!(startup.exited.recv_timeout(Duration::from_secs(2)).is_ok());
        let alive = fs::read_to_string(format!("/proc/{pid}/stat"))
            .is_ok_and(|s| !s.split(") ").nth(1).unwrap().starts_with('Z'));
        if alive {
            let _ = rustix::process::kill_process(
                rustix::process::Pid::from_raw(pid).unwrap(),
                rustix::process::Signal::KILL,
            );
        }
        fs::remove_dir_all(root).unwrap();
        assert!(!alive, "cancelled wrapper left its descendant running");
    }
    #[test]
    fn an_executable_write_handle_can_close_during_a_bounded_spawn_retry() {
        let root = std::env::temp_dir().join(format!(
            "rz-text-busy-{}",
            razinux_core::ProfileId::new_v4()
        ));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let helper = root.join("helper");
        fs::write(&helper, b"#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
        let writer = fs::OpenOptions::new().write(true).open(&helper).unwrap();
        let release = thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            drop(writer);
        });
        let (mut child, _) = spawn_child(&ServiceConfig {
            runtime: root.clone(),
            state: root.clone(),
            executable: helper,
            devices: false,
        })
        .unwrap();
        assert!(child.wait().unwrap().success());
        release.join().unwrap();
        fs::remove_dir_all(root).unwrap();
    }
}
