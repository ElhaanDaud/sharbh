# Plannotator

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** `https://github.com/backnotprop/plannotator` (`plannotator.ai` installer, agent plugin marketplace)
* **Access & License:** **Apache-2.0** *(verified via GitHub SPDX API; earlier listed MIT)*
* **Language / Stack:** Local-first **TypeScript** server, browser review UI, and agent lifecycle hooks
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `backnotprop/plannotator` | SPDX `Apache-2.0` | release `v0.29.47` | stars `17,608` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Installs hooks and exposes agent slash commands like `/plannotator-annotate` and `/plannotator-review`. |
| **TUI** | None | No interactive terminal annotation interface exists. |
| **Desktop GUI** | None | Relies on a local browser tab rather than a native desktop window. |
| **IDE** | None | No standalone editor or LSP client exists. |
| **Web** | Full | Spins up an ephemeral local browser UI for plan, diff, and inbox review. |
| **Mobile** | None | No native iOS or Android app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard interface exists. |

---

## Core Concepts and Technical Mechanisms

* **Plan interception:** Plannotator hooks into agent plan mode, pauses execution, and opens a local visual review UI.
* **Inline annotation:** Users attach comments, edits, and approvals to Markdown plans, specs, local diffs, and remote PRs.
* **Decision inbox:** Plannotator Inbox collects questions, blockers, prototypes, and diffs from parallel agents in one queue.
* **Single-click feedback:** Approved changes and inline notes bundle back into the agent context so execution resumes fast.
* **Cross-agent plugins:** Integrations target Claude Code, OpenCode, Codex, Copilot CLI, and Pi through hooks and slash commands.
* **Stateless URL share:** Users share private plans through compressed Base64 URL fragments without a persistent cloud database.
* **Output annotation:** `/plannotator-last` opens the latest agent reply for line-level annotation and critique.

---

## Architectural Trade-offs and Limitations

* **Ephemeral server lifecycle:** Each hook spawns a short-lived local web server instead of a persistent ADE daemon.
* **Shell-hook fragility:** Plugin behavior depends on upstream agent hook formats across separate third-party CLIs.
* **Large URL fragment limits:** Base64 stateless share links break down on large plans and lack cryptographic peer authentication.
* **Browser-only surface:** Users lack keyboard-first TUI, native IDE, mobile approval, and wallboard surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes Plannotator Effective Today

* Intercepts agent plans before edits happen so humans steer architecture early.
* Unifies plan notes, diff review, PR checks, and multi-agent questions in one decision inbox.
* Uses local-first privacy with zero mandatory cloud backend.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Built-in decision inbox:** `srx-inbox` aggregates agent plans, blockers, diff hunks, and approval gates inside `srxd` with zero ephemeral web servers.
* **Native cross-surface annotations:** Users annotate plans, specs, diffs, and PRs in TUI, Desktop GUI, IDE, Web, Mobile, and Tablet.
* **Encrypted P2P share:** Instead of giant Base64 URLs, `srx-share` sends signed CRDT snapshots over `iroh` with zero SaaS dependency.
* **Verifiable gates:** Sharbh binds plan approval to `Cedar` policy tokens so agents cannot execute before explicit human sign-off.

### Structural Weaknesses Sharbh Refuses to Inherit

* Fragile external hook wrappers tied to volatile third-party CLI schemas.
* Ephemeral local HTTP servers spawned per review pause.
* Unauthenticated Base64 share URLs for sensitive architecture plans.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
