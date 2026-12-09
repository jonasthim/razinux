//! Pinned tooling/source acquisition and independently rebuilt AppImage runtime.
//! Network acquisition is explicit; release assembly never downloads inputs.
use crate::{Scratch, checksum, copy, fail, regular, relative};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs, io,
    os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn entries(manifest: &Value) -> io::Result<Vec<(&Path, &str, u64, &str)>> {
    if manifest["schema"] != 1 {
        return Err(fail("unsupported AppImage input schema"));
    }
    let rows = manifest["entries"]
        .as_array()
        .filter(|v| !v.is_empty() && v.len() <= 256)
        .ok_or_else(|| fail("AppImage input entries missing"))?;
    let mut names = BTreeSet::new();
    let mut total = 0u64;
    let mut out = vec![];
    for row in rows {
        let path = Path::new(
            row["path"]
                .as_str()
                .ok_or_else(|| fail("input path missing"))?,
        );
        relative(path)?;
        if !names.insert(path) {
            return Err(fail("duplicate AppImage input path"));
        }
        let url = row["url"]
            .as_str()
            .filter(|s| s.starts_with("https://") && !s.chars().any(char::is_control))
            .ok_or_else(|| fail("AppImage inputs require HTTPS URLs"))?;
        let size = row["size"]
            .as_u64()
            .filter(|v| *v > 0 && *v <= 32 * 1024 * 1024)
            .ok_or_else(|| fail("invalid input size"))?;
        total = total
            .checked_add(size)
            .filter(|v| *v <= 64 * 1024 * 1024)
            .ok_or_else(|| fail("AppImage input budget exceeded"))?;
        let hash = row["sha256"]
            .as_str()
            .filter(|s| {
                s.len() == 64
                    && s.bytes()
                        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            })
            .ok_or_else(|| fail("invalid input digest"))?;
        out.push((path, url, size, hash));
    }
    Ok(out)
}
fn verify_file(path: &Path, size: u64, hash: &str) -> io::Result<()> {
    regular(path)?;
    if fs::metadata(path)?.len() != size || checksum(path)? != hash {
        return Err(fail(format!(
            "AppImage input checksum/size mismatch: {}",
            path.display()
        )));
    }
    Ok(())
}
/// Verify all pinned bytes before invoking any downloaded tool or build recipe.
pub fn verify_entries(root: &Path, manifest: &Value) -> io::Result<()> {
    for (name, _, size, hash) in entries(manifest)? {
        verify_file(&root.join(name), size, hash)?;
    }
    Ok(())
}
fn catalog(source: &Path, name: &str) -> io::Result<(Vec<u8>, Value)> {
    let path = source.join("packaging/appimage").join(name);
    regular(&path)?;
    let bytes = fs::read(path)?;
    let parsed = serde_json::from_slice(&bytes).map_err(fail)?;
    Ok((bytes, parsed))
}
fn cache_metadata(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if path.symlink_metadata().is_ok() {
        regular(path)?;
        if fs::read(path)? != bytes {
            return Err(fail(
                "AppImage cache belongs to different input pins; select a new cache directory",
            ));
        }
        return Ok(());
    }
    crate::write(path, bytes, 0o644)
}
fn safe_parent(root: &Path, path: &Path) -> io::Result<()> {
    let mut current = root.to_owned();
    if let Some(parent) = path.parent() {
        for part in parent.components() {
            current.push(part);
            match fs::create_dir(&current) {
                Ok(()) => (),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e),
            };
            if !fs::symlink_metadata(&current)?.file_type().is_dir() {
                return Err(fail("AppImage cache directory must not be a symlink"));
            }
        }
    }
    Ok(())
}
fn fetch_entries(root: &Path, manifest: &Value) -> io::Result<()> {
    for (name, url, size, hash) in entries(manifest)? {
        let path = root.join(name);
        if path.symlink_metadata().is_ok() {
            verify_file(&path, size, hash)?;
            continue;
        }
        safe_parent(root, name)?;
        let temp = Scratch::create(root.join(format!(
            ".download-{}-{}",
            std::process::id(),
            crate::NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )))?;
        let payload = temp.0.join("payload");
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&payload)?;
        let status = Command::new("curl")
            .args([
                "--disable",
                "--fail",
                "--location",
                "--silent",
                "--show-error",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--max-time",
                "120",
                "--retry",
                "2",
                "--max-filesize",
            ])
            .arg(size.to_string())
            .arg(url)
            .stdout(Stdio::from(file))
            .status()?;
        if !status.success() {
            return Err(fail(format!(
                "AppImage input download failed: {}",
                name.display()
            )));
        }
        verify_file(&payload, size, hash)?;
        copy(
            &payload,
            &path,
            if name == Path::new("appimagetool") {
                0o755
            } else {
                0o644
            },
        )?;
    }
    Ok(())
}
/// Explicit opt-in acquisition. Existing bad files are preserved and rejected.
pub fn fetch(source: &Path, cache: &Path) -> io::Result<()> {
    match fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(cache)
    {
        Ok(()) => (),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e),
    }
    if !fs::symlink_metadata(cache)?.file_type().is_dir() {
        return Err(fail("AppImage cache must be a directory"));
    }
    let inputs = cache.join("inputs");
    match fs::create_dir(&inputs) {
        Ok(()) => (),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e),
    }
    if !fs::symlink_metadata(&inputs)?.file_type().is_dir() {
        return Err(fail("AppImage input cache must not be a symlink"));
    }
    let (bytes, manifest) = catalog(source, "runtime-inputs.json")?;
    cache_metadata(&inputs.join("runtime-inputs.json"), &bytes)?;
    fetch_entries(&inputs, &manifest)?;
    let (bytes, tools) = catalog(source, "tools.json")?;
    cache_metadata(&cache.join("tools.json"), &bytes)?;
    fetch_entries(cache, &tools)?;
    Ok(())
}

