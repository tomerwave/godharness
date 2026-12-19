# Changelog

All notable changes to godharness will be documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Before `1.0`, a `0.x` release may
change the CLI surface or configuration schema.

## [0.1.13] - 2026-12-19

### Added

- `context --base <ref>` includes committed paths since the Git merge base with
  `HEAD`. The review skill uses this option and asks reviewers to report the
  checks they ran, the results and any missing evidence.

## [0.1.12] - 2026-12-19

### Added

- Use `doctor --require-adapter codex --require-adapter claude-code` to verify that
  each requested adapter is enabled and has both session and prompt hooks.
  The installer recognizes pinned Bunx hooks and preserves them on repeated runs.

## [0.1.11] - 2026-11-30

### Changed

- `review-against-standards` now layers on the platform's own review instead of replacing it:
  run Claude Code's `/code-review` and `/simplify` or Codex's `/review` first, then apply only
  the godharness lenses and the standards resolved for the changed files.

## [0.1.10] - 2026-11-30

### Added

- `recommended@1` gained six standards: `one-place-to-register` (adding a worker, command,
  route or table is one line in one registry), `group-by-domain` (logic lives in named domain
  modules, not scattered helpers), `one-environment-per-build` (no staging/production tables in
  code), `platform-behind-interface` (OS-specific code behind one interface), `lean-scope` (no
  feature, knob or screen without a current user) and `no-lint-exceptions` (fix the code or the
  linter, never suppress). 38 standards total (was 32).
- `recommended@1` gained the `review-against-standards` skill: review a diff against the
  standards `godharness context` resolves for the changed files plus a list of review lenses,
  report findings as file:line, lens, why and fix, then apply fixes when asked. 32 skills total
  (was 31).

### Changed

- `testing`: tests check behavior a user would notice and are named after it; no pinned
  internals, generated shapes or harnesses that re-implement the system; prefer end-to-end
  through public edges.
- `naming`: verbs for actions; no vague words (`util`, `helper`, `manager`, `data`, `info`) or
  invented jargon.
- `configuration-boundaries`: one config module owns env vars, build-time values, versions,
  secrets and permission settings.
- `prefer-existing-solutions`: lists what is never hand-rolled (markup strings, shelling out to
  `open`, date formatting, retries, log rotation, CLI parsing, enum mapping).
- `secrets-and-security`: secrets are never shipped in clients, printed or logged.

## [0.1.9] - 2026-11-29

### Added

- `recommended@1` gained the `lean-schema` standard: database tables stay lean and general.
  A table names the endpoint, job or screen that reads it, does not copy data another system
  owns, and states its purpose where it is created; columns, JSON fields, derived values and
  shared tables come first. Matches migration and schema paths. 32 standards total (was 31).

## [0.1.8] - 2026-08-29

### Added

- `recommended@1` gained two gated skill chains: `refactor-ux` (12 steps) for putting an
  existing product through a real UI/UX pass and defining ICP-aligned user journeys, and
  `design-new` (3 steps) for setting design direction on a new or early-stage product. Only
  each chain's first step auto-triggers; every later step is reached by finishing the
  previous step's written exit gate and being invoked by name. Both chains' ICP-panel steps
  read persona definitions from a shared `icp.md`, and both close by writing `design.md`
  (`refactor-ux`) or invoking `simplify`. 31 skills total (was 16).

## [0.1.7] - 2026-08-11

### Added

- `recommended@1` gained `define-goal` (adapted from `openai/skills`): shapes a fuzzy request
  into a concrete, measurable objective — outcome, verification evidence, and scope boundary —
  before multi-step work starts. Auto-triggers on goal/success-criteria keywords. 16 skills
  total (was 15).

## [0.1.6] - 2026-08-09

### Added

- Skills can now auto-trigger the same way standards do: optional `keywords`/`paths`
  frontmatter (mirroring `Standard`), matched against `UserPromptSubmit` prompts and injected
  as a one-line nudge alongside matched standards. 8 of 15 shipped skills curated with
  keywords/paths (`systematic-debugging`, `requesting-code-review`, `receiving-code-review`,
  `research-with-evidence`, `frontend-design`, `isolate-refactoring-from-behavior-change`,
  `property-based-testing`, `resource-oriented-api-design`); the rest are left
  user/host-triggered only.
