use razinux_service::session::{Client, Server};
use std::{
    fs,
    os::unix::{
        fs::{DirBuilderExt, MetadataExt, PermissionsExt, symlink},
        net::UnixListener,
    },
    path::PathBuf,
};
struct Runtime(PathBuf);
impl Runtime {
    fn new() -> Self {
        let p =
            std::env::temp_dir().join(format!("rz-session-{}", razinux_core::ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&p).unwrap();
        Self(p)
    }
}
impl Drop for Runtime {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn endpoint_is_private_single_owned_and_removed_on_drop() {
    let r = Runtime::new();
    let server = Server::bind(&r.0).unwrap();
    let path = server.socket_path();
    assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o600);
    assert_eq!(
        fs::metadata(path.parent().unwrap()).unwrap().mode() & 0o777,
        0o700
    );
    assert!(Server::bind(&r.0).is_err());
    drop(server);
    assert!(!path.exists());
    assert!(Server::bind(&r.0).is_ok());
}
#[test]
fn stale_socket_is_recovered_but_an_active_listener_is_preserved() {
    let r = Runtime::new();
    let dir = r.0.join("razinux");
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let path = dir.join("session.sock");
    let active = UnixListener::bind(&path).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let inode = fs::metadata(&path).unwrap().ino();
    assert!(Server::bind(&r.0).is_err());
    assert_eq!(fs::metadata(&path).unwrap().ino(), inode);
    drop(active);
    let server = Server::bind(&r.0).unwrap();
    assert_ne!(fs::metadata(&path).unwrap().ino(), inode);
    drop(server);
}
#[test]
fn unsafe_runtime_or_child_or_lock_is_refused_without_repairing_it() {
    let r = Runtime::new();
    fs::set_permissions(&r.0, fs::Permissions::from_mode(0o777)).unwrap();
    assert!(Server::bind(&r.0).is_err());
    assert_eq!(fs::metadata(&r.0).unwrap().mode() & 0o777, 0o777);
    fs::set_permissions(&r.0, fs::Permissions::from_mode(0o700)).unwrap();
    let target = Runtime::new();
    symlink(&target.0, r.0.join("razinux")).unwrap();
    assert!(Server::bind(&r.0).is_err());
    assert!(
        fs::symlink_metadata(r.0.join("razinux"))
            .unwrap()
            .is_symlink()
    );
    fs::remove_file(r.0.join("razinux")).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(r.0.join("razinux"))
        .unwrap();
    let lock = r.0.join("razinux/session.lock");
    fs::write(&lock, b"preserve").unwrap();
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(Server::bind(&r.0).is_err());
    assert_eq!(fs::read(&lock).unwrap(), b"preserve");
}
#[test]
fn links_and_regular_socket_replacements_are_preserved() {
    let r = Runtime::new();
    let server = Server::bind(&r.0).unwrap();
    let path = server.socket_path();
    fs::remove_file(&path).unwrap();
    fs::write(&path, b"replacement").unwrap();
    drop(server);
    assert_eq!(fs::read(&path).unwrap(), b"replacement");
    assert!(Server::bind(&r.0).is_err());
    fs::remove_file(&path).unwrap();
    let target = r.0.join("target");
    fs::write(&target, b"target").unwrap();
    symlink(&target, &path).unwrap();
    assert!(Server::bind(&r.0).is_err());
    assert!(Client::connect(&r.0).is_err());
    assert_eq!(fs::read(target).unwrap(), b"target");
    assert!(fs::symlink_metadata(path).unwrap().is_symlink());
}
#[test]
fn symlinked_ancestor_is_rejected_by_server_and_client() {
    let r = Runtime::new();
    let parent = Runtime::new();
    let link = parent.0.join("alias");
    symlink(&r.0, &link).unwrap();
    assert!(Server::bind(&link).is_err());
    assert!(Client::connect(&link).is_err());
}
#[test]
fn endpoint_cleanup_uses_the_pinned_directory_after_a_runtime_rename() {
    let parent = Runtime::new();
    let root = parent.0.join("runtime");
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    let server = Server::bind(&root).unwrap();
    let moved = parent.0.join("moved");
    fs::rename(&root, &moved).unwrap();
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(root.join("razinux"))
        .unwrap();
    let replacement = root.join("razinux/session.sock");
    fs::write(&replacement, b"foreign").unwrap();
    drop(server);
    assert!(!moved.join("razinux/session.sock").exists());
    assert_eq!(fs::read(replacement).unwrap(), b"foreign");
}

#[test]
fn a_hardlinked_lock_is_rejected_without_changing_either_name() {
    let r = Runtime::new();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(r.0.join("razinux"))
        .unwrap();
    let target = r.0.join("target");
    fs::write(&target, b"keep").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
    let lock = r.0.join("razinux/session.lock");
    fs::hard_link(&target, &lock).unwrap();
    assert!(Server::bind(&r.0).is_err());
    assert_eq!(fs::read(&target).unwrap(), b"keep");
    assert_eq!(fs::metadata(lock).unwrap().nlink(), 2);
}
