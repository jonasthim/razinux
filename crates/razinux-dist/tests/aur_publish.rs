//! Stable publication policy and SSH handling against inert local tools only.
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
fn aur_requires_a_published_accepted_stable_release_and_uses_verified_nonforce_ssh() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/publish-aur.sh");
    for mode in [
        "stable",
        "prerelease",
        "unaccepted",
        "existing-release-prerelease",
        "receipt-mismatch",
    ] {
        let t = Temp(
            std::env::temp_dir().join(format!("rz-aur-publisher-{}-{mode}", std::process::id())),
        );
        fs::create_dir(&t.0).unwrap();
        let assets = t.0.join("assets");
        fs::create_dir(&assets).unwrap();
        let tools = t.0.join("tools");
        fs::create_dir(&tools).unwrap();
        let version = if mode == "prerelease" {
            "1.0.0-alpha.1"
        } else {
            "1.0.0"
        };
        fs::write(assets.join("release.json"), serde_json::to_vec(&serde_json::json!({"version":version,"revision":"a".repeat(40),"full_synapse_compatibility":mode!="unaccepted","hardware_settings_writes":true,"target":"x86_64-unknown-linux-gnu"})).unwrap()).unwrap();
        let recipe = t.0.join("recipe");
        fs::create_dir(&recipe).unwrap();
        for file in ["PKGBUILD", ".SRCINFO", "razinux.install"] {
            fs::write(recipe.join(file), "verified fixture\n").unwrap();
        }
        assert!(
            Command::new("tar")
                .args(["-czf"])
                .arg(assets.join(format!("razinux-bin-{version}-aur.tar.gz")))
                .arg("-C")
                .arg(&recipe)
                .args(["PKGBUILD", ".SRCINFO", "razinux.install"])
                .status()
                .unwrap()
                .success()
        );
        let hash = Command::new("sha256sum")
            .arg(assets.join(format!("razinux-bin-{version}-aur.tar.gz")))
            .output()
            .unwrap();
        let digest = String::from_utf8(hash.stdout)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .to_string();
        let receipt = t.0.join("receipt.json");
        fs::write(&receipt, serde_json::to_vec(&serde_json::json!({"version":version,"archive_sha256":if mode=="receipt-mismatch" {"0".repeat(64)} else {digest},"schema":1})).unwrap()).unwrap();
        let sums = Command::new("bash")
            .args(["-c", "sha256sum release.json *.tar.gz"])
            .current_dir(&assets)
            .output()
            .unwrap();
        assert!(sums.status.success());
        fs::write(assets.join("SHA256SUMS"), sums.stdout).unwrap();
        for (name, body) in [
            (
                "gh",
                "#!/usr/bin/env python3\nimport json,os,sys\nif sys.argv[1]=='api': print('a'*40)\nelse: print(json.dumps({'isDraft':False,'isPrerelease':os.environ['FIXTURE_MODE']=='existing-release-prerelease','tagName':'v1.0.0'}))\n",
            ),
            (
                "makepkg",
                "#!/bin/sh\n[ \"${VALIDATION_PHASE:-}\" = yes ] || exit 77\n[ -z \"${AUR_SSH_PRIVATE_KEY:-}\" ] || exit 78\ncat .SRCINFO\n",
            ),
            (
                "git",
                "#!/usr/bin/env python3\nimport json,os,pathlib,shlex,sys\na=sys.argv[1:];r=pathlib.Path(os.environ['FIXTURE_ROOT'])\nwith (r/'git-calls').open('a') as f:f.write(json.dumps(a)+'\\n')\nassert not any('force' in x for x in a)\ns=shlex.split(os.environ['GIT_SSH_COMMAND']);assert 'StrictHostKeyChecking=yes' in s and 'IdentitiesOnly=yes' in s\nk=pathlib.Path(s[s.index('-i')+1]);assert k.stat().st_mode & 0o777==0o600\nassert k.read_text().strip()=='dummy-test-key'\nassert 'AUR_SSH_PRIVATE_KEY' not in os.environ\nif 'clone' in a:pathlib.Path(a[-1]).mkdir()\nif 'diff' in a:sys.exit(1)\n",
            ),
        ] {
            let p = tools.join(name);
            fs::write(&p, body).unwrap();
            fs::set_permissions(p, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let mut path = vec![tools];
        path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        // A separate process without AUR credentials executes metadata tooling.
        if mode == "stable" {
            let validator = script.with_file_name("validate-aur-recipe.sh");
            let validated = Command::new("bash")
                .arg(&validator)
                .arg(&assets)
                .arg(&receipt)
                .env("PATH", std::env::join_paths(&path).unwrap())
                .env_remove("AUR_SSH_PRIVATE_KEY")
                .env_remove("AUR_KNOWN_HOSTS")
                .env_remove("SSH_AUTH_SOCK")
                .env("VALIDATION_PHASE", "yes")
                .output()
                .unwrap();
            assert!(
                validated.status.success(),
                "{}",
                String::from_utf8_lossy(&validated.stderr)
            );
            let refused = Command::new("bash")
                .arg(&validator)
                .arg(&assets)
                .arg(&receipt)
                .env("AUR_SSH_PRIVATE_KEY", "dummy-test-key")
                .output()
                .unwrap();
            assert!(!refused.status.success());
        }
        let out = Command::new("bash")
            .arg(&script)
            .arg(&assets)
            .arg(&receipt)
            .env("PATH", std::env::join_paths(path).unwrap())
            .env("GH_REPO", "fixture/fixture")
            .env("FIXTURE_ROOT", &t.0)
            .env("FIXTURE_MODE", mode)
            .env("AUR_USERNAME", "fixture")
            .env("AUR_SSH_PRIVATE_KEY", "dummy-test-key")
            .env("AUR_KNOWN_HOSTS", "dummy-test-host-key")
            .output()
            .unwrap();
        assert_eq!(
            out.status.success(),
            mode == "stable",
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let calls = fs::read_to_string(t.0.join("git-calls")).unwrap_or_default();
        if mode == "stable" {
            assert!(calls.contains("ssh://aur@aur.archlinux.org/razinux-bin.git"));
            assert!(calls.contains("HEAD:master"));
        } else {
            assert!(calls.is_empty(), "unaccepted release touched AUR transport");
        }
        assert!(!String::from_utf8_lossy(&out.stdout).contains("dummy-test-key"));
    }
}