- `recommended@1` gained 2 skills: `clarify-before-building` (a portable, tool-agnostic
  requirements-clarification interview, closing the gap `deep-interview`-style tools leave)
  and `doubt-driven-development` (adversarial fresh-context review of individual non-trivial
  decisions in-flight, not just at PR time). 15 skills total (was 13).

## [0.1.5] - 2026-08-09

### Added

- `recommended@1` expanded from 4 to 15 skills and from 29 to 31 standards, following a
  survey of Superpowers, Claude Code/Anthropic's official skills, oh-my-claudecode, and
  `addyosmani/agent-skills`. New skills: `systematic-debugging`, `verification-before-completion`,
  `requesting-code-review`, `receiving-code-review`, `simplify`, `ai-slop-cleaner`,
  `research-with-evidence`, `frontend-design`, `retrospective-workflow-review`,
  `clarify-before-building`, `doubt-driven-development`. New standards:
  `leave-code-cleaner-than-you-found-it` (the Boy Scout Rule) and `concise-communication`,
  both must-read.

### Internal

- Nine hand-written error types collapsed onto a shared `string_error!` macro; registry
  standard/skill parsing is now cached instead of re-parsing on every call; keyword and path
  matching cache their compiled regex/glob patterns.
- Nine duplicated test temp-directory helpers and four duplicated `Standard` test builders
  consolidated into `tests/common/mod.rs` per crate.

## [0.1.4] - 2026-08-08

### Added

- `recommended@1` now bundles 4 skills alongside its 29 standards —
  isolate-refactoring-from-behavior-change, property-based-testing, atomic-commits,
  resource-oriented-api-design — as real `SKILL.md` files. `godharness adapters
  enable`/`update` install them into `.claude/skills/` (Claude Code) or `.agents/skills/`
  (Codex), merge-not-clobber, the same idempotency model as hook config.

### Internal

- Standards and skills moved off suite/version-nested storage (`suites/recommended/v1/`)
  into a flat registry (`crates/godharness-core/src/registry.rs`) with suites as manifests
  referencing registry ids by reference, mirroring godlint's rules/suites split — a future
  second suite can reuse standards/skills with zero file duplication.
- `registry::standard()`/`skill()` now parse the embedded corpus once instead of on every
  call; `update_repository` no longer reads `godharness.yaml` twice per invocation; keyword
  and path matching cache their compiled regex/glob patterns instead of recompiling per call.
- Nine hand-written error types collapsed onto a shared macro; nine near-identical test
  temp-directory helpers and four `Standard` test builders consolidated into
  `tests/common/mod.rs` per crate.

## [0.1.3] - 2026-08-08

### Added

- `recommended@1` expanded from 26 to 29 standards: test-data-builders,
  structured-logging-over-printf, and small-reviewable-changes.

## [0.1.2] - 2026-08-08

### Added

- `recommended@1` expanded from 13 to 26 standards: dependency-direction,
  interface-segregation, liskov-substitutability, single-level-of-abstraction,
  dont-repeat-yourself, no-broken-windows, ubiquitous-language, test-pyramid-shape,
  test-independence, flaky-test-is-signal, injection-parameterize,
  server-side-authorization, and pin-and-verify-dependencies, drawn from Clean Code, Clean
  Architecture, SOLID, DDD, testing practice, and security sources.

## [0.1.1] - 2026-08-07

### Fixed

- The `homebrew` release job and the self-update commit script now detect a brand-new,
  untracked file as a real change (`git diff --quiet` is blind to untracked files, which
  silently no-op'd the very first Homebrew tap publish in 0.1.0).

### Internal

- npm publishing reverted from a bootstrap token back to OIDC trusted publishing, now that all
  six packages exist and each has trusted publishing configured.

## [0.1.0] - 2026-08-07

### Added

- Initial godharness release: standards engine, `recommended@1` suite, `init`/`check`/`context`/
  `doctor` commands, and the Claude Code/Codex live-hook adapter.
- `godharness adapters enable <claude-code|codex>` — wires the live-hook adapter into a repo's
  `.claude/settings.json` or `.codex/hooks.json`, merging rather than clobbering existing config.
- `godharness update` — resyncs suite pins and enabled-adapter hook config to the installed
  version.
- Release pipeline publishing to crates.io, npm, PyPI, and a Homebrew tap, with a self-update
  workflow that keeps this repository's own installation current automatically.