/// Stage only our native usr payload, original artwork and the complete runtime sources.
pub fn stage_appdir(
    source: &Path,
    native: &Path,
    destination: &Path,
    companion: &Path,
    notices: &Path,
    icon: &Path,
) -> io::Result<()> {
    fs::create_dir(destination)?;
    for path in crate::files(native)? {
        if !path.starts_with("usr") {
            return Err(fail("AppDir accepts only the native usr payload"));
        }
    }
    crate::copy_tree(native, destination)?;
    for (from, to, mode) in [
        ("packaging/AppRun", "AppRun", 0o755),
        ("packaging/razinux.desktop", "razinux.desktop", 0o644),
    ] {
        copy(&source.join(from), &destination.join(to), mode)?;
    }
    for name in ["razinux.png", ".DirIcon"] {
        copy(icon, &destination.join(name), 0o644)?;
    }
    let root = destination.join("usr/share/licenses/razinux/appimage-runtime");
    copy(
        &source.join("packaging/appimage/NOTICE"),
        &root.join("NOTICE"),
        0o644,
    )?;
    crate::copy_tree(notices, &root.join("LICENSES"))?;
    copy(
        companion,
        &root.join(
            companion
                .file_name()
                .ok_or_else(|| fail("source companion filename missing"))?,
        ),
        0o644,
    )
}

