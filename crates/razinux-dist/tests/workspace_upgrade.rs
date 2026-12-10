use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};
#[test]
fn unsupported_upgrade_requires_exact_schema_failure_and_unchanged_data() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/workspace-upgrade-state.py");
    let code = r#"
import copy,importlib.util,sys,tempfile,sqlite3,pathlib,hashlib
assert sys.dont_write_bytecode, 'Test must not generate files in the release checkout'
s=importlib.util.spec_from_file_location('policy',sys.argv[1]);p=importlib.util.module_from_spec(s);s.loader.exec_module(p)
for old_schema in [2,3,4]:
 saved={'schema':old_schema,'generation':4,'document_sha256':'a'*64,'database_sha256':'b'*64}
 error=f'Session service: Unsupported workspace schema {old_schema}; the file was preserved\n'
 status={'returncode':1,'stdout':'','stderr':'Session service: No such file or directory (os error 2)\n'}
 p.verify_unsupported(saved,saved,1,error,old_schema,stdout='',status=status)
 same_intent=copy.copy(saved);same_intent['database_sha256']='c'*64
 p.verify_supported(saved,same_intent)
 changed_intent=copy.copy(saved);changed_intent['generation']=5
 try:p.verify_supported(saved,changed_intent)
 except ValueError:pass
 else:raise AssertionError('Changed intent passed normal upgrade acceptance')
 cases=[]
 for key in saved:
  current=copy.copy(saved);current[key]=0;cases.append((saved,current,1,error,old_schema))
 cases.extend([(saved,saved,0,error,old_schema),(saved,saved,1,'other failure',old_schema),(saved,saved,1,error,old_schema+1)])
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
  try:p.verify_unsupported(saved,saved,service_code,service_err,old_schema,stdout=service_out,status=query)
  except ValueError:bad.append(False)
  else:bad.append(True)
 assert not any(bad), 'Unrelated service/status failures accepted: '+repr(bad)
 with tempfile.TemporaryDirectory() as directory:
  path=pathlib.Path(directory)/'workspace.sqlite3'
  with sqlite3.connect(path) as db:
   db.execute('CREATE TABLE workspace_snapshot(singleton INTEGER,generation INTEGER,document TEXT)')
   db.execute('PRAGMA user_version='+str(old_schema))
  try:p.snapshot(path)
  except LookupError:pass
  else:raise AssertionError('Not-yet-seeded workspace was accepted')
  with sqlite3.connect(path) as db:db.execute("INSERT INTO workspace_snapshot VALUES(1,4,'saved')")
  record=p.snapshot(path)
  assert record['schema']==old_schema and record['generation']==4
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
            "if test \"$1\" = -I; then exit 0; fi; printf '%s|%s|%s\\n' \"$XDG_STATE_HOME\" \"$2\" \"$3\" >> \"$FIXTURE_LOG\"",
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
    for policy in ["", "2", "3", "4"] {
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
            .arg("5")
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

#[test]
fn upgraded_rpm_rejects_a_consistently_wrong_fresh_schema() {
    let scripts = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
    let code = r#"
import json,os,pathlib,subprocess,sys,tempfile
scripts=pathlib.Path(sys.argv[1])
with tempfile.TemporaryDirectory() as directory:
 root=pathlib.Path(directory); bin=root/'bin';bin.mkdir()
 (bin/'runuser').write_text('#!/bin/sh\nset -eu\ntest "$1" = -u; test "$2" = qa; test "$3" = --; shift 3; exec "$@"\n')
 (bin/'xvfb-run').write_text('#!/bin/sh\nset -eu\ntest "$1" = -a; shift; exec "$@"\n')
 for p in bin.iterdir():p.chmod(0o755)
 # Only replace privilege/display infrastructure. The real Python validator
 # boundary creates actual private SQLite and receipt files; no host package,
 # user, display or device is accessed.
 validator=root/'validator.py'
 validator.write_text('''import hashlib,json,os,pathlib,sqlite3,sys
mode,receipt=sys.argv[1],pathlib.Path(sys.argv[2])
if mode=='before':
 p=pathlib.Path(os.environ['XDG_STATE_HOME'])/'razinux/workspace.sqlite3';p.parent.mkdir(parents=True)
 with sqlite3.connect(p) as db:
  db.execute('CREATE TABLE workspace_snapshot(singleton INTEGER,generation INTEGER,document TEXT)')
  db.execute('PRAGMA user_version='+os.environ['FIXTURE_SCHEMA'])
  db.execute("INSERT INTO workspace_snapshot VALUES(1,1,'intent')")
 receipt.write_text(json.dumps({'schema':int(os.environ['FIXTURE_SCHEMA']),'generation':1,'document_sha256':hashlib.sha256(b'intent').hexdigest(),'database_sha256':hashlib.sha256(p.read_bytes()).hexdigest()}))
''')
 helper=root/'check.sh'
 helper.write_text((scripts/'validate-upgraded-workspace.sh').read_text().replace('/usr/sbin/runuser',str(bin/'runuser')))
 # Keep the actual checkpoint policy next to the relocated shell helper.
 for name in ['workspace-checkpoint.py','workspace-upgrade-state.py']:
  if (scripts/name).exists():(root/name).write_bytes((scripts/name).read_bytes())
 for schema in [2,3,4,5,6]:
  state=root/('fresh-'+str(schema));receipt=root/('fresh-'+str(schema)+'.json')
  env=dict(os.environ,PATH=str(bin)+':'+os.environ['PATH'],XDG_STATE_HOME=str(root/'old'),FIXTURE_SCHEMA=str(schema))
  result=subprocess.run(['bash',str(helper),str(validator),str(root/'old.json'),'2',str(state),str(receipt),'5'],env=env,capture_output=True,text=True)
  assert result.returncode==0 if schema==5 else result.returncode!=0, (schema,result.stdout,result.stderr)
  if schema==5:
   checkpoint=json.loads(pathlib.Path(str(receipt)+'.post-reopen.json').read_text())
   assert checkpoint['schema']==5 and checkpoint['generation']==1
   assert '"schema": 5' in result.stdout
"#;
    let out = Command::new("python3")
        .args(["-I", "-B", "-c", code])
        .arg(scripts)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn removal_checkpoint_rejects_missing_truncated_or_changed_workspace_files() {
    let helper =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/workspace-checkpoint.py");
    let code = r#"
import json,pathlib,sqlite3,subprocess,sys,tempfile
helper=pathlib.Path(sys.argv[1])
def command(*args):return subprocess.run([sys.executable,'-I','-B',str(helper),*map(str,args)],capture_output=True,text=True)
with tempfile.TemporaryDirectory() as directory:
 root=pathlib.Path(directory)
 for schema in [2,3,4,5]:
  dbpath=root/('workspace-'+str(schema)+'.sqlite3');receipt=root/('saved-'+str(schema)+'.json')
  with sqlite3.connect(dbpath) as db:
   db.execute('CREATE TABLE workspace_snapshot(singleton INTEGER,generation INTEGER,document TEXT)')
   db.execute('PRAGMA user_version='+str(schema));db.execute("INSERT INTO workspace_snapshot VALUES(1,1,'intent')")
  original=dbpath.read_bytes()
  accepted=command('create',dbpath,receipt,schema);assert accepted.returncode==0,accepted.stderr
  assert json.loads(receipt.read_text())['schema']==schema
  assert command('preserved',dbpath,receipt).returncode==0
  # Adding bytes retains the readable intent but must fail removal byte identity.
  dbpath.write_bytes(original+b'changed')
  assert command('preserved',dbpath,receipt).returncode!=0
  dbpath.write_bytes(original[:100])
  assert command('preserved',dbpath,receipt).returncode!=0
  dbpath.unlink();assert command('preserved',dbpath,receipt).returncode!=0
  dbpath.write_bytes(original);assert command('preserved',dbpath,receipt).returncode==0
  wrong=root/('wrong-'+str(schema)+'.json')
  assert command('create',dbpath,wrong,6).returncode!=0 and not wrong.exists()
"#;
    let out = Command::new("python3")
        .args(["-I", "-B", "-c", code])
        .arg(helper)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn rpm_removal_gate_checks_old_and_fresh_database_bytes() {
    let scripts = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
    let code = r#"
import importlib.util,json,os,pathlib,sqlite3,subprocess,sys,tempfile
scripts=pathlib.Path(sys.argv[1]).resolve()
s=importlib.util.spec_from_file_location('policy',scripts/'workspace-upgrade-state.py');p=importlib.util.module_from_spec(s);s.loader.exec_module(p)
# Execute the production post-dnf stage only. Package operations are not run;
# absolute paths and the privilege launcher are relocated to private fixtures.
body=(scripts/'validate-rpm-upgrade-container.sh').read_text().split('    dnf -y remove razinux\n',1)[1].rsplit("\n'",1)[0]
with tempfile.TemporaryDirectory() as directory:
 root=pathlib.Path(directory);upgrade=root/'upgrade';(upgrade/'data').mkdir(parents=True)
 (upgrade/'data/keep').write_text('preserve private workspace\n')
 launcher=root/'runuser';launcher.write_text('#!/bin/sh\nset -eu\ntest "$1" = -u; test "$2" = qa; test "$3" = --; shift 3; exec "$@"\n');launcher.chmod(0o755)
 body=body.replace('/usr/sbin/runuser',str(launcher)).replace('/usr/',str(root/'usr')+'/').replace('/tmp/razinux-upgrade',str(upgrade)).replace('/validation/',str(scripts)+'/')
 old=upgrade/'state/razinux/workspace.sqlite3';fresh=upgrade/'fresh-state/razinux/workspace.sqlite3'
 for schema,policy in [(2,'2'),(3,'3'),(4,'4'),(5,'')]:
  for path,version in [(old,schema),(fresh,5)]:
   path.parent.mkdir(parents=True,exist_ok=True)
   if path.exists():path.unlink()
   with sqlite3.connect(path) as db:
    db.execute('CREATE TABLE workspace_snapshot(singleton INTEGER,generation INTEGER,document TEXT)')
    db.execute('PRAGMA user_version='+str(version));db.execute("INSERT INTO workspace_snapshot VALUES(1,1,'intent')")
  original=old.read_bytes();fresh_bytes=fresh.read_bytes()
  (upgrade/'saved.json').write_text(json.dumps(p.snapshot(old)))
  (upgrade/'saved.json.post-reopen.json').write_text(json.dumps(p.snapshot(old)))
  (upgrade/'fresh.json.post-reopen.json').write_text(json.dumps(p.snapshot(fresh)))
  env=dict(os.environ,RAZINUX_UNSUPPORTED_OLD_SCHEMA=policy,old_nevr='old',new_nevr='new')
  def run():return subprocess.run(['bash','-euo','pipefail','-c',body],env=env,capture_output=True,text=True)
  ok=run();assert ok.returncode==0,ok.stderr
  old.write_bytes(original+b'changed');assert run().returncode!=0,'Post-removal old file corruption passed the actual gate'
  old.write_bytes(original)
  fresh.unlink()
  if policy:assert run().returncode!=0,'Post-removal fresh file deletion passed the actual gate'
  else:assert run().returncode==0
  fresh.write_bytes(fresh_bytes+b'changed')
  if policy:assert run().returncode!=0,'Post-removal fresh file corruption passed the actual gate'
  fresh.write_bytes(fresh_bytes);assert run().returncode==0
"#;
    let out = Command::new("python3")
        .args(["-I", "-B", "-c", code])
        .arg(scripts)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
