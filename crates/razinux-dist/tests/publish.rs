//! Execute the real workflow download step with a simulated concurrent CI rerun.
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn publisher_uses_the_attempt_from_the_success_snapshot() {
    let temp =
        Temp(std::env::temp_dir().join(format!("razinux-publish-race-{}", std::process::id())));
    fs::create_dir(&temp.0).unwrap();
    let tools = temp.0.join("tools");
    fs::create_dir(&tools).unwrap();
    let gh = r#"#!/usr/bin/env python3
import hashlib,json,os,pathlib,sys
args=sys.argv[1:]
if args[:2]==['run','list']:
    fields=args[args.index('--json')+1].split(',')
    print('42\t1' if 'attempt' in fields else '42')
elif args[0]=='api':
    print('2') # A rerun has started after the successful list response.
elif args[:2]==['run','download']:
    if args[args.index('--name')+1]!='razinux-linux-x86_64-1':
        print('attempt was never verified successful',file=sys.stderr);sys.exit(55)
    root=pathlib.Path(args[args.index('--dir')+1]);root.mkdir()
    version=os.environ['FIXTURE_VERSION']
    source='razinux-appimage-runtime-source-relink-'+version+'.tar.gz'
    body=json.dumps({'revision':'a'*40,'version':os.environ['FIXTURE_VERSION'],'full_synapse_compatibility':False,'gui_backend':'native-interface-inventory','demo_backend_available':True,'hardware_settings_writes':False,'target':'x86_64-unknown-linux-gnu','appimage':{'offline_build':True,'source_relink_artifact':source,'source_relink_sha256':hashlib.sha256(b'source fixture').hexdigest(),'changed_fuse_relink_proof':{'runtime_source_unchanged':True,'all_link_inputs_private':True}}}).encode()
    (root/'release.json').write_bytes(body)
    (root/source).write_bytes(b'source fixture')
    (root/('Razinux-'+os.environ['FIXTURE_VERSION']+'-x86_64.AppImage')).write_bytes(b'image fixture')
    for name in ['razinux-'+version+'-x86_64-unknown-linux-gnu.tar.gz', 'razinux_'+version+'_amd64.deb', 'razinux-'+version.replace('-', '')+'-1-x86_64.pkg.tar.zst', 'razinux-'+version+'-1.x86_64.rpm', 'razinux-bin-'+version+'-aur.tar.gz', 'RELEASE_NOTES.md']:
        (root/name).write_bytes(b'package fixture')
    (root/'SHA256SUMS').write_text(''.join(hashlib.sha256(p.read_bytes()).hexdigest()+'  '+p.name+'\n' for p in sorted(root.iterdir())))
else:
    sys.exit(99)
"#;
    fs::write(tools.join("gh"), gh).unwrap();
    fs::set_permissions(tools.join("gh"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(
        tools.join("git"),
        format!("#!/bin/sh\necho {}\n", "a".repeat(40)),
    )
    .unwrap();
    fs::set_permissions(tools.join("git"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(
        temp.0.join("Cargo.toml"),
        format!(
            "[workspace.package]\nversion='{}'\n",
            env!("CARGO_PKG_VERSION")
        ),
    )
    .unwrap();
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::create_dir(temp.0.join("scripts")).unwrap();
    fs::copy(
        project.join("scripts/validate-release-assets.py"),
        temp.0.join("scripts/validate-release-assets.py"),
    )
    .unwrap();
    let workflow = fs::read_to_string(project.join(".github/workflows/release.yml")).unwrap();
    let (_, download_step) = workflow
        .split_once("      - name: Download successful main CI artifacts for this exact commit\n")
        .expect("release workflow must download the accepted CI attempt");
    let (_, run_block) = download_step
        .split_once("        run: |\n")
        .expect("the download step must contain a shell script");
    let script = run_block
        .lines()
        .map_while(|line| line.strip_prefix("          "))
        .collect::<Vec<_>>()
        .join("\n");
    let mut path = vec![tools];
    path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
    let result = Command::new("bash")
        .arg("-c")
        .arg(script)
        .env("PATH", std::env::join_paths(path).unwrap())
        .env("GH_REPO", "fixture/fixture")
        .env("RELEASE_TAG", format!("v{}", env!("CARGO_PKG_VERSION")))
        .env("FIXTURE_VERSION", env!("CARGO_PKG_VERSION"))
        .current_dir(&temp.0)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(temp.0.join("artifacts/release.json").is_file());
}
