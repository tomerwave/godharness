mod common;

use common::{TempRepo, godharness};
use std::fs;
use std::process::Output;

fn doctor(repo: &TempRepo, tools: &[&str]) -> Output {
    let mut command = godharness();
    command.current_dir(&repo.path).arg("doctor");
    for tool in tools {
        command.args(["--require-adapter", tool]);
    }
    command
        .output()
        .unwrap_or_else(|error| panic!("run doctor: {error}"))
}

fn enable(repo: &TempRepo, tool: &str) {
    let result = godharness()
        .current_dir(&repo.path)
        .args(["adapters", "enable", tool])
        .output()
        .unwrap_or_else(|error| panic!("enable adapter: {error}"));
    assert!(result.status.success());
}

#[test]
fn requires_every_requested_adapter_even_if_hooks_remain() {
    let repo = TempRepo::new("doctor", "enabled");
    assert!(doctor(&repo, &[]).status.success());
    assert!(!doctor(&repo, &["codex"]).status.success());
    enable(&repo, "codex");
    let tools = ["codex", "claude-code"];
    assert!(!doctor(&repo, &tools).status.success());
    enable(&repo, "claude-code");
    assert!(doctor(&repo, &tools).status.success());
    let config = repo.path.join("godharness.yaml");
    let contents = fs::read_to_string(&config).unwrap();
    fs::write(config, contents.replace("codex: true", "codex: false")).unwrap();
    assert!(!doctor(&repo, &tools).status.success());
    assert!(doctor(&repo, &["claude-code"]).status.success());
}

#[test]
fn accepts_and_preserves_pinned_bunx_hooks() {
    let repo = TempRepo::new("doctor", "hooks");
    enable(&repo, "codex");
    let path = repo.path.join(".codex/hooks.json");
    let hooks = fs::read_to_string(&path).unwrap().replace(
        "godharness adapter-hook",
        "bunx @godharness/cli@0.1.11 adapter-hook",
    );
    fs::write(&path, &hooks).unwrap();
    assert!(doctor(&repo, &["codex"]).status.success());
    enable(&repo, "codex");
    assert_eq!(fs::read_to_string(path).unwrap(), hooks);
}

#[test]
fn detects_missing_or_misdirected_events() {
    let repo = TempRepo::new("doctor", "events");
    enable(&repo, "codex");
    let path = repo.path.join(".codex/hooks.json");
    let hooks = fs::read_to_string(&path).unwrap();
    for event in ["SessionStart", "UserPromptSubmit"] {
        fs::write(&path, hooks.replace(event, "OtherEvent")).unwrap();
        let result = doctor(&repo, &["codex"]);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains(event));
    }
    fs::write(&path, hooks.replace("codex", "claude-code")).unwrap();
    assert!(!doctor(&repo, &["codex"]).status.success());
    fs::remove_file(path).unwrap();
    assert!(!doctor(&repo, &["codex"]).status.success());
}
