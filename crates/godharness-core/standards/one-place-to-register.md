---
id: one-place-to-register
title: Adding a Thing Is One Line in One Place
keywords: [new worker, new command, new route, new page, register, registry, add a new type]
paths: []
must-read: false
supersedes: []
relates-to: [design-for-extension, dont-repeat-yourself]
---

## Rule

Adding a new kind of thing (worker, wire type, command, route, page, table) is one line in one
obvious place.

- A registry or enum lists the kinds; dispatch, help text, docs and tests derive from it.
- No list of kinds is duplicated across files, services or languages. Generate the second copy
  from the first, or check them against each other.
- If adding one needs edits in several places, fix that before adding the next.

## Why

Every duplicated list is a place someone forgets. The fifth worker added by hand is the one
that is registered but never scheduled.

## How to apply

When adding a kind, count the files you touch. More than one place to register means a registry
is missing; add it in a separate change first.
