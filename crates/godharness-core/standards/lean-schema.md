---
id: lean-schema
title: Keep Database Tables Lean and General
keywords: [new table, create table, database schema, migration, data model, add a table]
paths: ["**/migrations/**", "**/migrate/**", "**/schema.*", "**/*.sql", "**/models/**"]
must-read: false
supersedes: []
relates-to: [prefer-existing-solutions, dont-repeat-yourself, simplify-before-done, lean-scope]
---

## Rule

Database tables stay lean and general.

- A table serves something that exists today: name the endpoint, job or screen that reads it.
  No tables "for later".
- Data an existing system already owns (identity provider, object storage, an audit log) is not
  copied into a new table.
- Prefer a column or a JSON field until the data is queried on its own.
- Prefer deriving a value to storing it, unless there is a named reason to store it
  (compliance, rollback, a hot read path).
- Generic before specific: one shared table (one audit log, one configs table with a kind)
  rather than one per feature.
- A new table states its purpose and its readers where it is created, in the migration or
  schema code itself, and the pull request says why a table and what reads it.

## Why

Every table is a schema to migrate, secure, back up and explain forever. Small teams and AI
agents both over-model.

## How to apply

Reviewers and agents check new or changed migrations against this list. A project can enforce
the purpose and readers declaration in its migration helper, for example a required `purpose`
argument on the function that creates a table.
