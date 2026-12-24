# Godharness agent guide

This file is the repository navigation index for coding agents and contributors. Read the
linked documents relevant to the task before changing code or configuration.

## Project documents

- [Documentation index](docs/README.md) — everything else in `docs/`.
- [Local development](docs/local-development.md) — the build and the checks CI runs.
- [Contributing](CONTRIBUTING.md) — change conventions, branch naming, pull request templates.

The [project README](README.md) describes current usage. The [historical product brief](docs/product-brief.md)
preserves the earlier product-design discussion, not a current implementation-status list.
Check the implementation and tests before relying on proposed or placeholder behavior.

## Operating rules

- Deterministic resolution only: no LLM decides which context is mandatory. This applies to
  the resolver itself, not to this file's own guidance.
- Local-first by default: repository content must never leave the machine without explicit
  user action.
- `godharness-cli context`'s JSON output (`{id, path, rule, relates-to}` per matched standard)
  is a stable contract every adapter depends on. Changing its shape is a breaking change and
  must be called out as one.
- The Claude Code and Codex hook adapters are implemented in the CLI/core, not in the
  `adapters/` directory. The latter contains historical install-surface notes. Read
  [adapter architecture](docs/adapter-architecture.md) and the current implementation and
  tests before changing the adapter contract or adding new integrations.
- Don't invent engineering standards or resolver behavior to fill a gap. Treat an unresolved
  design decision as open until a design document and the implementation resolve it.
- Keep test code out of `src/`: crate contracts live in `crates/<crate>/tests/`.
- Do not commit `docs/superpowers/`; it holds brainstorming/planning working notes and is
  git-ignored.

## Current implementation status

`init`, `check`, `context`, and `doctor` are real: they load `godharness.yaml` (or defaults),
build the embedded `recommended@1` suite plus any repository-specific standards into a
supersedes/relates-to graph, and validate or resolve against it. The frontmatter schema,
keyword/path matching, and precedence rules (must-read always matches, supersedes suppresses,
relates-to surfaces neighbors) are implemented and tested — see `crates/godharness-core/tests/`
for the current behavior, not this paragraph, if a specific claim here and the code disagree.

Implemented: Claude Code and Codex `SessionStart`/`UserPromptSubmit` hook adapters and
installation of suite skills. The Godlint-to-Godharness rationale-linking contract and
other agent integrations remain proposed.

Whenever a PR changes what this paragraph claims is done or not done, update this paragraph in
the same PR — `scripts/check-docs-freshness.sh` (wired into CI) blocks specific superseded
claims from silently reappearing, but it can't verify new drift it doesn't know about yet.
