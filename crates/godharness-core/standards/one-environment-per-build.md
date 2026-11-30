---
id: one-environment-per-build
title: One Environment per Build
keywords: [staging, production, environment, deploy, prod url, staging url, per environment]
paths: []
must-read: false
supersedes: []
relates-to: [configuration-boundaries, secrets-and-security]
---

## Rule

Each build or deploy is handed its own environment through config. Code never contains tables
of staging and production hosts, keys or account ids, and never picks between them.

## Why

A table of environments in code ships every environment's values to every build, and a wrong
branch sends staging traffic to production. One environment per build makes the wrong one
impossible to select.

## How to apply

Replace `if env == "production"` lookups with a single config value set by the build or deploy.
godlint's `architecture/no-environment-literal` rule flags environment host and key literals in
code.
