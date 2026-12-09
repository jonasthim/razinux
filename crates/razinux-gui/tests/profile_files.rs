use razinux_gui::profile_files::{read_profile, write_profile};
use std::{fs, path::PathBuf};
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "razinux-profile-reader-{}",
            razinux_core::ProfileId::new_v4()
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
#[test]
fn export_is_atomic_requires_explicit_replace_and_preserves_files_on_failure() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let t = Temp::new();
    let app = razinux_gui::app::DesktopApp::demo();
    let bundle = app
        .workspace
        .export_profile(app.workspace.profiles[0].id)
        .unwrap();
    let file = t.0.join("profile.json");
    write_profile(&file, &bundle, false).unwrap();
    assert_eq!(read_profile(&file).unwrap(), bundle);
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    fs::write(&file, b"existing user data").unwrap();
    assert!(write_profile(&file, &bundle, false).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"existing user data");
    let alias = t.0.join("alias.json");
    symlink(&file, &alias).unwrap();
    assert!(write_profile(&alias, &bundle, true).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"existing user data");
    assert!(write_profile(&t.0, &bundle, true).is_err());
    let mut invalid = bundle.clone();
    invalid.profile.name.clear();
    assert!(write_profile(&file, &invalid, true).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"existing user data");
    write_profile(&file, &bundle, true).unwrap();
    assert_eq!(read_profile(&file).unwrap(), bundle);
    assert_eq!(fs::read_dir(&t.0).unwrap().count(), 2);
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn regular_profiles_load_and_invalid_or_special_files_are_rejected_without_blocking() {
    let t = Temp::new();
    let app = razinux_gui::app::DesktopApp::demo();
    let bundle = app
        .workspace
        .export_profile(app.workspace.profiles[0].id)
        .unwrap();
    let file = t.0.join("profile.json");
    fs::write(
        &file,
        razinux_service::workspace_repository::encode_profile(&bundle).unwrap(),
    )
    .unwrap();
    assert_eq!(read_profile(&file).unwrap(), bundle);
    assert!(read_profile(&t.0).is_err());
    assert!(read_profile(std::path::Path::new("relative.json")).is_err());
    let fifo = t.0.join("pipe");
    rustix::fs::mkfifoat(
        rustix::fs::CWD,
        &fifo,
        rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR,
    )
    .unwrap();
    assert!(read_profile(&fifo).is_err());
    fs::write(&file, b"invalid").unwrap();
    assert!(read_profile(&file).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"invalid");
}
