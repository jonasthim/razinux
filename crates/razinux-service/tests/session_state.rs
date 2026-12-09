use razinux_service::session::{Client, Server};
use std::{
    fs,
    os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt, symlink},
    path::PathBuf,
    thread,
};
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p =
            std::env::temp_dir().join(format!("rz-state-{}", razinux_core::ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn attached_storage_identifies_the_directory_and_has_one_service_writer() {
    let runtime = Temp::new();
    let other = Temp::new();
    let state = Temp::new();
    let server = Server::bind_state(&runtime.0, &state.0).unwrap();
    assert!(Server::bind_state(&other.0, &state.0).is_err());
    let stop = server.shutdown_handle();
    let worker = thread::spawn(move || server.run());
    let mut c = Client::connect(&runtime.0).unwrap();
    let status = c.status().unwrap();
    let id = status.workspace_directory.unwrap();
    let m = fs::metadata(&state.0).unwrap();
    assert_eq!((id.device, id.inode), (m.dev(), m.ino()));
    assert!(status.workspace_ready);
    assert_eq!(c.load_workspace().unwrap(), None);
    c.save_workspace(None, &Default::default()).unwrap();
    stop.stop().unwrap();
    drop(c);
    worker.join().unwrap().unwrap();
    assert!(Server::bind_state(&runtime.0, &state.0).is_ok());
}
#[test]
fn unsafe_or_unreadable_state_is_preserved_instead_of_repaired_or_reseeded() {
    for fault in 0..4 {
        let runtime = Temp::new();
        let state = Temp::new();
        let path = state.0.join("workspace.sqlite3");
        if fault == 0 {
            fs::write(&path, []).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        } else if fault == 1 {
            fs::write(&path, b"not a database").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        } else if fault == 2 {
            symlink(state.0.join("other"), &path).unwrap();
        } else {
            fs::set_permissions(&state.0, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let before = fs::read(&path).ok();
        assert!(Server::bind_state(&runtime.0, &state.0).is_err());
        assert_eq!(fs::read(&path).ok(), before);
        if fault == 2 {
            assert!(fs::symlink_metadata(path).unwrap().is_symlink());
        }
        if fault == 3 {
            assert_eq!(fs::metadata(&state.0).unwrap().mode() & 0o777, 0o755);
        }
    }
}
#[test]
fn state_parent_symlinks_are_refused_and_moved_directories_do_not_receive_writes() {
    let runtime = Temp::new();
    let parent = Temp::new();
    let target = Temp::new();
    let alias = parent.0.join("alias");
    symlink(&target.0, &alias).unwrap();
    assert!(Server::bind_state(&runtime.0, &alias).is_err());
    let state = parent.0.join("state");
    let server = Server::bind_state(&runtime.0, &state).unwrap();
    let stop = server.shutdown_handle();
    let worker = thread::spawn(move || server.run());
    let moved = parent.0.join("moved");
    fs::rename(&state, &moved).unwrap();
    fs::DirBuilder::new().mode(0o700).create(&state).unwrap();
    let error = Client::connect(&runtime.0)
        .unwrap()
        .save_workspace(None, &Default::default())
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Other);
    assert!(!state.join("workspace.sqlite3").exists());
    stop.stop().unwrap();
    worker.join().unwrap().unwrap();
}

#[test]
fn a_replaced_database_is_preserved_instead_of_written_through_a_stale_connection() {
    let runtime = Temp::new();
    let state = Temp::new();
    let server = Server::bind_state(&runtime.0, &state.0).unwrap();
    let stop = server.shutdown_handle();
    let worker = thread::spawn(move || server.run());
    Client::connect(&runtime.0)
        .unwrap()
        .save_workspace(None, &Default::default())
        .unwrap();
    let path = state.0.join("workspace.sqlite3");
    fs::rename(&path, state.0.join("original.sqlite3")).unwrap();
    fs::write(&path, b"replacement user data").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(
        Client::connect(&runtime.0)
            .unwrap()
            .save_workspace(Some(1), &Default::default())
            .is_err()
    );
    stop.stop().unwrap();
    worker.join().unwrap().unwrap();
    assert_eq!(fs::read(path).unwrap(), b"replacement user data");
}
