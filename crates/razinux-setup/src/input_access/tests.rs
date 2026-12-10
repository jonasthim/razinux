//! Private metadata fixtures follow the measured input/inputN/eventN shape.
//! They establish selection policy, not kernel access, seat ACL or BLE support.
use super::*;
use std::{
    fs,
    os::unix::fs::symlink,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture {
    root: PathBuf,
    class: PathBuf,
    devices: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "rz-event-access-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let class = root.join("class/input");
        let devices = root.join("devices");
        fs::create_dir_all(&class).unwrap();
        fs::create_dir_all(&devices).unwrap();
        Self {
            root,
            class,
            devices,
        }
    }
    fn event(&self, n: u32, vendor: &str) -> PathBuf {
        let parent = self
            .devices
            .join(format!("usb/observed/input/input{}", 64 + n));
        let event = parent.join(format!("event{n}"));
        fs::create_dir_all(parent.join("id")).unwrap();
        fs::create_dir(&event).unwrap();
        fs::write(parent.join("id/vendor"), vendor).unwrap();
        symlink(&parent, event.join("device")).unwrap();
        symlink(&event, self.class.join(format!("event{n}"))).unwrap();
        event
    }
    fn calls(&self) -> io::Result<Vec<Vec<OsString>>> {
        let mut calls = vec![];
        refresh(&self.class, &self.devices, &mut |a| {
            calls.push(a.to_vec());
            Ok(())
        })?;
        Ok(calls)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}
#[test]
fn exact_observed_razer_events_are_refreshed_without_unrelated_or_parent_targets() {
    let f = Fixture::new();
    let a = f.event(5, "1532\n");
    let b = f.event(7, "1532\n");
    f.event(11, "1234\n");
    fs::create_dir(f.class.join("input64")).unwrap();
    let calls = f.calls().unwrap();
    assert_eq!(
        calls,
        vec![
            vec![
                OsString::from("trigger"),
                "--action=change".into(),
                "--subsystem-match=input".into(),
                "--sysname-match=event5".into(),
                a.into_os_string()
            ],
            vec![
                "trigger".into(),
                "--action=change".into(),
                "--subsystem-match=input".into(),
                "--sysname-match=event7".into(),
                b.into_os_string()
            ]
        ]
    );
}
#[test]
fn missing_malformed_or_non_directory_event_metadata_fails_without_commands() {
    for fault in [
        "vendor-missing",
        "vendor-malformed",
        "parent-missing",
        "device-parent",
        "event-name",
        "event-file",
        "root-missing",
    ] {
        let f = Fixture::new();
        let event = f.event(5, "1532\n");
        match fault {
            "vendor-missing" => fs::remove_file(event.parent().unwrap().join("id/vendor")).unwrap(),
            "vendor-malformed" => {
                fs::write(event.parent().unwrap().join("id/vendor"), "1532 trailing\n").unwrap()
            }
            "parent-missing" => fs::remove_file(event.join("device")).unwrap(),
            "device-parent" => {
                fs::remove_file(event.join("device")).unwrap();
                symlink(&f.devices, event.join("device")).unwrap();
            }
            "event-name" => symlink(&event, f.class.join("event-not-a-number")).unwrap(),
            "event-file" => {
                fs::remove_file(event.join("device")).unwrap();
                fs::remove_dir(&event).unwrap();
                fs::write(&event, "not sysfs directory").unwrap();
            }
            "root-missing" => fs::remove_file(f.class.join("event5"))
                .and_then(|_| fs::remove_dir(&f.class))
                .unwrap(),
            _ => unreachable!(),
        }
        let mut calls = vec![];
        assert!(
            refresh(&f.class, &f.devices, &mut |a| {
                calls.push(a.to_vec());
                Ok(())
            })
            .is_err(),
            "{fault}"
        );
        assert!(calls.is_empty(), "{fault}");
    }
}
#[test]
fn class_target_cannot_escape_the_observed_devices_tree() {
    let f = Fixture::new();
    let event = f.event(5, "1532\n");
    let outside = f.root.join("outside/input/input64/event5");
    fs::create_dir_all(&outside).unwrap();
    fs::remove_file(f.class.join("event5")).unwrap();
    symlink(outside, f.class.join("event5")).unwrap();
    assert!(f.calls().is_err());
    assert!(event.exists());
}
#[test]
fn every_target_is_revalidated_after_prior_command_before_its_exact_trigger() {
    for fault in [
        "repoint",
        "disappear",
        "vendor-change",
        "same-path-new-inode",
    ] {
        let f = Fixture::new();
        f.event(5, "1532\n");
        let second = f.event(7, "1532\n");
        let alternative = f.event(9, "1532\n");
        let mut calls = vec![];
        let result = refresh(&f.class, &f.devices, &mut |a| {
            calls.push(a.to_vec());
            if calls.len() == 1 {
                match fault {
                    "repoint" => {
                        fs::remove_file(f.class.join("event7"))?;
                        symlink(&alternative, f.class.join("event7"))?;
                    }
                    "disappear" => {
                        fs::remove_file(f.class.join("event7"))?;
                    }
                    "vendor-change" => {
                        fs::write(second.parent().unwrap().join("id/vendor"), "1234\n")?;
                    }
                    "same-path-new-inode" => {
                        fs::rename(&second, second.with_file_name("retired"))?;
                        fs::create_dir(&second)?;
                        symlink(second.parent().unwrap(), second.join("device"))?;
                    }
                    _ => unreachable!(),
                }
            }
            Ok(())
        });
        assert!(result.is_err(), "{fault}");
        assert_eq!(calls.len(), 1, "{fault}");
    }
}
#[test]
fn inert_trigger_failure_is_propagated_without_attempting_later_events() {
    let f = Fixture::new();
    f.event(5, "1532\n");
    f.event(7, "1532\n");
    let mut count = 0;
    let error = refresh(&f.class, &f.devices, &mut |_| {
        count += 1;
        Err(io::Error::other("inert trigger failure"))
    })
    .unwrap_err();
    assert!(error.to_string().contains("inert trigger failure"));
    assert_eq!(count, 1);
}
