//! Actual temporary Git tags; no remote or GitHub mutation.
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn git(root: &Path, args: &[&str]) {
    let result = Command::new("git")
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "tag.gpgsign=false",
        ])
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
#[test]
fn publication_digest_requires_one_valid_annotation_at_the_exact_source_commit() {
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/accepted-release-digest.py");
    let digest = "12".repeat(32);
    for mode in [
        "valid",
        "lightweight",
        "missing",
        "duplicate",
        "malformed",
        "wrong-head",
        "no-tag",
    ] {
        let root =
            std::env::temp_dir().join(format!("rz-accepted-tag-{}-{mode}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let _cleanup = Temp(root.clone());
        git(&root, &["init", "--quiet", "--initial-branch=main"]);
        git(&root, &["config", "user.name", "Release fixture"]);
        git(&root, &["config", "user.email", "fixture@example.invalid"]);
        git(
            &root,
            &["commit", "--allow-empty", "--quiet", "-m", "source fixture"],
        );
        let annotation = match mode {
            "missing" => "Accepted release fixture".into(),
            "duplicate" => {
                format!("Razinux-Candidate-SHA256: {digest}\nRazinux-Candidate-SHA256: {digest}")
            }
            "malformed" => "Razinux-Candidate-SHA256: not-a-digest".into(),
            _ => format!("Accepted fixture\n\nRazinux-Candidate-SHA256: {digest}"),
        };
        match mode {
            "no-tag" => {}
            "lightweight" => git(&root, &["tag", "v0.1.0-alpha.8"]),
            _ => git(&root, &["tag", "-a", "v0.1.0-alpha.8", "-m", &annotation]),
        }
        if mode == "wrong-head" {
            git(
                &root,
                &["commit", "--allow-empty", "--quiet", "-m", "another source"],
            );
        }
        let result = Command::new("python3")
            .arg(&script)
            .arg("v0.1.0-alpha.8")
            .current_dir(&root)
            .output()
            .unwrap();
        assert_eq!(
            result.status.success(),
            mode == "valid",
            "{mode}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        if mode == "valid" {
            assert_eq!(
                String::from_utf8(result.stdout).unwrap(),
                format!("{digest}\n")
            );
        } else {
            assert!(result.stdout.is_empty());
        }
    }
}

#[test]
fn accepted_release_pipeline_keeps_invalid_candidates_from_publication() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/fixtures/accepted-release-pipeline.py");
    let result = Command::new("python3")
        .args(["-I"])
        .arg(script)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
