#![forbid(unsafe_code)]
use razinux_dist::{AUDIO_LIBRARY, BINARIES, Build};
use std::{
    env,
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
};
const USAGE: &str = "Usage: razinux-dist [--output DIRECTORY] [--appimage-tools DIRECTORY]\n       razinux-dist --fetch-appimage-tools DIRECTORY\nRun at a clean repository root; the tool builds locked release executables before assembly.\nAppImage assembly uses explicitly fetched source/tool pins and an offline source build.\nAssembles 0.x development release packages.";
fn command(source: &Path, name: &str, args: &[&str]) -> io::Result<String> {
    let output = Command::new(name).args(args).current_dir(source).output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "{name} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    String::from_utf8(output.stdout).map_err(io::Error::other)
}
fn compile(source: &Path, target: &str, metadata: &serde_json::Value) -> io::Result<PathBuf> {
    let packages = metadata["packages"]
        .as_array()
        .ok_or_else(|| io::Error::other("package metadata missing"))?;
    let members = metadata["workspace_members"]
        .as_array()
        .ok_or_else(|| io::Error::other("workspace identities missing"))?;
    let mut identities = std::collections::BTreeMap::new();
    for name in BINARIES.into_iter().chain(["razinux-audio"]) {
        let package = packages
            .iter()
            .find(|p| p["name"] == name && members.contains(&p["id"]))
            .ok_or_else(|| io::Error::other("release package is not a workspace member"))?;
        identities.insert(name, package["id"].clone());
    }
    let mut cargo = Command::new("cargo");
    cargo.current_dir(source).args([
        "build",
        "--offline",
        "--locked",
        "--release",
        "--target",
        target,
        "--message-format=json-render-diagnostics",
    ]);
    for name in identities.keys() {
        cargo.args(["-p", name]);
    }
    let output = cargo
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(
            "locked release build failed; see Cargo diagnostics",
        ));
    }
    let mut artifacts = std::collections::BTreeMap::new();
    let mut libraries = std::collections::BTreeSet::new();
    for line in output.stdout.split(|b| *b == b'\n') {
        let Ok(message) = serde_json::from_slice::<serde_json::Value>(line) else {
            continue;
        };
        let Some(name) = message["target"]["name"].as_str() else {
            continue;
        };
        if message["reason"] != "compiler-artifact" {
            continue;
        }
        let Some(kinds) = message["target"]["kind"].as_array() else {
            continue;
        };
        if BINARIES.contains(&name)
            && identities.get(name) == Some(&message["package_id"])
            && kinds.iter().any(|v| v == "bin")
            && let Some(path) = message["executable"].as_str()
        {
            if matches!(name, "razinux" | "razinux-gui") {
                let features = message["features"]
                    .as_array()
                    .ok_or_else(|| io::Error::other("Cargo release features missing"))?;
                let has = |feature| features.iter().any(|value| value.as_str() == Some(feature));
                if !has("naga-side-button-wired-trial")
                    || !has("naga-dpi-wired")
                    || !has("naga-wired-wheel-lighting-trial")
                    || !has("naga-wired-brightness-trial")
                    || has("naga-side-button-write-lab")
                    || has("naga-dpi-write-lab")
                    || has("naga-lighting-write-lab")
                {
                    return Err(io::Error::other(format!(
                        "{name} release build must include the verified wired Naga controls with USB lab writes disabled"
                    )));
                }
            }
            artifacts.insert(name.to_owned(), PathBuf::from(path));
        }
        if name == "razinux_audio"
            && identities.get("razinux-audio") == Some(&message["package_id"])
            && kinds.iter().any(|v| v == "cdylib")
            && let Some(filenames) = message["filenames"].as_array()
        {
            libraries.extend(
                filenames
                    .iter()
                    .filter_map(|value| value.as_str())
                    .map(PathBuf::from)
                    .filter(|path| path.file_name() == Some(AUDIO_LIBRARY.as_ref())),
            );
        }
    }
    let mut directory = None;
    for name in BINARIES {
        let path = artifacts
            .get(name)
            .ok_or_else(|| io::Error::other("Cargo did not produce all release executables"))?;
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("Cargo executable path has no parent"))?
            .canonicalize()?;
        if directory
            .as_ref()
            .is_some_and(|previous| previous != &parent)
        {
            return Err(io::Error::other(
                "release executables have different output roots",
            ));
        }
        directory = Some(parent);
    }
    let directory = directory.ok_or_else(|| io::Error::other("no Cargo output root"))?;
    let library = directory.join(AUDIO_LIBRARY);
    if !libraries
        .into_iter()
        .filter_map(|path| path.canonicalize().ok())
        .any(|path| path == library)
    {
        return Err(io::Error::other(
            "Cargo did not produce the workspace audio library beside the release executables",
        ));
    }
    Ok(directory)
}
fn run(output: PathBuf, appimage_tools: Option<PathBuf>) -> io::Result<()> {
    let source = env::current_dir()?.canonicalize()?;
    let root = command(&source, "git", &["rev-parse", "--show-toplevel"])?;
    if Path::new(root.trim()).canonicalize()? != source {
        return Err(io::Error::other("run at the repository root"));
    }
    if !command(
        &source,
        "git",
        &["status", "--porcelain", "--untracked-files=normal"],
    )?
    .is_empty()
    {
        return Err(io::Error::other(
            "uncommitted source: commit or isolate all source changes before assembling a release",
        ));
    }
    let revision = command(&source, "git", &["rev-parse", "HEAD"])?
        .trim()
        .to_owned();
    let epoch = command(&source, "git", &["log", "-1", "--format=%ct"])?
        .trim()
        .parse()
        .map_err(io::Error::other)?;
    let target = "x86_64-unknown-linux-gnu";
    if env::consts::ARCH != "x86_64" || env::consts::OS != "linux" {
        return Err(io::Error::other(
            "this release target has not been verified on this host",
        ));
    }
    let metadata: serde_json::Value = serde_json::from_str(&command(
        &source,
        "cargo",
        &[
            "metadata",
            "--offline",
            "--locked",
            "--format-version",
            "1",
            "--filter-platform",
            target,
        ],
    )?)
    .map_err(io::Error::other)?;
    let toolchain = razinux_dist::toolchain::Toolchain::installed()?;
    let binary_root = compile(&source, target, &metadata)?;
    if command(&source, "git", &["rev-parse", "HEAD"])?.trim() != revision
        || !command(
            &source,
            "git",
            &["status", "--porcelain", "--untracked-files=normal"],
        )?
        .is_empty()
    {
        return Err(io::Error::other(
            "source changed while compiling the release",
        ));
    }
    let output_root = if output.is_absolute() {
        output
    } else {
        source.join(output)
    };
    let paths = razinux_dist::build(&Build {
        source,
        binaries: binary_root,
        output: output_root,
        revision,
        target: target.into(),
        epoch,
        metadata,
        toolchain,
        appimage_tools,
    })?;
    for path in paths {
        println!("{}", path.display());
    }
    Ok(())
}
fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    if args == [OsString::from("--help")] {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if args == [OsString::from("--version")] {
        println!("razinux-dist {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if let [flag, path] = args.as_slice()
        && flag == "--fetch-appimage-tools"
        && !path.is_empty()
    {
        return match env::current_dir()
            .and_then(|source| razinux_dist::appimage::fetch(&source, Path::new(path)))
        {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("AppImage input acquisition failed: {error}");
                ExitCode::FAILURE
            }
        };
    }
    let mut output = PathBuf::from("dist");
    let mut appimage_tools = None;
    let mut cursor = 0;
    while cursor < args.len() {
        let flag = &args[cursor];
        let Some(value) = args.get(cursor + 1).filter(|v| !v.is_empty()) else {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        };
        if flag == "--output" {
            output = value.into();
        } else if flag == "--appimage-tools" && appimage_tools.is_none() {
            appimage_tools = Some(PathBuf::from(value));
        } else {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
        cursor += 2;
    }
    match run(output, appimage_tools) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Release assembly failed: {error}");
            ExitCode::FAILURE
        }
    }
}
