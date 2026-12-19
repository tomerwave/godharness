mod common;

use common::{TempRepo, godharness};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("run git: {error}"));
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn context(root: &Path, args: &[&str]) -> Output {
    godharness()
        .current_dir(root)
        .arg("context")
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("run context: {error}"))
}

fn repository(test: &str) -> TempRepo {
    let repo = TempRepo::new("context base", test);
    let root = &repo.path;
    git(root, &["init", "-b", "main"]);
    fs::create_dir_all(root.join("docs/godharness")).unwrap_or_else(|e| panic!("{e}"));
    for (name, pattern) in [
        ("original", "original file.rs"),
        ("renamed", "changed file.rs"),
        ("removed", "gone.rs"),
        ("unrelated", "upstream.rs"),
        ("extra", "extras/**"),
        ("local", "local.rs"),
        ("unicode", "-café.rs"),
    ] {
        let file = root.join(format!("docs/godharness/{name}.md"));
        let standard = format!(
            "---\nid: {name}\ntitle: {name}\nkeywords: []\npaths: [\"{pattern}\"]\nmust-read: false\nsupersedes: []\nrelates-to: []\n---\n\n## Rule\n\nReview {name}.\n"
        );
        fs::write(file, standard).unwrap_or_else(|e| panic!("{e}"));
    }
    for file in ["original file.rs", "gone.rs", "local.rs"] {
        fs::write(root.join(file), file).unwrap_or_else(|e| panic!("{e}"));
    }
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "initial"]);
    repo
}

fn create_divergent_history(root: &Path) {
    git(root, &["branch", "topic"]);
    fs::write(root.join("upstream.rs"), "upstream").unwrap_or_else(|e| panic!("{e}"));
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "upstream only"]);
    git(root, &["switch", "topic"]);
    git(root, &["mv", "original file.rs", "changed file.rs"]);
    git(root, &["rm", "gone.rs"]);
    fs::write(root.join("-café.rs"), "unicode").unwrap_or_else(|e| panic!("{e}"));
    git(root, &["add", "--", "-café.rs"]);
    git(root, &["commit", "-m", "review me"]);
    fs::write(root.join("local.rs"), "dirty").unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn includes_both_rename_paths_and_deleted_paths_from_the_merge_base() {
    let repo = repository("paths");
    let root = &repo.path;
    create_divergent_history(root);
    let output = context(
        &root.join("docs"),
        &[
            "--base",
            "main",
            "--paths",
            "extras/file",
            "--prompt",
            "naming",
        ],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let expected = context(
        root,
        &[
            "--paths",
            "original file.rs",
            "changed file.rs",
            "gone.rs",
            "extras/file",
            "--paths=-café.rs",
            "--prompt",
            "naming",
        ],
    );
    assert!(expected.status.success());
    assert_eq!(output.stdout, expected.stdout);
    let json = String::from_utf8_lossy(&output.stdout);
    for name in [
        "original", "renamed", "removed", "extra", "naming", "unicode",
    ] {
        assert!(json.contains(&format!("\"id\":\"{name}\"")));
    }
}

#[test]
fn empty_diff_preserves_unconditional_context() {
    let repo = repository("empty");
    let result = context(&repo.path, &["--base", "HEAD"]);
    assert!(result.status.success());
    assert_eq!(result.stdout, context(&repo.path, &[]).stdout);
}

#[test]
fn invalid_git_inputs_do_not_look_like_an_empty_diff() {
    let repo = repository("errors");
    for arg in ["--base=no-such-base", "--base=--all", "--base=HEAD..main"] {
        let result = context(&repo.path, &[arg]);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("base"));
    }
    let outside = TempRepo::new("context-base", "outside");
    assert!(!context(&outside.path, &["--base", "HEAD"]).status.success());
    assert!(
        context(&outside.path, &["--paths", "src/file"])
            .status
            .success()
    );
}
