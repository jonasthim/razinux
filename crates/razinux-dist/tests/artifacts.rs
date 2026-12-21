use razinux_dist::{Build, build, notices};
use serde_json::json;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "razinux-dist-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}
fn fixture(t: &Temp) -> Build {
    let binaries = t.0.join("bin");
    fs::create_dir(&binaries).unwrap();
    for name in ["razinux", "razinux-gui", "razinux-setup"] {
        install_version_fixture(&binaries, name, env!("CARGO_PKG_VERSION"));
    }
    fs::write(
        binaries.join(razinux_dist::AUDIO_LIBRARY),
        b"exact audio test payload",
    )
    .unwrap();
    let package = t.0.join("dependency");
    fs::create_dir(&package).unwrap();
    fs::write(
        package.join("Cargo.toml"),
        "[package]\nname='fixture-dependency'\nversion='1.0.0'\n",
    )
    .unwrap();
    fs::write(
        package.join("LICENSE-MIT"),
        "Copyright Fixture Author\nPermission notice retained verbatim.\n",
    )
    .unwrap();
    Build {
        source: source(),
        binaries,
        output: t.0.join("out"),
        revision: "0123456789abcdef0123456789abcdef01234567".into(),
        target: "x86_64-unknown-linux-gnu".into(),
        epoch: 1796760000,
        toolchain: razinux_dist::toolchain::Toolchain::installed().unwrap(),
        appimage_tools: None,
        metadata: json!({"packages":[{"name":"fixture-dependency","version":"1.0.0","source":"registry+https://github.com/rust-lang/crates.io-index","manifest_path":package.join("Cargo.toml"),"license":"MIT","authors":["Fixture Author"],"repository":"https://example.com/fixture"}]}),
    }
}
fn install_version_fixture(binaries: &Path, name: &str, version: &str) {
    let source = format!("{name}.source");
    let path = binaries.join(&source);
    fs::write(
        &path,
        format!("#!/bin/sh\nprintf '%s\\n' '{name} {version}'\n"),
    )
    .unwrap();
    // The test runner forks other commands concurrently. Keep writable handles to
    // the executable in the installer child, which exits before build runs it.
    run("install", &["-m", "0755", "--", &source, name], binaries);
    fs::remove_file(path).unwrap();
}
fn run(cmd: &str, args: &[&str], cwd: &Path) -> String {
    let o = Command::new(cmd)
        .args(args)
        .current_dir(cwd)
        .env("LC_ALL", "C")
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{cmd}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap()
}
// Pins licence selection semantics: OR permits an allowed choice; AND must satisfy every part.
#[test]
fn licence_policy_handles_boolean_spdx_and_rejects_restricted_only_or_invalid_expressions() {
    for text in [
        "MIT OR Apache-2.0",
        "(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0",
        "Apache-2.0 OR GPL-2.0-only",
        "Apache-2.0 WITH LLVM-exception",
        "MIT/Apache-2.0",
    ] {
        assert!(notices::allowed_expression(text), "rejected {text}");
    }
    for text in [
        "GPL-2.0-only",
        "MIT AND GPL-2.0-only",
        "MIT OR",
        "",
        "(MIT",
        "MIT WITH unknown-exception",
    ] {
        assert!(!notices::allowed_expression(text), "accepted {text}");
    }
}
// Exercises actual tar/deb/Arch archives and checksum verification, never package installation.
#[test]
fn builds_extractable_packages_with_access_licences_and_honest_provenance() {
    let t = Temp::new();
    let config = fixture(&t);
    let artifacts = build(&config).unwrap();
    assert_eq!(artifacts.len(), 8);
    let archive = config.output.join(format!(
        "razinux-{}-x86_64-unknown-linux-gnu.tar.gz",
        env!("CARGO_PKG_VERSION")
    ));
    let extracted = t.0.join("extract");
    fs::create_dir(&extracted).unwrap();
    run(
        "tar",
        &[
            "-xzf",
            archive.to_str().unwrap(),
            "-C",
            extracted.to_str().unwrap(),
        ],
        &t.0,
    );
    let root = extracted.join(format!(
        "razinux-{}-x86_64-unknown-linux-gnu",
        env!("CARGO_PKG_VERSION")
    ));
    assert!(root.join("bin/razinux-gui").is_file());
    let audio_path = "lib/razinux/librazinux_audio.so";
    let packaged_audio = fs::read(root.join(audio_path)).unwrap();
    assert_eq!(
        packaged_audio,
        fs::read(config.binaries.join(razinux_dist::AUDIO_LIBRARY)).unwrap()
    );
    let expected_notes =
        fs::read(source().join(format!("docs/releases/v{}.md", env!("CARGO_PKG_VERSION"))))
            .unwrap();
    assert_eq!(
        fs::read(root.join("RELEASE_NOTES.md")).unwrap(),
        expected_notes
    );
    assert_eq!(
        fs::read(config.output.join("RELEASE_NOTES.md")).unwrap(),
        expected_notes
    );
    assert!(root.join("packaging/install.sh").is_file());
    assert!(
        root.join("crates/razinux-gui/assets/fonts/inter-OFL.txt")
            .is_file()
    );
    assert_eq!(
        fs::read_to_string(
            root.join("share/licenses/razinux/third-party/fixture-dependency-1.0.0/LICENSE-MIT")
        )
        .unwrap(),
        "Copyright Fixture Author\nPermission notice retained verbatim.\n"
    );
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("release.json")).unwrap()).unwrap();
    assert_eq!(manifest["full_synapse_compatibility"], false);
    assert_eq!(manifest["revision"], config.revision);
    assert_eq!(manifest["gui_backend"], "native-interface-inventory");
    assert_eq!(manifest["demo_backend_available"], true);
    assert_eq!(manifest["audio_plugin"]["portable_path"], audio_path);
    assert_eq!(
        manifest["audio_plugin"]["native_path"],
        format!("usr/{audio_path}")
    );
    assert_eq!(
        manifest["audio_plugin"]["vendor_configuration_bundled"],
        false
    );
    assert_eq!(
        manifest["audio_plugin"]["sha256"],
        run("sha256sum", &[audio_path], &root)
            .split_whitespace()
            .next()
            .unwrap()
    );
    let implemented = manifest["implemented"].as_array().unwrap();
    for workflow in [
        "Native cached interface inventory and isolated resident metadata monitoring",
        "Mouse configuration demonstration",
        "Keyboard configuration demonstration",
        "Headset lighting and unmapped audio demonstration",
        "Durable profiles, ordered app rules and internal JSON import/export",
        "Focused-window macro recording, editing and demonstration playback",
        "Private resident workspace service and nonblocking desktop persistence",
        "Native GUI selected-source Linux input recording with explicit consent and transactional draft completion",
        "Installer-managed Razer input-event access with exact observed-node refresh",
        "Guarded Rescan retry of a failed initial workspace load after explicit resident replacement",
        "Installer-owned historical policy archival and modern Linux device-access activation",
        "Native frameless edge/corner window resizing with a bounded smaller minimum",
        "Observed USB-parent association and generation-bound connection handles",
        "Measured 008f and 0090 firmware 2.1 stage diagnostics in Gear Performance",
        "Resident getter, discovery and input workers survive executable replacement",
        "Arch and Debian X11 runtime dependencies and offline native package removal",
        "KWin window class selection opens a profile rule draft for explicit Save",
        "Wired Naga Pro slot 1 top-button readback with separate requested and reported modes",
        "Wired Naga Pro Base-layer side-button plain-key editing and restoration in Gear",
        "Wired Naga Pro active-stage coupled DPI editing with complete device readback",
        "Wired Naga Pro scroll-wheel Off and Static lighting with complete device readback",
        "Focused-application profile selection in the open KDE Wayland desktop",
        "Naga Pro firmware 2.1 battery and power readback through its active USB receiver",
        "Naga Pro firmware 2.1 stored profile 1 polling and five top-button assignments through its active USB receiver",
        "Gear groups uniquely matched Naga Pro cable and receiver connections",
        "Wired Viper Mini firmware 1.3 sensitivity, device-wide polling and slot 1 brightness readback",
        "Automatic idle resident replacement in the same workspace after an update",
        "Wired Naga Pro performance import from a Synapse 4 profile",
        "Synapse 4 standard keyboard, mouse-button and wheel macro import",
        "Saved Naga Pro macro bindings by sideplate, button and layer",
        "Resident foreground profile selection on X11 and KDE Wayland",
        "One-shot resident playback of supported Linux macro actions",
        "Resident BlackShark playback equaliser on a selected stereo PipeWire route",
        "Resident Leviathan V2 stereo equaliser and centre focus on a selected PipeWire sink",
        "Local import of verified Leviathan V2 speaker configuration from official driver installers",
        "Desktop Leviathan V2 saved stereo playback device selection and explicit application",
        "Create local audio profiles from twenty measured headset and speaker stock configurations",
        "Gear USB playback discovery and saved audio configuration for driver-identified models",
        "Local import of verified BlackShark V2 Pro headphone configuration from both official driver installers",
        "Reconstructed BlackShark V2 Pro 2023 hardware playback equaliser report codec",
        "Desktop BlackShark V2 Pro software playback equaliser selection and explicit application",
        "Gear saved audio configuration for twenty-one driver-identified USB product IDs",
        "Gear saved audio configuration for all twenty measured stock models across twenty-six recovered USB product IDs",
        "Gear reference classification for 395 distinct USB and dongle product IDs",
        "Offline measured stock defaults for fifty-five digital keyboards",
        "Gear saved profiles for fifty-five recovered digital keyboard models",
        "Offline measured stock defaults for sixty-six additional mouse catalogue products",
        "Automatic native Gear and device-page readback with optional refresh",
        "Gear saved profiles for seventy recovered mouse catalogue products",
        "Offline measured stock defaults for eleven additional analogue keyboards",
        "Gear saved profiles for twelve recovered analogue keyboard models",
        "Saved lighting profile import and editing for seven mouse mats",
        "Desktop saved lighting editor and stock profiles for seven mouse mats",
        "Gear saved lighting profile selection for seven mouse mat USB identities",
        "Saved mouse mat display-triggered lighting switch-off preferences",
        "Reconstructed native brightness report codecs for seven mouse mat products",
        "Recovered mouse mat host frame layouts and legacy and Chroma report encoding",
        "Native-matched uniform mouse mat Static, Breathing and Spectrum renderer",
        "Recovered mouse mat host lighting activation and catalogue default exit reports",
        "Native-matched mouse mat Tidal renderer for four multicolumn layouts",
    ] {
        assert!(
            implemented.iter().any(|entry| entry == workflow),
            "missing released workflow: {workflow}"
        );
    }
    assert_eq!(manifest["hardware_settings_writes"], true);
    assert_eq!(
        manifest["hardware_write_scope"],
        serde_json::json!([{
            "usb_vendor_id": "1532",
            "usb_product_id": "008f",
            "firmware": "2.1.0.0",
            "mode": [0, 0],
            "onboard_slot": 1,
            "sideplate_buttons": 6,
            "operation": "Base-layer side-button plain-key remapping"
        }, {
            "usb_vendor_id": "1532",
            "usb_product_id": "008f",
            "firmware": "2.1.0.0",
            "mode": [0, 0],
            "onboard_slot": 1,
            "stage_count": 5,
            "dpi_range": { "min": 100, "max": 20000, "step": 50 },
            "operation": "Coupled DPI editing for the active stage"
        }, {
            "usb_vendor_id": "1532",
            "usb_product_id": "008f",
            "firmware": "2.1.0.0",
            "mode": [0, 0],
            "onboard_slot": 1,
            "sideplate_buttons": 6,
            "zone": "Scroll wheel",
            "supported_effects": ["Off", "Static #2468AC"],
            "brightness_raw": { "scroll_wheel": 191, "logo": 191, "backlight": 0 },
            "other_effects": { "logo": "Off", "backlight": "Spectrum" },
            "operation": "Scroll-wheel Off and Static lighting"
        }])
    );
    for boundary in [
        "physical GUI recording",
        "live active/inactive-seat ACL acceptance",
        "system input playback",
        "automatic hardware profile application",
        "device/input runtime",
        "DSP equivalence",
        "other physical button remapping",
    ] {
        assert!(manifest["limitations"].as_str().unwrap().contains(boundary));
    }
    for stale in [
        "GUI global input capture/source selection/consent",
        "installer-managed event-node access",
    ] {
        assert!(!manifest["limitations"].as_str().unwrap().contains(stale));
    }

    assert!(!root.join(".analysis").exists());
    run("sha256sum", &["-c", "FILELIST.sha256"], &root);
    run("sha256sum", &["-c", "SHA256SUMS"], &config.output);
    let installed = t.0.join("installed");
    fs::create_dir(&installed).unwrap();
    run(
        "sh",
        &[
            "packaging/install.sh",
            "--destdir",
            installed.to_str().unwrap(),
        ],
        &root,
    );
    assert!(
        installed
            .join("usr/share/licenses/razinux/third-party/fixture-dependency-1.0.0/LICENSE-MIT")
            .is_file(),
        "portable installer omitted dependency notices"
    );
    assert_eq!(
        fs::read(installed.join("usr").join(audio_path)).unwrap(),
        packaged_audio
    );
    let appdata = "usr/share/metainfo/org.razinux.Razinux.appdata.xml";
    let desktop = "usr/share/applications/org.razinux.Razinux.desktop";
    let metadata = fs::read_to_string(installed.join(appdata))
        .expect("portable installer omitted AppStream metadata");
    assert!(metadata.contains("<id>org.razinux.Razinux</id>"));
    assert!(
        metadata
            .contains("<launchable type=\"desktop-id\">org.razinux.Razinux.desktop</launchable>")
    );
    assert!(installed.join(desktop).is_file());
    let deb = artifacts
        .iter()
        .find(|p| p.extension().is_some_and(|s| s == "deb"))
        .unwrap();
    let debdir = t.0.join("deb");
    fs::create_dir(&debdir).unwrap();
    run("ar", &["x", deb.to_str().unwrap()], &debdir);
    assert_eq!(
        fs::read_to_string(debdir.join("debian-binary")).unwrap(),
        "2.0\n"
    );
    // Check the archived modes without applying the invoking user's umask.
    run("tar", &["-xpzf", "data.tar.gz"], &debdir);
    run("tar", &["-xzf", "control.tar.gz"], &debdir);
    assert_eq!(
        fs::read(debdir.join("usr").join(audio_path)).unwrap(),
        packaged_audio
    );
    assert_eq!(fs::read_to_string(debdir.join(appdata)).unwrap(), metadata);
    assert!(debdir.join(desktop).is_file());
    assert!(
        debdir
            .join("usr/lib/udev/rules.d/70-razinux.rules")
            .is_file()
    );
    assert!(
        fs::read_to_string(debdir.join("postinst"))
            .unwrap()
            .contains("install-access")
    );
    assert_eq!(
        fs::metadata(debdir.join("usr/bin/razinux-gui"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o755
    );
    let arch = artifacts
        .iter()
        .find(|p| p.to_string_lossy().ends_with(".pkg.tar.zst"))
        .unwrap();
    let archdir = t.0.join("arch");
    fs::create_dir(&archdir).unwrap();
    run("tar", &["--zstd", "-xf", arch.to_str().unwrap()], &archdir);
    assert_eq!(
        fs::read(archdir.join("usr").join(audio_path)).unwrap(),
        packaged_audio
    );
    assert_eq!(fs::read_to_string(archdir.join(appdata)).unwrap(), metadata);
    assert!(archdir.join(desktop).is_file());
    let arch_metadata = fs::read_to_string(archdir.join(".PKGINFO")).unwrap();
    let control = fs::read_to_string(debdir.join("control")).unwrap();
    let deb_depends = control
        .lines()
        .find_map(|line| line.strip_prefix("Depends: "))
        .unwrap();
    for (arch_name, deb_name) in [("libxcursor", "libxcursor1"), ("libxi", "libxi6")] {
        assert!(
            arch_metadata
                .lines()
                .any(|line| line == format!("depend = {arch_name}"))
        );
        assert!(deb_depends.split(", ").any(|name| name == deb_name));
    }
    assert!(archdir.join(".INSTALL").is_file());
    assert!(
        archdir
            .join("usr/lib/udev/rules.d/70-razinux.rules")
            .is_file()
    );
}

#[test]
fn release_binary_aur_recipe_matches_makepkg_and_stages_the_exact_native_payload() {
    let t = Temp::new();
    let config = fixture(&t);
    let artifacts = build(&config).unwrap();
    let recipe_archive = artifacts
        .iter()
        .find(|p| p.to_string_lossy().ends_with("-aur.tar.gz"))
        .expect("release must include a downloadable binary AUR recipe");
    let native = artifacts
        .iter()
        .find(|p| p.to_string_lossy().ends_with(".pkg.tar.zst"))
        .unwrap();
    let recipe = t.0.join("aur");
    fs::create_dir(&recipe).unwrap();
    run(
        "tar",
        &[
            "-xzf",
            recipe_archive.to_str().unwrap(),
            "-C",
            recipe.to_str().unwrap(),
        ],
        &t.0,
    );
    assert_eq!(
        run("tar", &["-tzf", recipe_archive.to_str().unwrap()], &t.0)
            .lines()
            .count(),
        3
    );
    let printed = run("makepkg", &["--printsrcinfo"], &recipe);
    let stored = fs::read_to_string(recipe.join(".SRCINFO")).unwrap();
    let normalize = |s: &str| {
        let mut lines: Vec<_> = s
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
        lines.sort();
        lines
    };
    assert_eq!(normalize(&printed), normalize(&stored));
    assert!(stored.contains("pkgname = razinux-bin"));
    assert!(stored.contains("depends = glibc>=2.39"));
    let vcs = run(
        "makepkg",
        &["--printsrcinfo"],
        &source().join("packaging/arch"),
    );
    for dep in ["depends = libxcursor", "depends = libxi"] {
        assert!(stored.lines().any(|line| line.trim() == dep));
        assert!(vcs.lines().any(|line| line.trim() == dep));
    }
    let checksum = run("sha256sum", &[native.to_str().unwrap()], &t.0);
    assert!(stored.contains(checksum.split_whitespace().next().unwrap()));
    let url = format!(
        "https://github.com/jonasthim/razinux/releases/download/v{}/{}",
        env!("CARGO_PKG_VERSION"),
        native.file_name().unwrap().to_str().unwrap()
    );
    assert!(stored.contains(&url));
    assert!(!stored.contains("SKIP"));
    assert_eq!(
        fs::read(recipe.join("razinux.install")).unwrap(),
        fs::read(source().join("packaging/arch/razinux.install")).unwrap()
    );
    let input = t.0.join("download");
    fs::create_dir(&input).unwrap();
    let cached = input.join(native.file_name().unwrap());
    fs::copy(native, &cached).unwrap();
    let makepkg_config = t.0.join("makepkg.conf");
    fs::write(&makepkg_config, format!("CARCH='x86_64'\nCHOST='x86_64-pc-linux-gnu'\nPKGEXT='.pkg.tar.zst'\nSRCEXT='.src.tar.gz'\nSRCDEST='{}'\nDLAGENTS=('https::/bin/false')\n", input.display())).unwrap();
    let verify = || {
        Command::new("makepkg")
            .args([
                "--config",
                makepkg_config.to_str().unwrap(),
                "--verifysource",
            ])
            .current_dir(&recipe)
            .output()
            .unwrap()
    };
    let valid = verify();
    assert!(
        valid.status.success(),
        "{}",
        String::from_utf8_lossy(&valid.stderr)
    );
    fs::write(&cached, "corrupted cached release").unwrap();
    let corrupted = verify();
    assert!(
        !corrupted.status.success(),
        "makepkg accepted a corrupt release archive"
    );
    assert!(String::from_utf8_lossy(&corrupted.stderr).contains("validity check"));
    fs::copy(native, &cached).unwrap();
    let staged = t.0.join("aur-package");
    fs::create_dir(&staged).unwrap();
    let output = Command::new("fakeroot")
        .args([
            "--",
            "bash",
            "-c",
            "source \"$1\"; srcdir=$2; pkgdir=$3; package",
            "binary-aur-test",
        ])
        .arg(recipe.join("PKGBUILD"))
        .arg(&input)
        .arg(&staged)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for binary in ["razinux", "razinux-gui", "razinux-setup"] {
        assert_eq!(
            fs::read(staged.join("usr/bin").join(binary)).unwrap(),
            fs::read(config.binaries.join(binary)).unwrap()
        );
    }
    assert_eq!(
        fs::read(
            staged
                .join("usr/lib/razinux")
                .join(razinux_dist::AUDIO_LIBRARY)
        )
        .unwrap(),
        fs::read(config.binaries.join(razinux_dist::AUDIO_LIBRARY)).unwrap(),
    );
    assert!(
        staged
            .join("usr/share/licenses/razinux/third-party/index.json")
            .is_file()
    );
    assert!(staged.join("usr/share/licenses/razinux/third-party/rust-standard-library/COPYRIGHT-library.html").is_file());
    assert_eq!(
        fs::read(staged.join("usr/lib/udev/rules.d/70-razinux.rules")).unwrap(),
        fs::read(source().join("packaging/70-razinux.rules")).unwrap()
    );
    assert!(!staged.join(".PKGINFO").exists());
    assert!(!staged.join(".INSTALL").exists());
}

#[test]
fn rpm_preserves_native_payload_metadata_dependencies_and_scriptlets() {
    let t = Temp::new();
    let config = fixture(&t);
    let artifacts = build(&config).unwrap();
    let path = artifacts
        .iter()
        .find(|p| p.extension().is_some_and(|s| s == "rpm"))
        .expect("RPM package missing");
    let package = rpm::Package::open(path).unwrap();
    package.verify_digests().unwrap();
    let m = &package.metadata;
    assert_eq!(m.get_name().unwrap(), "razinux");
    assert_eq!(
        m.get_version().unwrap(),
        env!("CARGO_PKG_VERSION").replacen('-', "~", 1)
    );
    assert_eq!(m.get_release().unwrap(), "1");
    assert_eq!(m.get_arch().unwrap(), "x86_64");
    assert_eq!(m.get_build_time().unwrap(), config.epoch);
    let deps = m.get_requires().unwrap();
    assert!(
        deps.iter()
            .any(|d| d.name == "glibc" && d.version == "2.39")
    );
    for dependency in [
        "libgcc",
        "systemd-udev",
        "polkit",
        "libxkbcommon-x11",
        "libwayland-client",
    ] {
        assert!(
            deps.iter().any(|d| d.name == dependency),
            "missing {dependency}"
        );
    }
    let install = m.get_post_install_script().unwrap();
    assert_eq!(install.program.unwrap(), vec!["/bin/sh"]);
    assert!(
        install
            .script
            .contains("/usr/bin/razinux-setup install-access")
    );
    assert!(install.script.contains("/run/udev/control"));
    assert!(install.script.contains("deferred"));
    let remove = m.get_post_uninstall_script().unwrap();
    assert!(remove.script.contains("${1:-}"));
    assert!(remove.script.contains("1532"));
    let mut payload = std::collections::BTreeMap::new();
    for file in package.files().unwrap() {
        let file = file.unwrap();
        assert_eq!(file.metadata.user(), "root");
        assert_eq!(file.metadata.group(), "root");
        assert_eq!(
            file.metadata.modified_at(),
            rpm::Timestamp(config.epoch as u32)
        );
        if file.metadata.file_type() == rpm::FileType::Dir {
            assert_eq!(file.metadata.permissions(), 0o755);
            assert!(
                file.metadata
                    .path()
                    .starts_with("/usr/share/licenses/razinux")
                    || file.metadata.path().starts_with("/usr/share/doc/razinux")
                    || file.metadata.path().starts_with("/usr/lib/razinux")
            );
            continue;
        }
        if let Some(content) = file.content() {
            let mode = if file.metadata.path().starts_with("/usr/bin") {
                0o755
            } else {
                0o644
            };
            assert_eq!(file.metadata.permissions(), mode);
            payload.insert(file.metadata.path(), content.to_vec());
        }
    }
    for binary in ["razinux", "razinux-gui", "razinux-setup"] {
        assert_eq!(
            payload[&PathBuf::from(format!("/usr/bin/{binary}"))],
            fs::read(config.binaries.join(binary)).unwrap()
        );
    }
    assert_eq!(
        payload[Path::new("/usr/lib/razinux/librazinux_audio.so")],
        fs::read(config.binaries.join(razinux_dist::AUDIO_LIBRARY)).unwrap()
    );
    assert_eq!(
        payload[&PathBuf::from("/usr/lib/udev/rules.d/70-razinux.rules")],
        fs::read(source().join("packaging/70-razinux.rules")).unwrap()
    );
    assert!(payload.contains_key(&PathBuf::from(
        "/usr/share/licenses/razinux/third-party/index.json"
    )));
    assert!(payload.contains_key(&PathBuf::from(
        "/usr/share/licenses/razinux/third-party/rust-standard-library/COPYRIGHT-library.html"
    )));
    assert!(
        !payload
            .keys()
            .any(|p| p.to_string_lossy().contains(".PKGINFO"))
    );
    let mut corrupt = fs::read(path).unwrap();
    *corrupt.last_mut().unwrap() ^= 1;
    let bad = t.0.join("corrupt.rpm");
    fs::write(&bad, corrupt).unwrap();
    assert!(
        rpm::Package::open(bad)
            .and_then(|p| p.verify_digests())
            .is_err()
    );
}

#[test]
fn release_rejects_unrepresentable_or_future_rpm_timestamps() {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    for epoch in [u64::MAX, now + 3600] {
        let t = Temp::new();
        let mut config = fixture(&t);
        config.epoch = epoch;
        assert!(build(&config).is_err());
        assert!(!config.output.exists());
    }
}
#[test]
fn rejects_mismatched_binary_versions() {
    let t = Temp::new();
    let config = fixture(&t);
    install_version_fixture(&config.binaries, "razinux-gui", "99.0.0");
    let failure = build(&config).unwrap_err();
    assert_eq!(
        failure.to_string(),
        concat!(
            "razinux-gui version does not match ",
            env!("CARGO_PKG_VERSION")
        ),
    );
}
#[test]
fn rejects_symlinked_binaries() {
    let t = Temp::new();
    let config = fixture(&t);
    let binary = config.binaries.join("razinux-gui");
    fs::remove_file(&binary).unwrap();
    symlink(config.binaries.join("razinux"), binary).unwrap();
    assert!(build(&config).is_err());
}
#[test]
fn existing_artifacts_are_preserved_on_a_repeated_build() {
    let t = Temp::new();
    let config = fixture(&t);
    fs::create_dir(&config.output).unwrap();
    let file = config.output.join(format!(
        "razinux-{}-x86_64-unknown-linux-gnu.tar.gz",
        env!("CARGO_PKG_VERSION")
    ));
    fs::write(&file, "preserve release").unwrap();
    assert!(build(&config).is_err());
    assert_eq!(fs::read_to_string(file).unwrap(), "preserve release");
    assert_eq!(fs::read_dir(&config.output).unwrap().count(), 1);
}
#[test]
fn equivalent_inputs_build_identical_archives_across_directories() {
    let a = Temp::new();
    let b = Temp::new();
    let left = build(&fixture(&a)).unwrap();
    let right = build(&fixture(&b)).unwrap();
    for (a, b) in left.iter().zip(right) {
        assert_eq!(a.file_name(), b.file_name());
        assert_eq!(
            fs::read(a).unwrap(),
            fs::read(b).unwrap(),
            "non-reproducible {}",
            a.display()
        );
    }
}
#[test]
fn arch_package_is_accepted_by_pacman_with_an_install_script() {
    let t = Temp::new();
    let artifacts = build(&fixture(&t)).unwrap();
    let arch = artifacts
        .iter()
        .find(|p| p.to_string_lossy().ends_with(".pkg.tar.zst"))
        .unwrap();
    let database = t.0.join("pacman-db");
    fs::create_dir(&database).unwrap();
    let info = run(
        "pacman",
        &[
            "--config",
            "/dev/null",
            "--dbpath",
            database.to_str().unwrap(),
            "-Qip",
            arch.to_str().unwrap(),
        ],
        &t.0,
    );
    assert!(info.contains("Install Script"));
    assert!(info.contains("Yes"));
}
#[test]
fn download_names_need_no_github_filename_rewriting() {
    let t = Temp::new();
    for path in build(&fixture(&t)).unwrap() {
        let name = path.file_name().unwrap().to_str().unwrap();
        assert!(
            name.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)),
            "unsafe download name {name}"
        );
    }
}
#[test]
fn vcs_package_staging_under_fakeroot_retains_dependency_notices() {
    let metadata = run(
        "makepkg",
        &["--printsrcinfo"],
        &source().join("packaging/arch"),
    );
    let expected_version = format!("pkgver = {}.r0", env!("CARGO_PKG_VERSION").replace('-', ""));
    assert!(
        metadata.lines().any(|line| line.trim() == expected_version),
        "VCS source metadata must match the workspace release version"
    );
    let t = Temp::new();
    let artifacts = build(&fixture(&t)).unwrap();
    let arch = artifacts
        .iter()
        .find(|p| p.to_string_lossy().ends_with(".pkg.tar.zst"))
        .unwrap();
    let checkout = t.0.join("src/razinux");
    fs::create_dir_all(checkout.join("dist")).unwrap();
    fs::create_dir(checkout.join("packaging")).unwrap();
    fs::copy(
        source().join("packaging/install.sh"),
        checkout.join("packaging/install.sh"),
    )
    .unwrap();
    fs::copy(arch, checkout.join("dist").join(arch.file_name().unwrap())).unwrap();
    let staged = t.0.join("pkg");
    fs::create_dir(&staged).unwrap();
    let output = Command::new("fakeroot")
        .args([
            "--",
            "bash",
            "-c",
            "source \"$1\"; srcdir=$2; pkgdir=$3; package",
            "recipe-test",
        ])
        .arg(source().join("packaging/arch/PKGBUILD"))
        .arg(t.0.join("src"))
        .arg(&staged)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        staged
            .join("usr/share/licenses/razinux/third-party/index.json")
            .is_file()
    );
    assert!(!staged.join(".PKGINFO").exists());
}
#[test]
fn statically_linked_rust_library_notices_are_included() {
    let t = Temp::new();
    let config = fixture(&t);
    let artifacts = build(&config).unwrap();
    let archive = artifacts
        .iter()
        .find(|p| p.to_string_lossy().ends_with(".tar.gz"))
        .unwrap();
    let names = run("tar", &["-tzf", archive.to_str().unwrap()], &t.0);
    assert!(names.contains("third-party/rust-standard-library/COPYRIGHT-library.html"));
}

