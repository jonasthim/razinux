//! Own and reap only the helper this launcher starts.
use super::ServiceConfig;
use std::{
    io::{self, Read},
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
    let (children, child_rx) = mpsc::sync_channel::<Child>(1);
    let (exited, exit_rx) = mpsc::sync_channel(1);
    let (control, cancel) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("razinux-service-reaper".into())
        .spawn(move || {
            let Ok(child) = child_rx.recv() else {
                return;
            };
            let message = reap(child, cancel);
            let _ = exited.send(message);
        })
        .map_err(|e| e.to_string())?;
    let child = spawn_child(config).map_err(|e| {
        format!("Cannot start the sibling razinux session helper; build/install the complete workspace: {e}")
    })?;
    children.send(child).map_err(|mut e| {
        let _ = e.0.kill();
        let _ = e.0.wait();
        "Session reaper stopped before taking ownership".to_owned()
    })?;
    Ok(Startup {
        exited: exit_rx,
        control: Some(control),
    })
}
fn spawn_child(config: &ServiceConfig) -> io::Result<Child> {
    let deadline = Instant::now() + Duration::from_millis(200);
    loop {
        let result = Command::new(&config.executable)
            .args(["service", "run", "--runtime-dir"])
            .arg(&config.runtime)
            .arg("--state-dir")
            .arg(&config.state)
            .args(["--devices", if config.devices { "native" } else { "off" }])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn();
        match result {
            // A concurrent fork can briefly inherit a just-closed writable fd.
            // Retry only exec's ETXTBSY; no successful child is ever replayed.
            Err(ref error)
                if error.raw_os_error() == Some(rustix::io::Errno::TXTBSY.raw_os_error())
                    && Instant::now() < deadline =>
            {
                thread::sleep(Duration::from_millis(10));
            }
            result => return result,
        }
    }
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
        let _ = child.kill();
        let _ = child.wait();
        return "Session helper diagnostic pipe is unavailable".into();
    };
    let flags = match rustix::fs::fcntl_getfl(&stderr).and_then(|flags| {
        rustix::fs::fcntl_setfl(&stderr, flags | rustix::fs::OFlags::NONBLOCK)?;
        Ok(flags)
    }) {
        Ok(flags) => flags,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return format!("Session helper pipe setup failed: {e}");
        }
    };
    let result = loop {
        if capture(&mut stderr, &mut message, true).is_err() {
            let _ = child.kill();
            break child.wait();
        }
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => {}
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(e);
            }
        }
        match control.try_recv() {
            Ok(()) => {
                let _ = child.kill();
                break child.wait();
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                if rustix::fs::fcntl_setfl(&stderr, flags).is_err() {
                    let _ = child.kill();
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
        let mut child = spawn_child(&ServiceConfig {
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
