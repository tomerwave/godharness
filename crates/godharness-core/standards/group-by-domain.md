---
id: group-by-domain
title: Group Code by Domain
keywords: [where should this go, module structure, folder structure, organize code, utils folder]
paths: []
must-read: false
supersedes: []
relates-to: [small-focused-units, ubiquitous-language, naming]
---

## Rule

Logic lives under a named domain module or type (device controls, status, tray, enrollment,
updates), not in many tiny files and free functions scattered by technical layer.

- A reader finds everything about one domain by going top-down in one place.
- Units inside a domain stay small and focused; the domain is the folder, not one big file.
- No `utils`, `helpers` or `common` buckets: each piece belongs to the domain that uses it.

## Why

Code grouped by domain is read the way the product is understood. Scattered helpers make every
change a search across the tree.

## How to apply

Before adding a file, name the domain it belongs to. If none fits, that domain is missing:
create it, named in the product's language.
