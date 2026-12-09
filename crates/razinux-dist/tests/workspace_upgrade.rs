use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};
#[test]
fn unsupported_upgrade_requires_exact_schema_failure_and_unchanged_data() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/workspace-upgrade-state.py");
    let code = r#"
import copy,importlib.util,sys,tempfile,sqlite3,pathlib,hashlib
assert sys.dont_write_bytecode, 'Test must not generate files in the release checkout'
s=importlib.util.spec_from_file_location('policy',sys.argv[1]);p=importlib.util.module_from_spec(s);s.loader.exec_module(p)
saved={'schema':2,'generation':4,'document_sha256':'a'*64,'database_sha256':'b'*64}
error='Session service: Unsupported workspace schema 2; the file was preserved\n'
status={'returncode':1,'stdout':'','stderr':'Session service: No such file or directory (os error 2)\n'}
p.verify_unsupported(saved,saved,1,error,2,stdout='',status=status)
same_intent=copy.copy(saved);same_intent['database_sha256']='c'*64
p.verify_supported(saved,same_intent)
changed_intent=copy.copy(saved);changed_intent['generation']=5
try:p.verify_supported(saved,changed_intent)
except ValueError:pass
else:raise AssertionError('Changed intent passed normal upgrade acceptance')
cases=[]
for key in saved:
 current=copy.copy(saved);current[key]=0;cases.append((saved,current,1,error,2))
cases.extend([(saved,saved,0,error,2),(saved,saved,1,'other failure',2),(saved,saved,1,error,3)])
for args in cases:
 try:p.verify_unsupported(*args,stdout='',status=status)
 except ValueError:pass
 else:raise AssertionError('Invalid upgrade proof accepted: '+repr(args))
bad=[]
for service_code,service_out,service_err,query in [
 (1,'',error+'cleanup failed\n',status),(-9,'',error,status),(1,'unexpected output',error,status),
 (1,'',error,dict(status,returncode=-9)),(1,'',error,dict(status,returncode=0)),
 (1,'',error,dict(status,stderr='Session service: Permission denied (os error 13)\n')),
 (1,'',error,dict(status,stderr=status['stderr']+'cleanup failed\n')),
 (1,'',error,dict(status,stdout='Workspace: connected\n'))]:
 try:p.verify_unsupported(saved,saved,service_code,service_err,2,stdout=service_out,status=query)
 except ValueError:bad.append(False)
 else:bad.append(True)
assert not any(bad), 'Unrelated service/status failures accepted: '+repr(bad)
with tempfile.TemporaryDirectory() as directory:
 path=pathlib.Path(directory)/'workspace.sqlite3'
 with sqlite3.connect(path) as db:
  db.execute('CREATE TABLE workspace_snapshot(singleton INTEGER,generation INTEGER,document TEXT)')
  db.execute('PRAGMA user_version=2')
 try:p.snapshot(path)
 except LookupError:pass
 else:raise AssertionError('Not-yet-seeded workspace was accepted')
 with sqlite3.connect(path) as db:db.execute("INSERT INTO workspace_snapshot VALUES(1,4,'saved')")
 record=p.snapshot(path)
 assert record['schema']==2 and record['generation']==4
 assert record['document_sha256']==hashlib.sha256(b'saved').hexdigest()
 assert record['database_sha256']==hashlib.sha256(path.read_bytes()).hexdigest()
"#;
    let out = Command::new("python3")
        .args(["-I", "-B", "-c", code])
        .arg(path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
#[test]
fn upgraded_rpm_checks_fresh_persistence_after_an_unsupported_workspace() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/validate-upgraded-workspace.sh");
    let text = fs::read_to_string(source).unwrap();
    let root = std::env::temp_dir().join(format!(
        "razinux-upgrade-checkpoints-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("bin")).unwrap();
    for (name, body) in [
        (
            "runuser",
            "test \"$1\" = -u; test \"$2\" = qa; test \"$3\" = --; shift 3; exec \"$@\"",
        ),
        ("xvfb-run", "test \"$1\" = -a; shift; exec \"$@\""),
        (
            "python3",
            "printf '%s|%s|%s\\n' \"$XDG_STATE_HOME\" \"$2\" \"$3\" >> \"$FIXTURE_LOG\"",
        ),
    ] {
        let path = root.join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let helper = root.join("check.sh");
    fs::write(
        &helper,
        text.replace(
            "/usr/sbin/runuser",
            root.join("bin/runuser").to_str().unwrap(),
        ),
    )
    .unwrap();
    for policy in ["", "2"] {
        let log = root.join("calls");
        let _ = fs::remove_file(&log);
        let old = root.join("old-state");
        let fresh = root.join("fresh-state");
        let old_receipt = root.join("old.json");
        let fresh_receipt = root.join("fresh.json");
        let output = Command::new("bash")
            .arg(&helper)
            .arg(root.join("validator.py"))
            .arg(&old_receipt)
            .arg(policy)
            .arg(&fresh)
            .arg(&fresh_receipt)
            .env("XDG_STATE_HOME", &old)
            .env("FIXTURE_LOG", &log)
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    root.join("bin").display(),
                    std::env::var("PATH").unwrap()
                ),
            )
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let expected = if policy.is_empty() {
            format!("{}|after|{}\n", old.display(), old_receipt.display())
        } else {
            format!(
                "{}|unsupported|{}\n{}|before|{}\n{}|after|{}\n",
                old.display(),
                old_receipt.display(),
                fresh.display(),
                fresh_receipt.display(),
                fresh.display(),
                fresh_receipt.display()
            )
        };
        assert_eq!(fs::read_to_string(log).unwrap(), expected);
    }
    fs::remove_dir_all(root).unwrap();
}
