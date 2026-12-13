use std::{fs, path::PathBuf};
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn appimage_may_fill_only_the_reserved_runtime_md5_slot() {
    let mut runtime = vec![0u8; 384];
    runtime[..4].copy_from_slice(b"\x7fELF");
    runtime[4] = 2;
    runtime[5] = 1;
    runtime[18..20].copy_from_slice(&62u16.to_le_bytes());
    runtime[40..48].copy_from_slice(&128u64.to_le_bytes());
    runtime[58..60].copy_from_slice(&64u16.to_le_bytes());
    runtime[60..62].copy_from_slice(&3u16.to_le_bytes());
    runtime[62..64].copy_from_slice(&1u16.to_le_bytes());
    let names = b"\0.shstrtab\0.digest_md5\0";
    runtime[64..64 + names.len()].copy_from_slice(names);
    runtime[192 + 24..192 + 32].copy_from_slice(&64u64.to_le_bytes());
    runtime[192 + 32..192 + 40].copy_from_slice(&(names.len() as u64).to_le_bytes());
    runtime[256..260].copy_from_slice(&11u32.to_le_bytes());
    runtime[260..264].copy_from_slice(&1u32.to_le_bytes());
    runtime[280..288].copy_from_slice(&104u64.to_le_bytes());
    runtime[288..296].copy_from_slice(&16u64.to_le_bytes());
    let mut image = runtime.clone();
    image[104..120].copy_from_slice(b"0123456789abcdef");
    image.extend_from_slice(b"hsqs payload fixture");
    razinux_dist::appimage::verify_runtime_image(&runtime, &image).unwrap();
    image[120] ^= 1;
    assert!(razinux_dist::appimage::verify_runtime_image(&runtime, &image).is_err());
    runtime[40..48].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(razinux_dist::appimage::verify_runtime_image(&runtime, &image).is_err());
}
#[test]
fn pinned_appimage_inputs_reject_corruption_and_paths_outside_the_cache() {
    let t = Temp(std::env::temp_dir().join(format!("rz-appimage-inputs-{}", std::process::id())));
    fs::create_dir(&t.0).unwrap();
    fs::write(t.0.join("source.txt"), b"abc").unwrap();
    let mut manifest = serde_json::json!({"schema":1,"entries":[{"path":"source.txt","url":"https://example.test/pinned/source","size":3,"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}]});
    razinux_dist::appimage::verify_entries(&t.0, &manifest).unwrap();
    fs::write(t.0.join("source.txt"), b"bad").unwrap();
    assert!(razinux_dist::appimage::verify_entries(&t.0, &manifest).is_err());
    manifest["entries"][0]["path"] = "../source.txt".into();
    assert!(razinux_dist::appimage::verify_entries(&t.0, &manifest).is_err());
    manifest["entries"][0]["path"] = "source.txt".into();
    manifest["entries"][0]["url"] = "http://example.test/source".into();
    assert!(razinux_dist::appimage::verify_entries(&t.0, &manifest).is_err());
    manifest["entries"][0]["url"] = "https://example.test/pinned/source".into();
    fs::write(t.0.join("source.txt"), b"abc").unwrap();
    std::os::unix::fs::symlink(t.0.join("source.txt"), t.0.join("linked.txt")).unwrap();
    manifest["entries"][0]["path"] = "linked.txt".into();
    assert!(razinux_dist::appimage::verify_entries(&t.0, &manifest).is_err());
}

#[test]
fn appdir_keeps_the_native_payload_and_complete_source_companion_together() {
    let t = Temp(std::env::temp_dir().join(format!("rz-appimage-stage-{}", std::process::id())));
    fs::create_dir(&t.0).unwrap();
    let native = t.0.join("native");
    fs::create_dir_all(native.join("usr/bin")).unwrap();
    for binary in ["razinux", "razinux-gui", "razinux-setup"] {
        fs::write(
            native.join("usr/bin").join(binary),
            format!("exact {binary}"),
        )
        .unwrap();
    }
    let audio = "usr/lib/razinux/librazinux_audio.so";
    fs::create_dir_all(native.join("usr/lib/razinux")).unwrap();
    fs::write(native.join(audio), b"exact AppImage audio test payload").unwrap();
    let notices = t.0.join("notices");
    fs::create_dir(&notices).unwrap();
    fs::write(notices.join("LGPL2.txt"), "fixture licence").unwrap();
    let companion = t.0.join("runtime-source-relink.tar.gz");
    fs::write(&companion, "exact complete source fixture").unwrap();
    let appdir = t.0.join("Razinux.AppDir");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let appdata = PathBuf::from("usr/share/metainfo/org.razinux.Razinux.appdata.xml");
    fs::create_dir_all(native.join(appdata.parent().unwrap())).unwrap();
    fs::copy(
        source.join("packaging").join(appdata.file_name().unwrap()),
        native.join(&appdata),
    )
    .unwrap();
    let icon = t.0.join("original-icon.png");
    fs::write(&icon, b"\x89PNG\r\n\x1a\nfixture original raster bytes").unwrap();
    razinux_dist::appimage::stage_appdir(&source, &native, &appdir, &companion, &notices, &icon)
        .unwrap();
    assert_eq!(
        fs::read(appdir.join(".DirIcon")).unwrap(),
        fs::read(&icon).unwrap()
    );
    for binary in ["razinux", "razinux-gui", "razinux-setup"] {
        assert_eq!(
            fs::read(appdir.join("usr/bin").join(binary)).unwrap(),
            fs::read(native.join("usr/bin").join(binary)).unwrap()
        );
    }
    let licences = appdir.join("usr/share/licenses/razinux/appimage-runtime");
    assert_eq!(
        fs::read(appdir.join(audio)).unwrap(),
        fs::read(native.join(audio)).unwrap()
    );
    assert_eq!(
        fs::read(licences.join("runtime-source-relink.tar.gz")).unwrap(),
        fs::read(companion).unwrap()
    );
    assert!(licences.join("LICENSES/LGPL2.txt").is_file());
    assert!(licences.join("NOTICE").is_file());
    assert!(
        appdir.join("AppRun").is_file()
            && appdir.join("org.razinux.Razinux.desktop").is_file()
            && appdir.join("razinux.png").is_file()
    );
    assert_eq!(
        fs::read(appdir.join(&appdata)).unwrap(),
        fs::read(native.join(appdata)).unwrap()
    );
    assert!(!appdir.join(".PKGINFO").exists());
}