#[test]
fn missing_licence_text_is_a_release_error() {
    let t = Temp::new();
    let config = fixture(&t);
    fs::remove_file(t.0.join("dependency/LICENSE-MIT")).unwrap();
    assert!(build(&config).is_err());
}

#[test]
fn resolved_target_dependencies_all_have_real_notices_including_font_and_upstream_fallbacks() {
    let t = Temp::new();
    let root = source();
    let result = Command::new("cargo")
        .args([
            "metadata",
            "--offline",
            "--locked",
            "--format-version",
            "1",
            "--filter-platform",
            "x86_64-unknown-linux-gnu",
        ])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    let expected = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| !p["source"].is_null())
        .count();
    let count = notices::collect(&root, &t.0.join("notices"), &metadata).unwrap();
    assert_eq!(count, expected);
    let index: serde_json::Value =
        serde_json::from_slice(&fs::read(t.0.join("notices/index.json")).unwrap()).unwrap();
    assert_eq!(index.as_array().unwrap().len(), expected);
    for name in ["epaint_default_fonts", "eframe", "basic-udev", "rpm"] {
        let package = index
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["name"] == name)
            .unwrap();
        assert!(!package["files"].as_array().unwrap().is_empty());
    }
    assert!(
        t.0.join("notices/epaint_default_fonts-0.38.0/fonts/UFL.txt")
            .is_file()
    );
    assert!(
        t.0.join("notices/rpm-0.30.2/upstream/0-CPIO-LICENSE-MIT")
            .is_file()
    );
}
