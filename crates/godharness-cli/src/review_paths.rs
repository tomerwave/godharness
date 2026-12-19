use std::path::{Path, PathBuf};
use std::process::Command;

fn git(directory: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .current_dir(directory)
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_ALLOW_PROTOCOL", "")
        .args(args)
        .output()
        .map_err(|error| format!("cannot run git {}: {error}", args[0]))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git {} failed: {}", args[0], detail.trim()));
    }
    String::from_utf8(output.stdout)
        .map_err(|_| format!("git {} returned a non-UTF-8 path", args[0]))
}

pub fn extend_from_base(
    directory: &Path,
    base: &str,
    paths: &mut Vec<String>,
) -> Result<PathBuf, String> {
    if base.is_empty() || base.starts_with('-') {
        return Err("expected a commit or ref for --base".to_string());
    }
    let root = git(directory, &["rev-parse", "--show-toplevel"])?;
    let root = PathBuf::from(root.strip_suffix('\n').unwrap_or(&root));
    let commit = git(
        &root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{base}^{{commit}}"),
        ],
    )
    .map_err(|error| format!("cannot resolve --base {base:?}: {error}"))?;
    let changed = git(
        &root,
        &[
            "diff",
            "--merge-base",
            "--name-only",
            "-z",
            "--no-renames",
            "--no-relative",
            "--no-ext-diff",
            "--no-textconv",
            "--ignore-submodules=dirty",
            commit.trim(),
            "HEAD",
            "--",
        ],
    )?;
    paths.extend(changed.split_terminator('\0').map(String::from));
    Ok(root)
}
