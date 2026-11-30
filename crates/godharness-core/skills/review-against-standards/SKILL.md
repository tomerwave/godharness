---
name: review-against-standards
description: Review a diff or pull request against the standards godharness resolves for the changed files and a list of review lenses, report findings as file:line, lens, why and fix, then apply fixes when asked.
keywords: [review this pr, review this diff, review my changes, review against standards]
paths: []
---

# Review Against Standards

## When to use it

When asked to review a diff, branch or pull request, your own or someone else's. This skill is
the checklist the reviewer runs. `requesting-code-review` decides who reviews,
`receiving-code-review` decides how to answer the findings, and `simplify` covers reuse and
complexity; don't repeat their work here.

## The playbook

1. **Get the diff and the changed files.** `git diff <base>...HEAD` and
   `git diff --name-only <base>...HEAD`, or `gh pr diff <number>` for a pull request.
2. **Resolve the standards for those files.** Run
   `godharness context --paths <changed files>`. It prints a JSON array of
   `{id, path, rule, relates-to}`; read each `rule`, and open `path` when the rule alone is not
   enough. These standards are mandatory review criteria, not suggestions.
3. **Read the diff through every lens below**, plus the resolved standards. Read the code around
   each change too: a duplicated list or a second config source is often outside the hunk.
4. **Report findings**, one per problem, most important first:
   `file:line — lens — why it matters — the fix`. Say "no findings" for a lens only if you
   checked it. Don't report style a formatter or linter already enforces.
5. **Apply fixes only when asked.** Fix in the order reported, run the project's checks after,
   and say which findings you left and why.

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
