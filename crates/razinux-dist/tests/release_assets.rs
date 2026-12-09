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
        fs::write(&gh, "#!/usr/bin/env python3\nimport json,os,pathlib,sys\na=sys.argv[1:]\nr=pathlib.Path(os.environ['FIXTURE_ROOT'])\nwith (r/'calls').open('a') as f: f.write(json.dumps(a)+'\\n')\nassert '--clobber' not in a\nif a[:2]==['release','view']: sys.exit(0 if os.environ['FIXTURE_MODE']=='existing' else 1)\nif a[:2]==['release','create']:\n assert '--draft' in a and '--prerelease' in a and '--verify-tag' in a\n (r/'draft').touch()\nelif a[:2]==['release','upload']:\n assert (r/'draft').exists()\n if os.environ['FIXTURE_MODE']=='upload-failure': sys.exit(7)\n (r/'uploaded').touch()\nelif a[:2]==['release','edit']:\n assert (r/'uploaded').exists() and '--draft=false' in a\nelse: sys.exit(99)\n").unwrap();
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
            mode == "success",
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(!calls.contains("--clobber"));
        if mode == "success" {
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
        if mode == "existing" {
            assert!(!root.join("draft").exists());
        }
        fs::remove_dir_all(root).unwrap();
    }
}
