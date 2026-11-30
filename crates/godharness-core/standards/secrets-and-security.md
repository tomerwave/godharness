---
id: secrets-and-security
title: Never Commit, Ship or Log Secrets
keywords: [secret, secrets, api key, credential, credentials, token, password]
paths: []
must-read: true
supersedes: []
relates-to: [configuration-boundaries]
---

## Rule

Never commit secrets, credentials, or tokens to the repository, including in tests, fixtures,
or example configuration. Load them from a secrets manager or environment at runtime instead.

- Clients never hold secrets: no vendor write tokens in desktop, mobile or web apps. Anything a
  user can download, a user can read; route the call through your backend.
- Secrets are never printed or logged, including in errors and debug output.

## Why

A secret committed to Git history is compromised the moment it's pushed, even if the file is
later deleted - history retains it, and forks or clones can carry it further. Detection after
the fact is a mitigation, not a fix.

## How to apply

Use placeholder values in examples and fixtures. Load real secrets through environment
variables or a secrets manager, validated at the configuration boundary, never hardcoded.
