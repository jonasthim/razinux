//! Execute publication sequencing only against a local inert GitHub stand-in.
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn release_publication_never_replaces_assets_or_publishes_an_incomplete_draft() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/publish-release.sh");
    for mode in [
        "success",
        "existing",
        "create-failed-after-draft",
        "create-failed-no-draft",
        "create-failed-other-draft",
        "create-failed-wrong-tag",
        "create-failed-published",
        "create-failed-stable",
        "create-failed-nonempty-draft",
        "upload-failure",
        "extra-file",
        "missing-format",
        "unlisted-required",
        "different-successful-attempt",
        "wrong-accepted-digest",
        "missing-accepted-digest",
        "malformed-accepted-digest",
    ] {
        let root =
            std::env::temp_dir().join(format!("rz-release-assets-{}-{mode}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let _cleanup = Temp(root.clone());
        let tools = root.join("tools");
        fs::create_dir(&tools).unwrap();
        let gh = tools.join("gh");
        fs::write(&gh, r#"#!/usr/bin/env python3
import json, os, pathlib, sys
args = sys.argv[1:]
root = pathlib.Path(os.environ['FIXTURE_ROOT'])
mode = os.environ['FIXTURE_MODE']
draft = root / 'draft'
with (root/'calls').open('a') as log:
    log.write(json.dumps(args) + '\n')
assert '--clobber' not in args
if args[:2] == ['release', 'view']:
    if mode == 'existing':
        sys.exit(0)
    if not draft.exists():
        sys.exit(1)
    print(draft.read_text())
elif args[:2] == ['release', 'create']:
    assert '--draft' in args and '--prerelease' in args and '--verify-tag' in args
    if mode == 'create-failed-no-draft':
        sys.exit(1)
    name = args[args.index('--title') + 1]
    draft.write_text(json.dumps({
        'name': 'Another draft' if mode == 'create-failed-other-draft' else name,
        'tagName': 'wrong-tag' if mode == 'create-failed-wrong-tag' else args[2],
        'isDraft': mode != 'create-failed-published',
        'isPrerelease': mode != 'create-failed-stable',
        'assets': [{}] if mode == 'create-failed-nonempty-draft' else []
    }))
    if mode.startswith('create-failed'):
        sys.exit(1)
elif args[:2] == ['release', 'upload']:
    assert draft.exists()
    if mode == 'upload-failure':
        sys.exit(7)
    (root/'uploaded').touch()
elif args[:2] == ['release', 'edit']:
    assert (root/'uploaded').exists() and '--draft=false' in args
    title = args[args.index('--title') + 1] if '--title' in args else json.loads(draft.read_text())['name']
    assert title == f'Razinux {args[2]} — development preview'
else:
    sys.exit(99)
"#).unwrap();
        fs::set_permissions(gh, fs::Permissions::from_mode(0o700)).unwrap();
        let assets = root.join("assets");
        fs::create_dir(&assets).unwrap();
        let version = "0.1.0-alpha.7";
        let names = [
            format!("razinux-{version}-x86_64-unknown-linux-gnu.tar.gz"),
            format!("razinux_{version}_amd64.deb"),
            format!("razinux-{}-1-x86_64.pkg.tar.zst", version.replace('-', "")),
            format!("razinux-{version}-1.x86_64.rpm"),
            format!("Razinux-{version}-x86_64.AppImage"),
            format!("razinux-bin-{version}-aur.tar.gz"),
            format!("razinux-appimage-runtime-source-relink-{version}.tar.gz"),
            "RELEASE_NOTES.md".into(),
            "release.json".into(),
        ];
        for name in &names {
            fs::write(assets.join(name), b"release fixture").unwrap();
        }
        fs::write(
            assets.join("release.json"),
            format!("{{\"version\":\"{version}\",\"target\":\"x86_64-unknown-linux-gnu\",\"revision\":\"1111111111111111111111111111111111111111\"}}"),
        )
        .unwrap();
        if mode == "missing-format" {
            fs::remove_file(assets.join(format!("razinux-{version}-1.x86_64.rpm"))).unwrap();
        }
        let mut sums = String::new();
        for name in &names {
            if !assets.join(name).exists()
                || (mode == "unlisted-required" && name.ends_with(".rpm"))
            {
                continue;
            }
            let hash = Command::new("sha256sum")
                .arg(name)
                .current_dir(&assets)
                .output()
                .unwrap();
            assert!(hash.status.success());
            sums.push_str(&String::from_utf8(hash.stdout).unwrap());
        }
        fs::write(assets.join("SHA256SUMS"), sums).unwrap();
        let accepted = Command::new("sha256sum")
            .arg(assets.join("SHA256SUMS"))
            .output()
            .unwrap();
        assert!(accepted.status.success());
        let accepted = String::from_utf8(accepted.stdout)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .to_owned();
        if mode == "different-successful-attempt" {
            // Same version/revision and complete self-consistent set, different
            // artifact bytes from a later successful CI attempt.
            fs::write(assets.join(&names[0]), b"different successful attempt").unwrap();
            let mut revised = String::new();
            for name in &names {
                let hash = Command::new("sha256sum")
                    .arg(name)
                    .current_dir(&assets)
                    .output()
                    .unwrap();
                assert!(hash.status.success());
                revised.push_str(&String::from_utf8(hash.stdout).unwrap());
            }
            fs::write(assets.join("SHA256SUMS"), revised).unwrap();
            assert!(
                Command::new("python3")
                    .arg(script.with_file_name("validate-release-assets.py"))
                    .arg(&assets)
                    .arg("v0.1.0-alpha.7")
                    .output()
                    .unwrap()
                    .status
                    .success()
            );
        }
        if mode == "extra-file" {
            fs::write(assets.join("unlisted-data.txt"), "not an accepted asset").unwrap();
        }
        fs::write(
            root.join("notes.md"),
            "# Authored preview\nPhysical controls remain unfinished.\n",
        )
        .unwrap();
        let mut path = vec![tools];
        path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        let mut publish = Command::new("bash");
        publish
            .arg(&script)
            .arg(&assets)
            .arg("v0.1.0-alpha.7")
            .arg(root.join("notes.md"));
        if mode != "missing-accepted-digest" {
            publish.arg(match mode {
                "wrong-accepted-digest" => "0".repeat(64),
                "malformed-accepted-digest" => "not-a-sha256".into(),
                _ => accepted,
            });
        }
        let out = publish
            .env("PATH", std::env::join_paths(path).unwrap())
            .env("FIXTURE_ROOT", &root)
            .env("FIXTURE_MODE", mode)
            .output()
            .unwrap();
        let calls = fs::read_to_string(root.join("calls")).unwrap_or_default();
        assert_eq!(
            out.status.success(),
            matches!(mode, "success" | "create-failed-after-draft"),
            "{mode}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(!calls.contains("--clobber"));
        if matches!(mode, "success" | "create-failed-after-draft") {
            assert!(calls.contains("\"edit\""));
        } else {
            assert!(!calls.contains("\"edit\""));
        }
        if matches!(
            mode,
            "different-successful-attempt"
                | "wrong-accepted-digest"
                | "missing-accepted-digest"
                | "malformed-accepted-digest"
        ) {
            assert!(
                calls.is_empty(),
                "unaccepted candidate reached GitHub: {calls}"
            );
        }
        if mode.starts_with("create-failed") && mode != "create-failed-after-draft" {
            assert!(!calls.contains("\"upload\""));
        }
        if mode == "existing" {
            assert!(!root.join("draft").exists());
        }
        fs::remove_dir_all(root).unwrap();
    }
}
