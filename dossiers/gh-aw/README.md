# GitHub Agentic Workflows (gh-aw)

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** `https://github.com/github/gh-aw` (GitHub CLI extension: `gh aw compile`)
* **Access & License:** **Open Source** (`MIT`)
* **Language / Stack:** **Go** CLI and compiler, **JavaScript/Shell** helpers, **GitHub Actions** runtime
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/gh-aw` | SPDX `MIT` | release `v1.4.8` | stars `5,871` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `gh aw` extension compiles Markdown specs into locked `.lock.yml` workflow files. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Partial | Standard Markdown and YAML editor support with schema validation. |
| **Web** | Partial | Executes inside GitHub Actions with logs visible in the GitHub web UI. |
| **Mobile** | None | No dedicated app beyond standard GitHub Mobile workflow logs. |
| **Tablet** | None | No tablet-specific layout. |
| **TV** | None | No wallboard view. |

---

## Core Concepts and Technical Mechanisms

* **Markdown-to-Actions compiler:** Authors write YAML front matter for triggers, engines, and permissions plus natural language Markdown instructions. `gh aw compile` validates schemas and emits a locked `.lock.yml` GitHub Actions workflow.
* **Read-only by default:** Agent jobs execute inside firewalled containers with read-only repository tokens. Compromised or prompt-injected agents cannot push code or call write APIs directly.
* **Sanitized `safe-outputs` gate:** Agents propose actions through MCP or `agent_output.json`. A separate privileged job validates limits, character caps, `max-links`, and threat checks before GitHub API writes.
* **Custom external outputs:** Extended `safe-outputs` handlers route gated updates to Slack, Jira, Discord, or Notion with scoped credentials.
* **Multi-engine support:** Workflows target Copilot, Claude Code, Gemini, and compatible agents behind uniform policy boundaries.

---

## Architectural Trade-offs and Limitations

* **GitHub platform lock-in:** Compiled `.lock.yml` artifacts execute only on GitHub Actions runners and APIs.
* **Slow CI iteration loop:** Every edit requires commit, push, and runner startup instead of sub-second local feedback.
* **No local ADE runtime:** `gh-aw` governs remote CI jobs only and lacks local PTY, editor, worktree, or diff surfaces.
* **Go/JS toolchain dependency:** Compiles workflows through the GitHub CLI extension rather than a pure-Rust single binary.
* **Static output caps:** Fixed character and link limits catch simple abuse but rely on separate threat scanners for nuanced leaks.

---

## How Sharbh Surpasses or Uses This

### What Makes gh-aw Effective Today

* Separates untrusted agent execution from privileged repository writes via read-only tokens and `safe-outputs`.
* Compiles readable Markdown workflows into auditable, locked GitHub Actions definitions.
* Enforces concrete rate, length, and link caps to contain prompt-injection blasts.

### How Sharbh Uses It as Interop

* **Optional remote CI target:** Sharbh treats `gh-aw` as an `Interop` target when teams already run GitHub Actions. It never acts as the primary local runtime.
* **Shared privilege-separation pattern:** Sharbh adopts the same proposal-then-gate model locally via `Cedar` policies and disposable `srx-sandbox` workers.
* **Typed local workflow export:** `srx-ci` can emit verified Markdown workflows for `gh-aw` when repositories require GitHub-hosted automation.
* **Faster pre-flight validation:** Local `srx-oracle` checks run in milliseconds before any job consumes remote GitHub Actions minutes.

### Structural Weaknesses Sharbh Refuses to Inherit

* Cloud-only CI lock-in as the primary agent execution loop.
* Slow push-and-wait debug cycles for routine workflow edits.
* Direct write credentials inside agent-accessible execution containers.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
