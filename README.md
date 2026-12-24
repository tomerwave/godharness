<p align="center">
  <img src="assets/godharness-icon.svg" width="168" alt="Godharness logo">
</p>

# Godharness

The engineering context your coding agent needs before it changes your repository.

[Quickstart](#quickstart) · [Example](#example-one-rule-only-where-it-matters) · [Documentation](docs/README.md) · [Contribute](CONTRIBUTING.md)

Coding agents can write code quickly. But how do they know *your* decisions about
architecture, testing, error handling, or the product? A large instruction file can
bury the relevant rule under pages of unrelated guidance.

Godharness keeps engineering standards in Git-backed Markdown, resolves the relevant
ones by prompt or file path, and delivers prompt-matched context through Codex and
Claude Code hooks. It also ships a versioned `recommended@1` suite so the first
repository doesn't have to start from scratch.

```text
Your engineering standards + decisions (Markdown)
                       ↓
       Godharness resolves relevant context
                       ↓
              Coding agent writes code
                       ↓
        Godlint + tests + review verify it
```

- **Scoped context:** match standards by keywords and file paths instead of loading every document.
- **Local and deterministic:** no LLM selects mandatory standards; the resolver runs locally.
- **Reviewable:** change standards through ordinary Git pull requests, alongside the code.
- **Validation:** `godharness check` catches invalid standard metadata, links, and adapter configuration.

Godharness supplies guidance, not proof that an agent followed it. Use [Godlint](https://github.com/tomerwave/godlint),
tests and code review to enforce and verify what can be checked deterministically.

## Quickstart

Install the binary using your preferred package manager:

| Ecosystem | Command |
| --- | --- |
| Homebrew | `brew install tomerwave/tap/godharness` |
| Cargo | `cargo install godharness-cli` |
| npm | `npm install --global @godharness/cli` |
| pip | `pip install godharness` |

Prebuilt binaries are also available in [releases](https://github.com/tomerwave/godharness/releases).
The following examples use v0.1.13; run `godharness --version` to check your installation.

From your repository root:

```bash
godharness init
godharness check
```

`init` creates `godharness.yaml` and a starter Markdown standard in `docs/godharness/`.
Replace that example with a real rule you want your team and coding agents to know.

Enable the integration for the agent you actually use (or both):

```bash
godharness adapters enable codex
godharness adapters enable claude-code
```

These commands write the repository's hook configuration and install suite skills.
Review the generated files before committing them, ensure `godharness` is on your
agent's PATH, and start a new session with your tool's hooks enabled.

```bash
godharness doctor
godharness check
```

The adapters use `SessionStart` and `UserPromptSubmit` to supply context. File-path
matching is available through the resolver; the hooks do not monitor every file edit.

## Example: one rule, only where it matters

Imagine a repository with an invoice-specific rounding decision. Replace the generated
`docs/godharness/example.md` with this illustrative standard:

```markdown
---
id: invoice-rounding
title: Invoice rounding
keywords: [invoice, rounding]
paths: [src/invoices/**]
must-read: false
supersedes: []
relates-to: []
---

## Rule

Round invoice totals only once, after summing the line items.

## Why

Rounding every line first can change the final total.

## How to apply

Keep full precision until the invoice total is calculated.
```

Validate the standard and inspect the resolver's output (`jq` filters only this custom
rule so the built-in standards don't obscure the example):

```bash
godharness check
godharness context --paths src/invoices/totals.ts | jq -r '.[] | select(.id == "invoice-rounding") | .rule'
# Round invoice totals only once, after summing the line items.
godharness context --paths src/accounts/profile.ts | jq -r '.[] | select(.id == "invoice-rounding") | .rule'
# No invoice-rounding output for an unrelated path.
```

The same rule is selected for a prompt that mentions invoice rounding:

```bash
godharness context --prompt "Add invoice rounding" | jq -r '.[] | select(.id == "invoice-rounding") | .rule'
# Round invoice totals only once, after summing the line items.
```

The commands above were exercised against published Godharness v0.1.13 in an isolated
example repository. This is a context-selection example, not a claim of compliance.

## More commands

| Command | Purpose |
| --- | --- |
| `godharness check` | Validate the standard graph, document schema and adapter configuration. |
| `godharness context --prompt "..."` | Resolve context for a task prompt as JSON. |
| `godharness context --paths src/file.ts` | Resolve context for explicit repository-relative paths. |
| `godharness context --base origin/main` | Resolve context for paths changed on a committed branch. |
| `godharness doctor --require-adapter codex` | Check that the required agent adapter is configured. |
| `godharness update` | Sync suite pins and adapter configuration to the installed version. |

See [local development](docs/local-development.md#reviewing-a-branch) for how branch
comparison handles renames, deletions, and shallow checkouts. For the adapter design and
implemented versus proposed integrations, see [adapter architecture](docs/adapter-architecture.md).

## Contribute

Godharness is pre-alpha. Feedback from actual repositories helps shape it:

- Try the quickstart and report standards that match too broadly or fail to match.
- Propose a standard with the rule, rationale, and an example of how it applies.
- Improve the CLI, tests, adapter integration, or documentation.

Start with the [contributor guide](CONTRIBUTING.md) or [open an issue](https://github.com/tomerwave/godharness/issues).
For security issues use [SECURITY.md](SECURITY.md), not a public issue.

The original [product brief](docs/product-brief.md) is preserved as historical design context.

## License

[MIT](LICENSE)