pub(crate) struct Prepared {
    _scratch: Scratch,
    runtime: PathBuf,
    tool: PathBuf,
    icon: PathBuf,
    pub(crate) companion: PathBuf,
    notices: PathBuf,
    pub(crate) provenance: Value,
}
fn json_file(path: &Path) -> io::Result<Value> {
    serde_json::from_slice(&fs::read(path)?).map_err(fail)
}
/// appimagetool fills the pinned runtime's 16-byte .digest_md5 data section.
/// Every other runtime byte must stay identical to the accepted source build.
pub fn verify_runtime_image(runtime: &[u8], image: &[u8]) -> io::Result<()> {
    fn part(data: &[u8], start: usize, len: usize) -> io::Result<&[u8]> {
        data.get(
            start
                ..start
                    .checked_add(len)
                    .ok_or_else(|| fail("ELF range overflow"))?,
        )
        .ok_or_else(|| fail("truncated runtime ELF"))
    }
    fn u16_at(data: &[u8], at: usize) -> io::Result<usize> {
        Ok(u16::from_le_bytes(part(data, at, 2)?.try_into().map_err(fail)?) as usize)
    }
    fn u32_at(data: &[u8], at: usize) -> io::Result<usize> {
        usize::try_from(u32::from_le_bytes(
            part(data, at, 4)?.try_into().map_err(fail)?,
        ))
        .map_err(fail)
    }
    fn u64_at(data: &[u8], at: usize) -> io::Result<usize> {
        usize::try_from(u64::from_le_bytes(
            part(data, at, 8)?.try_into().map_err(fail)?,
        ))
        .map_err(fail)
    }
    let header = part(runtime, 0, 64)?;
    if &header[..4] != b"\x7fELF"
        || header[4] != 2
        || header[5] != 1
        || u16_at(header, 18)? != 62
        || image.len() <= runtime.len()
    {
        return Err(fail("expected x86_64 ELF runtime and appended payload"));
    }
    let offset = u64_at(header, 40)?;
    let width = u16_at(header, 58)?;
    let count = u16_at(header, 60)?;
    let strings = u16_at(header, 62)?;
    if width != 64 || count == 0 || strings >= count {
        return Err(fail("unsupported runtime section table"));
    }
    let table = part(
        runtime,
        offset,
        width
            .checked_mul(count)
            .ok_or_else(|| fail("ELF table overflow"))?,
    )?;
    let string_header = part(table, strings * width, width)?;
    let names = part(
        runtime,
        u64_at(string_header, 24)?,
        u64_at(string_header, 32)?,
    )?;
    let mut digest = None;
    for row in table.chunks_exact(width) {
        let name = names
            .get(u32_at(row, 0)?..)
            .ok_or_else(|| fail("invalid ELF section name"))?;
        let end = name
            .iter()
            .position(|v| *v == 0)
            .ok_or_else(|| fail("unterminated ELF section name"))?;
        if &name[..end] == b".digest_md5" {
            let start = u64_at(row, 24)?;
            let size = u64_at(row, 32)?;
            if digest.is_some()
                || u32_at(row, 4)? != 1
                || size != 16
                || start < 64
                || part(runtime, start, size)? != [0u8; 16]
            {
                return Err(fail("invalid reserved runtime digest slot"));
            }
            digest = Some(start..start + size);
        }
    }
    let digest = digest.ok_or_else(|| fail("runtime digest slot missing"))?;
    if image[..digest.start] != runtime[..digest.start]
        || image[digest.end..runtime.len()] != runtime[digest.end..]
    {
        return Err(fail("AppImage changed immutable runtime bytes"));
    }
    Ok(())
}
fn run(mut command: Command, label: &str) -> io::Result<()> {
    if !command.status()?.success() {
        return Err(fail(format!("{label} failed; see build diagnostics")));
    }
    Ok(())
}
fn notice_texts(inputs: &Path, destination: &Path) -> io::Result<()> {
    for (archive, member, name) in [
        (
            "type2-runtime-fedfad51.tar.gz",
            "type2-runtime-fedfad51acc2860b2916a1eef32ba4a500ff31ef/LICENSE",
            "runtime-LICENSE",
        ),
        (
            "type2-runtime-fedfad51.tar.gz",
            "type2-runtime-fedfad51acc2860b2916a1eef32ba4a500ff31ef/src/runtime/runtime.c",
            "runtime-source.c",
        ),
        ("fuse-3.15.0.tar.xz", "fuse-3.15.0/LICENSE", "fuse-LICENSE"),
        (
            "fuse-3.15.0.tar.xz",
            "fuse-3.15.0/LGPL2.txt",
            "fuse-LGPL2.txt",
        ),
        (
            "fuse-3.15.0.tar.xz",
            "fuse-3.15.0/GPL2.txt",
            "fuse-source-GPL2.txt",
        ),
        (
            "squashfuse-0.5.2.tar.gz",
            "squashfuse-0.5.2/LICENSE",
            "squashfuse-LICENSE",
        ),
        (
            "musl-1.2.5.tar.gz",
            "musl-1.2.5/COPYRIGHT",
            "musl-COPYRIGHT",
        ),
        (
            "zstd-1.5.6.tar.gz",
            "zstd-1.5.6/LICENSE",
            "zstd-LICENSE-BSD",
        ),
        ("zlib-1.3.2.tar.gz", "zlib-1.3.2/LICENSE", "zlib-LICENSE"),
        (
            "mimalloc-2.1.7.tar.gz",
            "mimalloc-2.1.7/LICENSE",
            "mimalloc-LICENSE",
        ),
        (
            "fortify-headers-1.1.tar.gz",
            "fortify-headers-1.1/LICENSE",
            "fortify-conservative-LICENSE",
        ),
    ] {
        let out = Command::new("tar")
            .args(["-xOf"])
            .arg(inputs.join(archive))
            .arg(member)
            .output()?;
        if !out.status.success() || out.stdout.is_empty() || out.stdout.len() > 2 * 1024 * 1024 {
            return Err(fail(format!("runtime notice missing: {member}")));
        }
        crate::write(&destination.join(name), &out.stdout, 0o644)?;
    }
    Ok(())
}
fn tool_version(name: &str) -> io::Result<String> {
    let out = Command::new(name).arg("--version").output()?;
    if !out.status.success() {
        return Err(fail("cannot identify runtime build tool"));
    }
    let text = String::from_utf8(out.stdout).map_err(fail)?;
    Ok(text.lines().next().unwrap_or("").to_owned())
}
fn runtime_command(root: &Path) -> io::Result<Command> {
    if let Some(image) = std::env::var_os("RAZINUX_RUNTIME_BUILDER_IMAGE") {
        let image = image
            .to_str()
            .filter(|s| {
                s.strip_prefix("sha256:")
                    .is_some_and(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
            })
            .ok_or_else(|| fail("runtime builder must be a prepared immutable Docker image ID"))?;
        let owner = fs::metadata(root)?;
        for dir in ["home", "cache"] {
            fs::create_dir_all(root.join(dir))?;
        }
        let mut command = Command::new("docker");
        command
            .args([
                "run",
                "--rm",
                "--pull=never",
                "--network=none",
                "--cap-drop=ALL",
                "--security-opt=no-new-privileges",
                "--user",
            ])
            .arg(format!("{}:{}", owner.uid(), owner.gid()))
            .arg("--mount")
            .arg(format!(
                "type=bind,src={},dst={}",
                root.display(),
                root.display()
            ))
            .arg("--env")
            .arg(format!("HOME={}", root.join("home").display()))
            .arg("--env")
            .arg(format!("XDG_CACHE_HOME={}", root.join("cache").display()))
            .args(["--entrypoint", "bash", image]);
        Ok(command)
    } else {
        let mut command = Command::new("unshare");
        command.args(["--user", "--map-current-user", "--net", "bash"]);
        Ok(command)
    }
}
pub(crate) fn prepare(
    source: &Path,
    cache: &Path,
    version: &str,
    epoch: u64,
) -> io::Result<Prepared> {
    let (input_bytes, manifest) = catalog(source, "runtime-inputs.json")?;
    let (tool_bytes, tools) = catalog(source, "tools.json")?;
    if fs::read(cache.join("inputs/runtime-inputs.json"))? != input_bytes
        || fs::read(cache.join("tools.json"))? != tool_bytes
    {
        return Err(fail(
            "AppImage cache pins differ from source; fetch the matching inputs explicitly",
        ));
    }
    verify_entries(&cache.join("inputs"), &manifest)?;
    verify_entries(cache, &tools)?;
    let scratch = Scratch::create(Path::new("/tmp").join(format!(
        "razinux-appimage-{}-{}",
        std::process::id(),
        crate::NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    )))?;
    let stem = format!("razinux-appimage-runtime-source-relink-{version}");
    let bundle = scratch.0.join(&stem);
    fs::create_dir(&bundle)?;
    let inputs = bundle.join("inputs");
    fs::create_dir(&inputs)?;
    crate::write(&inputs.join("runtime-inputs.json"), &input_bytes, 0o644)?;
    for (name, _, _, _) in entries(&manifest)? {
        copy(&cache.join("inputs").join(name), &inputs.join(name), 0o644)?;
    }
    verify_entries(&inputs, &manifest)?;
    for name in [
        "relink-runtime.sh",
        "verify-fuse-relink.sh",
        "NOTICE",
        "README.md",
        "Dockerfile",
    ] {
        copy(
            &source.join("packaging/appimage").join(name),
            &bundle.join(name),
            if name.ends_with(".sh") { 0o755 } else { 0o644 },
        )?;
    }
    copy(
        &source.join("LICENSE"),
        &bundle.join("RAZINUX-LICENSE"),
        0o644,
    )?;
    let notices = bundle.join("LICENSES");
    notice_texts(&inputs, &notices)?;
    let companion = scratch.0.join(format!("{stem}.tar.gz"));
    crate::archive(&scratch.0, &[&stem], &companion, epoch, false)?;
    // Compile from the exact unpacked archive users receive, with no network.
    let unpack = scratch.0.join("unpacked");
    fs::create_dir(&unpack)?;
    let mut extract = Command::new("tar");
    extract.arg("-xzf").arg(&companion).arg("-C").arg(&unpack);
    run(extract, "source companion extraction")?;
    let received = unpack.join(&stem);
    let work = scratch.0.join("runtime-build");
    let mut build = runtime_command(&scratch.0)?;
    build
        .arg(received.join("relink-runtime.sh"))
        .arg(received.join("inputs"))
        .arg(&work);
    run(build, "offline AppImage runtime build")?;
    let built = json_file(&work.join("build-result.json"))?;
    let runtime = work.join("runtime");
    let runtime_hash = checksum(&runtime)?;
    if built["runtime_sha256"] != runtime_hash || built["runtime_source_unchanged"] != true {
        return Err(fail("runtime build provenance failed"));
    }
    let mut prove = runtime_command(&scratch.0)?;
    prove.arg(received.join("verify-fuse-relink.sh")).arg(&work);
    run(prove, "offline changed-library relink")?;
    let relink = json_file(&work.join("relink-result.json"))?;
    if relink["baseline_sha256"] != runtime_hash
        || relink["runtime_source_unchanged"] != true
        || relink["all_link_inputs_private"] != true
    {
        return Err(fail("runtime relink provenance failed"));
    }
    let tool = scratch.0.join("appimagetool");
    copy(&cache.join("appimagetool"), &tool, 0o755)?;
    verify_file(
        &tool,
        tools["entries"][0]["size"]
            .as_u64()
            .ok_or_else(|| fail("tool size missing"))?,
        tools["entries"][0]["sha256"]
            .as_str()
            .ok_or_else(|| fail("tool hash missing"))?,
    )?;
    let icon = scratch.0.join("razinux.png");
    let mut raster = Command::new("rsvg-convert");
    raster
        .args(["-w", "256", "-h", "256", "-o"])
        .arg(&icon)
        .arg(source.join("docs/design/assets/logo.svg"));
    run(raster, "original icon rasterisation")?;
    let mut compilers = built["build_tools"]
        .as_object()
        .cloned()
        .ok_or_else(|| fail("runtime toolchain provenance missing"))?;
    compilers.insert("rsvg-convert".into(), tool_version("rsvg-convert")?.into());
    let provenance = serde_json::json!({"runtime":"independently built from pinned official source","runtime_sha256":runtime_hash,"runtime_bytes":fs::metadata(&runtime)?.len(),"runtime_source_revision":manifest["runtime_source_revision"],"source_manifest_sha256":checksum(&inputs.join("runtime-inputs.json"))?,"recipe_sha256":checksum(&bundle.join("relink-runtime.sh"))?,"source_relink_artifact":companion.file_name().and_then(|name|name.to_str()).ok_or_else(||fail("companion filename must be UTF-8"))?,"source_relink_sha256":checksum(&companion)?,"offline_build":true,"builder_image":std::env::var("RAZINUX_RUNTIME_BUILDER_IMAGE").ok(),"builder_base":std::env::var("RAZINUX_RUNTIME_BUILDER_BASE").ok(),"runtime_md5_slot":"appimagetool fills only the reserved 16-byte .digest_md5 field; all other runtime bytes are checked","changed_fuse_relink_proof":relink,"build_tools":compilers,"appimagetool":tools["entries"][0]});
    Ok(Prepared {
        _scratch: scratch,
        runtime,
        tool,
        icon,
        companion,
        notices,
        provenance,
    })
}
impl Prepared {
    pub(crate) fn assemble(
        &self,
        source: &Path,
        native: &Path,
        output: &Path,
        epoch: u64,
    ) -> io::Result<()> {
        let appdir = self._scratch.0.join("Razinux.AppDir");
        stage_appdir(
            source,
            native,
            &appdir,
            &self.companion,
            &self.notices,
            &self.icon,
        )?;
        let tool_cache = self._scratch.0.join("tool-cache");
        fs::create_dir(&tool_cache)?;
        let mut command = Command::new(&self.tool);
        command
            .args(["--runtime-file"])
            .arg(&self.runtime)
            .args([
                "--comp",
                "zstd",
                "--mksquashfs-opt",
                "-processors",
                "--mksquashfs-opt",
                "2",
            ])
            .arg(&appdir)
            .arg(output)
            .env("ARCH", "x86_64")
            .env("SOURCE_DATE_EPOCH", epoch.to_string())
            .env("APPIMAGE_EXTRACT_AND_RUN", "1")
            .env("TMPDIR", &tool_cache)
            .env_remove("APPDIR")
            .env_remove("NO_CLEANUP")
            .env_remove("TARGET_APPIMAGE");
        run(command, "AppImage assembly")?;
        regular(output)?;
        let runtime = fs::read(&self.runtime)?;
        let image = fs::read(output)?;
        verify_runtime_image(&runtime, &image)?;
        fs::set_permissions(output, fs::Permissions::from_mode(0o755))
    }
}
