#![forbid(unsafe_code)]
//! Release assembly only: no installation, authentication or device operations.
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::PermissionsExt,
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
};
pub mod appimage;
mod aur;
pub mod notices;
mod rpm_package;
pub mod toolchain;
pub const BINARIES: [&str; 3] = ["razinux", "razinux-gui", "razinux-setup"];
pub const AUDIO_LIBRARY: &str = "librazinux_audio.so";
const AUDIO_PAYLOAD: &str = "lib/razinux/librazinux_audio.so";
const DESKTOP_SOURCE: &str = "packaging/razinux.desktop";
const DESKTOP_NAME: &str = "org.razinux.Razinux.desktop";
const APPDATA_NAME: &str = "org.razinux.Razinux.appdata.xml";
const APPDATA_SOURCE: &str = "packaging/org.razinux.Razinux.appdata.xml";
const PAYLOAD: [&str; 13] = [
    "LICENSE",
    "README.md",
    "CHANGELOG.md",
    "Cargo.lock",
    "docs/device-access.md",
    "docs/parity.md",
    "docs/releases.md",
    "packaging/install.sh",
    DESKTOP_SOURCE,
    APPDATA_SOURCE,
    "docs/design/assets/logo.svg",
    "crates/razinux-gui/assets/fonts/inter-OFL.txt",
    "crates/razinux-gui/assets/fonts/spacegrotesk-OFL.txt",
];
static NEXT: AtomicU64 = AtomicU64::new(0);
pub struct Build {
    pub source: PathBuf,
    pub binaries: PathBuf,
    pub output: PathBuf,
    pub revision: String,
    pub target: String,
    pub epoch: u64,
    pub metadata: Value,
    pub toolchain: toolchain::Toolchain,
    /// Optional explicit source/tool cache. CI release candidates require it.
    pub appimage_tools: Option<PathBuf>,
}
struct Scratch(PathBuf);
impl Scratch {
    fn create(path: PathBuf) -> io::Result<Self> {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        Ok(Self(path))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
pub(crate) fn fail(text: impl std::fmt::Display) -> io::Error {
    io::Error::other(text.to_string())
}
pub(crate) fn relative(path: &Path) -> io::Result<()> {
    if path.as_os_str().is_empty()
        || path
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
        || path
            .to_str()
            .is_none_or(|s| s.chars().any(|c| c.is_control() || c == '\\'))
    {
        return Err(fail("payload paths must be normal relative UTF-8 paths"));
    }
    Ok(())
}
pub(crate) fn regular(path: &Path) -> io::Result<()> {
    if !fs::symlink_metadata(path)?.file_type().is_file() {
        return Err(fail(format!(
            "refusing non-regular payload file: {}",
            path.display()
        )));
    }
    Ok(())
}
pub(crate) fn write(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.set_permissions(fs::Permissions::from_mode(mode))?;
    Ok(())
}
pub(crate) fn copy(from: &Path, to: &Path, mode: u32) -> io::Result<()> {
    regular(from)?;
    write(to, &fs::read(from)?, mode)
}
pub(crate) fn checksum(path: &Path) -> io::Result<String> {
    let out = Command::new("sha256sum").arg("--").arg(path).output()?;
    if !out.status.success() {
        return Err(fail("sha256sum failed"));
    }
    let text = String::from_utf8(out.stdout).map_err(fail)?;
    let hash = text.split_whitespace().next().unwrap_or("");
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(fail("invalid sha256sum output"));
    }
    Ok(hash.into())
}
fn files(root: &Path) -> io::Result<Vec<PathBuf>> {
    fn walk(base: &Path, root: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                return Err(fail("symlinks are not permitted in release payloads"));
            }
            if kind.is_dir() {
                walk(base, &entry.path(), out)?;
            } else if kind.is_file() {
                let p = entry.path().strip_prefix(base).map_err(fail)?.to_owned();
                relative(&p)?;
                out.push(p);
            } else {
                return Err(fail("special file in release payload"));
            }
        }
        Ok(())
    }
    let mut paths = vec![];
    walk(root, root, &mut paths)?;
    paths.sort();
    Ok(paths)
}
fn hashes(root: &Path, names: &[PathBuf]) -> io::Result<Vec<u8>> {
    let mut text = String::new();
    for name in names {
        relative(name)?;
        text.push_str(&format!(
            "{}  {}\n",
            checksum(&root.join(name))?,
            name.display()
        ));
    }
    Ok(text.into_bytes())
}
fn archive(root: &Path, entries: &[&str], output: &Path, epoch: u64, zstd: bool) -> io::Result<()> {
    let mut tar = Command::new("tar")
        .args([
            "--sort=name",
            "--format=gnu",
            "--owner=0",
            "--group=0",
            "--numeric-owner",
            "--mode=u=rwX,go=rX",
        ])
        .arg(format!("--mtime=@{epoch}"))
        .args(["-c", "-C"])
        .arg(root)
        .arg("--")
        .args(entries)
        .stdout(Stdio::piped())
        .spawn()?;
    let mut compressor = if zstd {
        let mut c = Command::new("zstd");
        c.args(["-q", "-T1", "-10"]);
        c
    } else {
        let mut c = Command::new("gzip");
        c.arg("-n");
        c
    };
    let destination = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    destination.set_permissions(fs::Permissions::from_mode(0o644))?;
    let status = compressor
        .stdin(Stdio::from(
            tar.stdout
                .take()
                .ok_or_else(|| fail("tar output unavailable"))?,
        ))
        .stdout(Stdio::from(destination))
        .status();
    drop(compressor);
    if status.is_err() {
        let _ = tar.kill();
    }
    let tar_status = tar.wait()?;
    if !status?.success() || !tar_status.success() {
        return Err(fail("archive compression failed"));
    }
    Ok(())
}
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    for name in files(from)? {
        let source = from.join(&name);
        let mode = if fs::metadata(&source)?.permissions().mode() & 0o111 != 0 {
            0o755
        } else {
            0o644
        };
        copy(&source, &to.join(name), mode)?;
    }
    Ok(())
}
fn native_payload(portable: &Path, native: &Path) -> io::Result<()> {
    fs::create_dir(native)?;
    for binary in BINARIES {
        copy(
            &portable.join("bin").join(binary),
            &native.join("usr/bin").join(binary),
            0o755,
        )?;
    }
    copy(
        &portable.join(AUDIO_PAYLOAD),
        &native.join("usr").join(AUDIO_PAYLOAD),
        0o644,
    )?;
    copy(
        &portable.join(DESKTOP_SOURCE),
        &native.join("usr/share/applications").join(DESKTOP_NAME),
        0o644,
    )?;
    copy(
        &portable.join(APPDATA_SOURCE),
        &native.join("usr/share/metainfo").join(APPDATA_NAME),
        0o644,
    )?;
    copy(
        &portable.join("docs/design/assets/logo.svg"),
        &native.join("usr/share/icons/hicolor/scalable/apps/razinux.svg"),
        0o644,
    )?;
    copy(
        &portable.join("LICENSE"),
        &native.join("usr/share/licenses/razinux/LICENSE"),
        0o644,
    )?;
    for name in [
        "inter-OFL.txt",
        "spacegrotesk-OFL.txt",
        "jetbrainsmono-OFL.txt",
    ] {
        copy(
            &portable.join("crates/razinux-gui/assets/fonts").join(name),
            &native.join("usr/share/licenses/razinux").join(name),
            0o644,
        )?;
    }
    copy_tree(
        &portable.join("share/licenses/razinux/third-party"),
        &native.join("usr/share/licenses/razinux/third-party"),
    )?;
    for name in ["README.md", "release.json", "RELEASE_NOTES.md"] {
        copy(
            &portable.join(name),
            &native.join("usr/share/doc/razinux").join(name),
            0o644,
        )?;
    }
    razinux_setup::stage_access(native)?;
    Ok(())
}
pub fn build(input: &Build) -> io::Result<Vec<PathBuf>> {
    let version = env!("CARGO_PKG_VERSION");
    if !version.starts_with("0.") {
        return Err(fail(
            "1.0 and later require verified parity acceptance before assembly",
        ));
    }
    if input.revision.len() != 40
        || !input.revision.bytes().all(|b| b.is_ascii_hexdigit())
        || input.epoch == 0
    {
        return Err(fail("invalid source provenance"));
    }
    let rpm_epoch =
        u32::try_from(input.epoch).map_err(|_| fail("source epoch exceeds RPM timestamp range"))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(fail)?
        .as_secs();
    if input.epoch > now {
        return Err(fail("source epoch must not be in the future"));
    }
    let (deb_arch, arch) = match input.target.as_str() {
        "x86_64-unknown-linux-gnu" => ("amd64", "x86_64"),
        _ => return Err(fail("unverified release target")),
    };
    for name in BINARIES {
        let path = input.binaries.join(name);
        regular(&path)?;
        let output = Command::new(&path)
            .arg("--version")
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .output()?;
        if !output.status.success() || output.stdout != format!("{name} {version}\n").as_bytes() {
            return Err(fail(format!("{name} version does not match {version}")));
        }
    }
    let audio_library = input.binaries.join(AUDIO_LIBRARY);
    regular(&audio_library)?;
    fs::create_dir_all(&input.output)?;
    if fs::symlink_metadata(&input.output)?
        .file_type()
        .is_symlink()
    {
        return Err(fail("output directory must not be a symlink"));
    }
    let scratch = Scratch::create(input.output.join(format!(
        ".razinux-dist-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )))?;
    let stem = format!("razinux-{version}-{}", input.target);
    let portable = scratch.0.join(&stem);
    fs::create_dir(&portable)?;
    for path in PAYLOAD
        .into_iter()
        .chain(["crates/razinux-gui/assets/fonts/jetbrainsmono-OFL.txt"])
    {
        let source_path = if path == "README.md" {
            "packaging/PORTABLE.md"
        } else {
            path
        };
        copy(
            &input.source.join(source_path),
            &portable.join(path),
            if path.ends_with(".sh") { 0o755 } else { 0o644 },
        )?;
    }
    copy(
        &input.source.join(format!("docs/releases/v{version}.md")),
        &portable.join("RELEASE_NOTES.md"),
        0o644,
    )?;
    for name in BINARIES {
        copy(
            &input.binaries.join(name),
            &portable.join("bin").join(name),
            0o755,
        )?;
    }
    copy(&audio_library, &portable.join(AUDIO_PAYLOAD), 0o644)?;
    let count = notices::collect(
        &input.source,
        &portable.join("share/licenses/razinux/third-party"),
        &input.metadata,
    )?;
    input
        .toolchain
        .collect(&portable.join("share/licenses/razinux/third-party"))?;
    let deb_version = version.replacen('-', "~", 1);
    let arch_version = version.replace('-', "");
    let prepared = input
        .appimage_tools
        .as_ref()
        .map(|cache| appimage::prepare(&input.source, cache, version, input.epoch))
        .transpose()?;
    let manifest = json!({
        "version": version,
        "revision": input.revision,
        "target": input.target,
        "source_date_epoch": input.epoch,
        "source_url": format!("https://github.com/jonasthim/razinux/tree/{}", input.revision),
        "full_synapse_compatibility": false,
        "gui_backend": "native-interface-inventory",
        "demo_backend_available": true,
        "hardware_settings_writes": true,
        "hardware_write_scope": [{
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
        }],
        "implemented": [
            "Wired Naga Pro Base-layer side-button plain-key editing and restoration in Gear",
            "Wired Naga Pro active-stage coupled DPI editing with complete device readback",
            "Wired Naga Pro scroll-wheel Off and Static lighting with complete device readback",
            "Razer USB/HID metadata discovery",
            "Native cached interface inventory and isolated resident metadata monitoring",
            "Naga Pro 008f/0090 getter diagnostic",
            "Measured 008f and 0090 firmware 2.1 stage diagnostics in Gear Performance",
            "Wired Naga Pro profile 1 polling-rate readout in Gear",
            "Wired Naga Pro slot 1 top-button readback with separate requested and reported modes",
            "Wired Naga Pro slot 1 lighting brightness readback by reported zone",
            "Wired Naga Pro firmware effect diagnostic with separate requested and echoed selectors",
            "Naga Pro firmware 2.1 battery and power readback through its active USB receiver",
            "Naga Pro firmware 2.1 stored profile 1 polling and five top-button assignments through its active USB receiver",
            "Gear groups uniquely matched Naga Pro cable and receiver connections",
            "Wired Viper Mini firmware 1.3 sensitivity, device-wide polling and slot 1 brightness readback",
            "Automatic idle resident replacement in the same workspace after an update",
            "Home tile/list/empty/setup demonstration",
            "Mouse configuration demonstration",
            "Keyboard configuration demonstration",
            "Headset lighting and unmapped audio demonstration",
            "installer USB access integration",
            "Standalone portable administrator-authenticated device access setup",
            "Durable profiles, ordered app rules and internal JSON import/export",
            "Focused-window macro recording, editing and demonstration playback",
            "Backend support catalogue with explicit demonstration provenance",
            "Local Settings accent and saved app-switching intent",
            "Bounded demonstration capture and local JSON export",
            "Search navigation and staged lighting drafts",
            "Private resident workspace service and nonblocking desktop persistence",
            "Read-only Linux input-source catalogue and observed-node admission through a guarded ordinary-user capture worker",
            "Selected-source resident record-input CLI recording of Linux keys, buttons and six raw relative axes with preserved report/sample timing",
            "Validated Linux input frames and bounded workspace transfer",
            "External/configured Stop and consumed-report progress with bounded draining",
            "Native GUI selected-source Linux input recording with explicit consent and transactional draft completion",
            "Installer-managed Razer input-event access with exact observed-node refresh",
            "Guarded Rescan retry of a failed initial workspace load after explicit resident replacement",
            "Installer-owned historical policy archival and modern Linux device-access activation",
            "Native frameless edge/corner window resizing with a bounded smaller minimum",
            "Observed USB-parent association and generation-bound connection handles",
            "Resident getter, discovery and input workers survive executable replacement",
            "Arch and Debian X11 runtime dependencies and offline native package removal",
            "KWin window class selection opens a profile rule draft for explicit Save",
            "Focused-application profile selection in the open KDE Wayland desktop",
            "Wired Naga Pro performance import from a Synapse 4 profile",
            "Unassigned wired Viper Mini performance import from a Synapse 4 profile",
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
        ],
        "rustc": input.toolchain.version,
        "third_party_packages": count,
        "deb_version": deb_version,
        "arch_version": format!("{arch_version}-1"),
        "limitations": concat!(
            "Cross-desktop file chooser acceptance, physical GUI recording and live ",
            "active/inactive-seat ACL acceptance, multi-source and absolute capture, ",
            "other physical button remapping, macro triggers and system input playback ",
            "across remaining desktop stacks, automatic hardware profile application, ",
            "remaining device/input runtime integration, other device protocols, ",
            "other hardware settings writes and applied-setting readback, headset audio ",
            "controls and DSP equivalence, firmware and pairing remain in development. ",
            "See docs/parity.md."
        )
    });
    let manifest = {
        let mut manifest = manifest;
        manifest["audio_plugin"] = json!({
            "portable_path": AUDIO_PAYLOAD,
            "native_path": format!("usr/{AUDIO_PAYLOAD}"),
            "sha256": checksum(&portable.join(AUDIO_PAYLOAD))?,
            "host_route": "explicit PipeWire stereo sink",
            "sample_rate_hz": 48000,
            "vendor_configuration_bundled": false
        });
        if let Some(image) = &prepared {
            manifest["appimage"] = image.provenance.clone();
        }
        manifest
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest).map_err(fail)?;
    write(&portable.join("release.json"), &manifest_bytes, 0o644)?;
    write(
        &portable.join("FILELIST.sha256"),
        &hashes(&portable, &files(&portable)?)?,
        0o644,
    )?;
    let outbox = scratch.0.join("artifacts");
    fs::create_dir(&outbox)?;
    let archive_name = format!("{stem}.tar.gz");
    archive(
        &scratch.0,
        &[&stem],
        &outbox.join(&archive_name),
        input.epoch,
        false,
    )?;
    let native = scratch.0.join("native");
    native_payload(&portable, &native)?;
    let mut image_names = vec![];
    if let Some(image) = &prepared {
        let name = format!("Razinux-{version}-x86_64.AppImage");
        image.assemble(&input.source, &native, &outbox.join(&name), input.epoch)?;
        let companion = image
            .companion
            .file_name()
            .ok_or_else(|| fail("source companion name missing"))?;
        copy(&image.companion, &outbox.join(companion), 0o644)?;
        image_names.push(PathBuf::from(name));
        image_names.push(PathBuf::from(companion));
    }
    let rpm_name = format!("razinux-{version}-1.x86_64.rpm");
    rpm_package::assemble(
        &input.source,
        &native,
        &outbox.join(&rpm_name),
        version,
        rpm_epoch,
    )?;
    let debdir = scratch.0.join("deb");
    fs::create_dir(&debdir)?;
    let control = scratch.0.join("control");
    fs::create_dir(&control)?;
    let text = format!(
        "Package: razinux\nVersion: {deb_version}\nSection: utils\nPriority: optional\nArchitecture: {deb_arch}\nMaintainer: Razinux contributors\nHomepage: https://github.com/jonasthim/razinux\nDepends: libc6 (>= 2.39), libgcc-s1, libx11-6, libxcursor1, libxi6, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libgl1, udev, pkexec\nSuggests: pipewire-bin, wireplumber (>= 0.5.18)\nDescription: Independent Razer configuration foundation preview\n Demo GUI and limited Naga Pro getter diagnostics; full compatibility unfinished.\n"
    );
    write(&control.join("control"), text.as_bytes(), 0o644)?;
    for hook in ["postinst", "postrm"] {
        copy(
            &input.source.join("packaging/debian").join(hook),
            &control.join(hook),
            0o755,
        )?;
    }
    archive(
        &control,
        &["."],
        &debdir.join("control.tar.gz"),
        input.epoch,
        false,
    )?;
    archive(
        &native,
        &["usr"],
        &debdir.join("data.tar.gz"),
        input.epoch,
        false,
    )?;
    write(&debdir.join("debian-binary"), b"2.0\n", 0o644)?;
    let deb_name = format!("razinux_{version}_{deb_arch}.deb");
    let result = Command::new("ar")
        .arg("crD")
        .arg(outbox.join(&deb_name))
        .args(["debian-binary", "control.tar.gz", "data.tar.gz"])
        .current_dir(&debdir)
        .status()?;
    if !result.success() {
        return Err(fail("Debian ar assembly failed"));
    }
    let pkginfo = format!(
        "pkgname = razinux\npkgbase = razinux\npkgver = {arch_version}-1\npkgdesc = Independent Razer configuration foundation preview\nurl = https://github.com/jonasthim/razinux\nbuilddate = {}\npackager = Razinux contributors\nsize = {}\narch = {arch}\nlicense = MIT\nconflict = razinux-git\nconflict = razinux-bin\ndepend = glibc>=2.39\ndepend = gcc-libs\ndepend = systemd\ndepend = systemd-libs\ndepend = libx11\ndepend = libxcursor\ndepend = libxi\ndepend = libxkbcommon\ndepend = libxkbcommon-x11\ndepend = wayland\ndepend = libglvnd\ndepend = polkit\n",
        input.epoch,
        files(&native)?
            .iter()
            .map(|p| fs::metadata(native.join(p)).map(|m| m.len()))
            .collect::<io::Result<Vec<_>>>()?
            .iter()
            .sum::<u64>()
    );
    let pkginfo = format!(
        "{pkginfo}optdepend = pipewire: Playback audio processing\noptdepend = wireplumber>=0.5.18: Selected-sink playback routing\n"
    );
    write(&native.join(".PKGINFO"), pkginfo.as_bytes(), 0o644)?;
    copy(
        &input.source.join("packaging/arch/razinux.install"),
        &native.join(".INSTALL"),
        0o644,
    )?;
    let arch_name = format!("razinux-{arch_version}-1-{arch}.pkg.tar.zst");
    archive(
        &native,
        &[".PKGINFO", ".INSTALL", "usr"],
        &outbox.join(&arch_name),
        input.epoch,
        true,
    )?;
    let aur = scratch.0.join("aur");
    aur::stage(
        &input.source,
        &aur,
        version,
        &arch_version,
        &outbox.join(&arch_name),
    )?;
    let aur_name = format!("razinux-bin-{version}-aur.tar.gz");
    archive(
        &aur,
        &["PKGBUILD", ".SRCINFO", "razinux.install"],
        &outbox.join(&aur_name),
        input.epoch,
        false,
    )?;
    write(&outbox.join("release.json"), &manifest_bytes, 0o644)?;
    copy(
        &portable.join("RELEASE_NOTES.md"),
        &outbox.join("RELEASE_NOTES.md"),
        0o644,
    )?;
    let mut names = vec![
        PathBuf::from(archive_name),
        deb_name.into(),
        arch_name.into(),
        "release.json".into(),
        "RELEASE_NOTES.md".into(),
        aur_name.into(),
        rpm_name.into(),
    ];
    names.extend(image_names);
    write(&outbox.join("SHA256SUMS"), &hashes(&outbox, &names)?, 0o644)?;
    names.push("SHA256SUMS".into());
    for name in &names {
        if input.output.join(name).symlink_metadata().is_ok() {
            return Err(fail(
                "release artifact already exists; refusing to replace it",
            ));
        }
    }
    let mut published = vec![];
    for name in names {
        let path = input.output.join(&name);
        if let Err(error) = fs::hard_link(outbox.join(name), &path) {
            for p in published {
                let _ = fs::remove_file(p);
            }
            return Err(error);
        }
        published.push(path);
    }
    Ok(published)
}

#[cfg(test)]
mod scratch_test {
    use super::*;
    #[test]
    fn failed_exclusive_creation_preserves_the_existing_directory() {
        let parent =
            std::env::temp_dir().join(format!("razinux-scratch-regression-{}", std::process::id()));
        fs::create_dir(&parent).unwrap();
        let path = parent.join("existing");
        fs::create_dir(&path).unwrap();
        fs::write(path.join("sentinel"), "preserve").unwrap();
        assert!(Scratch::create(path.clone()).is_err());
        assert_eq!(
            fs::read_to_string(path.join("sentinel")).unwrap(),
            "preserve"
        );
        fs::remove_dir_all(parent).unwrap();
    }
}
