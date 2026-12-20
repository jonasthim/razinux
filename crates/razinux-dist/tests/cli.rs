use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "razinux-dist-cli-test-{}-{}",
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
#[test]
fn help_and_version_are_available_outside_a_repository() {
    let t = Temp::new();
    for flag in ["--help", "--version"] {
        let output = Command::new(env!("CARGO_BIN_EXE_razinux-dist"))
            .arg(flag)
            .current_dir(&t.0)
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(text.contains(if flag == "--help" {
            "Usage: razinux-dist"
        } else {
            env!("CARGO_PKG_VERSION")
        }));
    }
    assert_eq!(fs::read_dir(&t.0).unwrap().count(), 0);
}
#[test]
fn dirty_source_is_rejected_before_creating_release_artifacts() {
    let t = Temp::new();
    for args in [
        vec!["init", "-q"],
        vec!["add", "tracked"],
        vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    ] {
        if args[0] == "add" {
            fs::write(t.0.join("tracked"), "original").unwrap();
        }
        assert!(
            Command::new("git")
                .args([
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "core.hooksPath=/dev/null"
                ])
                .args(args)
                .current_dir(&t.0)
                .status()
                .unwrap()
                .success()
        );
    }
    fs::write(t.0.join("tracked"), "modified").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_razinux-dist"))
        .current_dir(&t.0)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("uncommitted source"));
    assert!(!t.0.join("dist").exists());
}
#[test]
fn malformed_arguments_exit_as_usage_errors() {
    for args in [
        vec!["--output"],
        vec!["--unknown"],
        vec!["--binaries", "stale-target"],
        vec!["--output", ""],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_razinux-dist"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
    }
}

fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &dest)
        } else {
            fs::copy(entry.path(), dest).unwrap();
        }
    }
}
#[test]
fn production_assembly_uses_locked_cargo_outputs_instead_of_stale_same_version_binaries() {
    use std::os::unix::fs::PermissionsExt;
    let t = Temp::new();
    let root = t.0.join("source");
    fs::create_dir(&root).unwrap();
    let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    copy_tree(&project.join("packaging"), &root.join("packaging"));
    copy_tree(&project.join("docs/releases"), &root.join("docs/releases"));
    for file in [
        "LICENSE",
        "CHANGELOG.md",
        ".gitignore",
        "docs/device-access.md",
        "docs/parity.md",
        "docs/releases.md",
        "docs/design/assets/logo.svg",
        "crates/razinux-gui/assets/fonts/inter-OFL.txt",
        "crates/razinux-gui/assets/fonts/spacegrotesk-OFL.txt",
        "crates/razinux-gui/assets/fonts/jetbrainsmono-OFL.txt",
    ] {
        let dest = root.join(file);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(project.join(file), dest).unwrap();
    }
    fs::write(root.join("Cargo.toml"),"[workspace]\nmembers=['crates/razinux','crates/razinux-gui','crates/razinux-setup','crates/razinux-audio']\nresolver='3'\n").unwrap();
    let lock = fs::read_to_string(project.join("Cargo.lock")).unwrap();
    let package = lock
        .split("[[package]]")
        .find(|p| p.contains("name = \"cfg-if\""))
        .unwrap();
    let dependency = package
        .lines()
        .find(|line| line.starts_with("version = "))
        .unwrap()
        .trim_start_matches("version = ")
        .trim_matches('"');
    for name in ["razinux", "razinux-gui", "razinux-setup"] {
        let dir = root.join("crates").join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        let features = if name == "razinux-setup" {
            ""
        } else {
            "[features]\ndefault=['naga-side-button-wired-trial', 'naga-dpi-wired', 'naga-wired-wheel-lighting-trial', 'naga-wired-brightness-trial']\nnaga-side-button-wired-trial=[]\nnaga-dpi-wired=[]\nnaga-wired-wheel-lighting-trial=[]\nnaga-wired-brightness-trial=[]\n"
        };
        fs::write(
            dir.join("Cargo.toml"),
            format!(
                "[package]\nname='{name}'\nversion='{}'\nedition='2024'\n{features}[dependencies]\ncfg-if='={dependency}'\n",
                env!("CARGO_PKG_VERSION")
            ),
        )
        .unwrap();
        fs::write(dir.join("src/main.rs"),format!("fn main(){{if std::env::args().nth(1).as_deref()==Some(\"--version\"){{println!(\"{name} {{}}\",env!(\"CARGO_PKG_VERSION\"));}}else{{println!(\"fresh-build\");}}}}\n")).unwrap();
        let stale = root.join("target/release").join(name);
        fs::create_dir_all(stale.parent().unwrap()).unwrap();
        fs::write(&stale,format!("#!/bin/sh\nif [ \"${{1:-}}\" = --version ]; then echo '{name} {}'; else echo stale-build; fi\n",env!("CARGO_PKG_VERSION"))).unwrap();
        fs::set_permissions(stale, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let audio = root.join("crates/razinux-audio");
    fs::create_dir_all(audio.join("src")).unwrap();
    fs::write(audio.join("Cargo.toml"), format!(
        "[package]\nname='razinux-audio'\nversion='{}'\nedition='2024'\n[lib]\ncrate-type=['cdylib']\n",
        env!("CARGO_PKG_VERSION")
    )).unwrap();
    fs::write(
        audio.join("src/lib.rs"),
        "#[unsafe(no_mangle)]\npub extern \"C\" fn exact_workspace_audio() -> u8 { 1 }\n",
    )
    .unwrap();
    fs::write(
        root.join("target/release/librazinux_audio.so"),
        b"stale build",
    )
    .unwrap();
    assert!(
        Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(&root)
            .output()
            .unwrap()
            .status
            .success()
    );
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    ] {
        assert!(
            Command::new("git")
                .args([
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "core.hooksPath=/dev/null"
                ])
                .args(args)
                .current_dir(&root)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    let out = t.0.join("artifacts");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux-dist"))
        .arg("--output")
        .arg(&out)
        .env("CARGO_TARGET_DIR", t.0.join("fresh-target"))
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stem = format!(
        "razinux-{}-x86_64-unknown-linux-gnu",
        env!("CARGO_PKG_VERSION")
    );
    let archive = out.join(format!("{stem}.tar.gz"));
    assert!(archive.is_file());
    let extract = t.0.join("extract");
    fs::create_dir(&extract).unwrap();
    assert!(
        Command::new("tar")
            .args(["-xzf"])
            .arg(archive)
            .arg("-C")
            .arg(&extract)
            .status()
            .unwrap()
            .success()
    );
    let payload = extract.join(stem);
    assert_eq!(
        fs::read(payload.join("lib/razinux/librazinux_audio.so")).unwrap(),
        fs::read(t.0.join("fresh-target/x86_64-unknown-linux-gnu/release/librazinux_audio.so"))
            .unwrap(),
    );
    let run = Command::new(payload.join("bin/razinux-gui"))
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(run.stdout).unwrap(), "fresh-build\n");
}
