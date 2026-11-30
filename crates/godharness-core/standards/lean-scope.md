---
id: lean-scope
title: Build Only What Has a Current Purpose
keywords: [new feature, new screen, config option, settings, nice to have, for later, just in case]
paths: []
must-read: false
supersedes: []
relates-to: [lean-schema, design-for-extension, prefer-existing-solutions]
---

## Rule

No feature, screen, table, config knob or copy without a current purpose: name who uses it
today.

- Prefer an existing system (identity provider, cloud service, the framework's built-in) over
  building one.
- Push back on speculative generality: options, modes and abstractions for cases nobody has.
- Removing an unused thing is a valid change.

## Why

Everything built must be tested, secured, documented and explained forever. Small teams and AI
agents both overbuild.

## How to apply

Before adding, state who uses it and when. If there is no answer, don't build it; ask.
`lean-schema` applies the same rule to database tables.
