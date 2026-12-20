# Traycer (`traycerai/traycer`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [traycerai/traycer](https://github.com/traycerai/traycer)
* **Access & License:** Core desktop app **MIT**; Sync and managed inference tiers **Proprietary** *(note: retired legacy VS Code extension in favor of standalone Electron desktop app)*
* **Language / Stack:** TypeScript / **Electron**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Traycer** (`traycerai/traycer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `traycerai/traycer` | SPDX `MIT` | release `desktop-v1.5.4` | stars `1,912` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Traycer provides a Bring-Your-Own-Agent (BYOA) desktop workspace coordinating external coding agents (Claude Code, Codex, Cursor) across parallel git worktrees with explicit `spec -> plan -> verify` loops.

---

## Architectural Trade-offs & Limitations

* **Electron memory/CPU overhead:** Ships Chromium + Node.js for workspace chrome, exceeding Sharbh's lightweight native Rust memory targets.
* **Delegates execution externally:** Relies on external agent CLIs rather than owning the terminal, editor, VCS, and verification sandbox kernel.
* **Proprietary Sync/inference tiers:** Cloud coordination features live outside the MIT desktop core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean parallel git-worktree workspace UX combining visual plan artifacts with multi-agent verification states.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust spec-verify worktree UX (`Supersede`):** Builds parallel CoW worktrees (`APFS clonefile` / Linux `FICLONE`), compiled Task DAG IR, `srx-oracle` verification envelopes, and native GPU panes (`srx-ui`) directly in Rust with zero Electron overhead and zero proprietary sync dependency.
* Optional BYO-subscription CLIs remain available via `ACP` escape hatches (never Sharbh's primary runtime).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never ships an Electron shell for worktree orchestration.
* Never gates multi-device sync or workflow continuity behind proprietary cloud tiers (Sharbh uses encrypted P2P `iroh` mailboxes).

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
