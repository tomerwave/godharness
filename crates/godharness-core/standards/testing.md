---
id: testing
title: Test Behavior, Not Structure
keywords: [test, testing, unit test, integration test, coverage]
paths: []
must-read: false
supersedes: []
relates-to: [error-handling, verify-through-real-path]
---

## Rule

Write tests against observable behavior - inputs and outputs, not internal structure or
implementation details. A test should still pass after a refactor that doesn't change behavior.

- A test checks something a user or customer would notice, and its name says what that is.
- No tests that pin internals, private helpers, or generated shapes (serialized output, snapshots
  of code a tool wrote).
- No test harness that re-implements the system under test; drive the real code instead.
- Prefer end-to-end tests through the public edge (CLI, HTTP route, UI), with fakes only for
  external systems you don't own.

## Why

Tests coupled to implementation details break on every refactor regardless of whether behavior
changed, which trains people to ignore test failures instead of trusting them. Behavior-focused
tests are the only kind that catch real regressions without also punishing safe changes.

## How to apply

Before asserting on an internal detail (a private field, a call count, an implementation-only
helper), ask whether the same assertion could be made against the public input/output contract
instead. If so, test that instead.
