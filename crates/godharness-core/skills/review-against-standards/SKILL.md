---
name: review-against-standards
description: After the platform's own code review, review a diff against this project's lenses and the standards godharness resolves for the changed files; report file:line, lens, why and fix, then apply fixes when asked.
keywords: [review this pr, review this diff, review my changes, review against standards]
paths: []
---

# Review Against Standards

## When to use it

When asked to review a diff, branch or pull request. This skill does not replace the platform's
reviewer; it adds this project's lenses on top of it. `requesting-code-review` decides who
reviews and `receiving-code-review` decides how to answer the findings.

## The playbook

1. **Run the platform's own review first.** In Claude Code, `/code-review` then `/simplify`; in
   Codex, the built-in `/review`. Keep their findings.
2. **Resolve the standards for the changed files.** Run
   `godharness context --base <ref>` with the actual target branch or commit and read each
   `rule`. Use a checkout of the review head with enough local history to find the merge base.
   For uncommitted changes, pass each changed file as a separate quoted argument to
   `--paths`. If selection fails, report the missing context and why.
3. **Apply the lenses below and those standards** to the diff and the code around it. Add only
   what the platform review missed.
4. **Report** one finding per problem, most important first:
   `file:line — lens — why it matters — the fix`.
5. **Give verification evidence.** Identify the revision, checks run and their observed
   results. Name any checks you could not run and the reason. Separate reproducible findings
   from suggestions that depend on reviewer judgment.
6. **Apply fixes only when asked**, in the order reported, then run the project's checks and say
   which findings you left and why.

## Lenses

One bullet per lens, each naming the standard that owns it. Append new lenses at the end as
review feedback repeats; keep each to one line.

- **Behavior-only tests** (`testing`, `verify-through-real-path`): tests check what a user would
  notice and are named after it; no pinned internals, generated shapes or re-implemented system.
- **One place to register** (`one-place-to-register`): a new worker, type, command, route, page
  or table is one line in one registry; no list duplicated across files or languages.
- **Grouped by domain** (`group-by-domain`): logic sits in a named domain module, not scattered
  helpers or `utils`.
- **Clear names** (`naming`): verbs for actions, no `util`/`helper`/`manager`/`data`/`info`, no
  invented jargon.
- **One config source** (`configuration-boundaries`): env vars, build-time values, versions,
  secrets and permissions go through one config module.
- **One environment per build** (`one-environment-per-build`): no staging/production tables of
  hosts or keys in code.
- **Platform behind an interface** (`platform-behind-interface`): OS checks live in one
  implementation per platform.
- **Libraries over hand-rolled code** (`prefer-existing-solutions`): no markup strings,
  shelling out to `open`, hand-written dates, retries, log rotation, CLI parsing or enum maps.
- **Lean scope and schema** (`lean-scope`, `lean-schema`): every feature, knob, screen and table
  names who uses it today.
- **No lint exceptions** (`no-lint-exceptions`): no excludes, ignored rules or inline
  suppressions.
- **Secrets stay server-side** (`secrets-and-security`): no secrets shipped in clients, printed
  or logged.

## Why this matters

The same review comments come back on every change until they become a checklist. Running the
checklist before a human reviewer does turns repeated feedback into a one-time fix.
