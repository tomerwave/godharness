---
id: no-lint-exceptions
title: No Lint Exceptions
keywords: [eslint-disable, biome-ignore, allow lint, noqa, suppress warning, lint exclude]
paths: []
must-read: false
supersedes: []
relates-to: [no-broken-windows]
---

## Rule

Lint findings are fixed, never silenced: no excluded folders, no ignored rules, no inline
suppressions (`#[allow]`, `eslint-disable`, `biome-ignore`, `# noqa`, `@ts-ignore`).

When the rule is wrong, fix the rule in the tool, upstream, with a test.

## Why

Each exception is a hole the next change walks through, and an agent copies the nearest
suppression it sees.

## How to apply

When a lint fails, change the code. If the finding is a false positive, report or fix it in the
linter and wait for the release. godlint's `policy/no-lint-suppression` rule flags inline
suppressions.
