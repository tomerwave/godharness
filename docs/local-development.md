# Local development

Godharness is a Rust workspace: `godharness-core` holds the config model and resolver,
`godharness-cli` builds the `godharness` binary. It requires Rust `1.97.1`, which
`rust-toolchain.toml` pins, so [rustup](https://rustup.rs/) installs the right one on first
build.

## The checks CI runs

Run these before opening a pull request. CI runs the same ones, and a failure here is a
failure there:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

CI pins both the Godlint action and the binary to version 0.15.0. To reproduce
the check locally, install that version and run `godlint check` from the repository root.

## Running the binary you just built

```bash
cargo run -p godharness-cli --bin godharness -- --version
cargo run -p godharness-cli --bin godharness -- check
cargo run -p godharness-cli --bin godharness -- doctor
cargo run -p godharness-cli --bin godharness -- context --prompt "add a new endpoint"
```

`check`, `doctor`, and `init` are human- and CI-facing; running them by hand is the normal
way to use them. `context` is different: it's the JSON contract agent adapters call on every
prompt or file edit.

## Reviewing a branch

Check out the review head. Choose the target ref that is available in your local
Git history. For a stacked branch, use the branch below it.

```bash
godharness context --base origin/main
godharness context --base origin/main --prompt "check naming" --paths "src/local change.ts"
```

With `--base`, Godharness loads standards from the Git worktree root, even from a
subdirectory. It compares the merge base with committed `HEAD`. Renames contribute
both paths, deletions contribute the old path, and filenames containing spaces
remain intact. Additional `--paths` are root-relative. The diff omits uncommitted
files. Standards themselves come from the current working tree.

This mode needs Git and both commits locally. Missing refs, unavailable merge
bases and paths that cannot be decoded as UTF-8 fail with a diagnostic on stderr.
For a shallow CI checkout, include the target ref and sufficient history in
your checkout step. A successful empty diff still selects unconditional
standards. Without `--base`, the command works without Git and uses the
current directory exactly as before.

## Tests

Crate contracts live in `crates/<crate>/tests/`; no test code belongs in `src/`.
`godharness-core`'s unit tests live in `src/lib.rs` under `#[cfg(test)]` for now, since the
crate is small enough that splitting them out would just add indirection — revisit once the
crate grows past a stub.

## Two conventions worth knowing

**`context`'s JSON output is a stable contract.** Every adapter depends on its shape
(currently: a JSON array of strings on stdout). Changing that shape is a breaking change and
needs to be called out as one, even while the array is always empty.

**`clippy.toml`'s `allow-unwrap-in-tests`/`allow-expect-in-tests`.** The workspace denies
`unwrap`/`expect` in the `clippy` lint group at the `warn` level, which `-D warnings`
promotes to an error. Those two `clippy.toml` settings exempt test code, so tests can use
`.unwrap()`/`.expect(...)` normally while production code in `src/` cannot.
