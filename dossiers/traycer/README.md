# Traycer (`traycerai/traycer`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [traycerai/traycer](https://github.com/traycerai/traycer)
* **Access & License:** **Mixed** — core desktop app **`MIT`**; Sync and managed inference tiers **Proprietary** (legacy VS Code extension retired for standalone Electron desktop app)
* **Language / Stack:** **TypeScript / Electron** (`traycer-desktop`) coordinating BYOA coding agents (`Claude Code`, `Codex`, `Cursor`, `OpenCode`) over Git worktrees
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Traycer** (`traycerai/traycer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `traycerai/traycer` | SPDX `MIT` | release `desktop-v1.5.4` | stars `1,912` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Traycer (`traycerai/traycer`, `desktop-v1.5.4`) is a Bring-Your-Own-Agent (`BYOA`) **Electron desktop workspace** replacing its retired IDE extension to orchestrate external coding agents across parallel Git worktrees using **spec-driven mini-specs** and explicit phase verification.

* **Extension-to-desktop pivot:** Retired its legacy VS Code extension so `traycer-desktop` can own terminals, files, Git diffs, artifacts, and multi-agent views side-by-side without IDE constraints.
* **Epic Mode & mini-specs:** Breaks sprawling goals into compact, reviewable **mini-specs** (PRDs, tech plans, edge-case clarifications, ticket breakdowns) to avoid monolithic prompt drift.
* **Four-stage phase loop:** Sequences work through `Intent Clarification` -> `Phase Planning` -> `Agent Hand-off (Worktree)` -> `Verification & Review`.
* **Built-in planning skills:** Ships structured commands including `/traycer-epic-brief` and `/traycer-tech-plan` to turn rough ideas into scoped tickets.
* **Bring-Your-Own-Agent (`BYOA`):** Hands off tickets cleanly to external CLIs (`Claude Code`, `Codex`, `Cursor`, `OpenCode`) running inside isolated Git worktrees.
* **Parallel worktree workspaces:** Runs concurrent agents on separate branches with inline diff panes and status tracking.
* **Spec-vs-diff verification:** Checks completed phase diffs explicitly against original mini-spec acceptance criteria before advancing to the next phase.
* **Bundled terminal & artifact panes:** Displays live PTY terminals, markdown plans, and Git diffs together inside one Electron window.
* **Optional proprietary Sync tier:** Offers commercial cloud sync and managed inference tiers beside the `MIT` desktop core.
* **Active desktop cadence:** Release `desktop-v1.5.4` carries daily-active commits pushed `2026-12-20`.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Companion / skills | Slash-command planning skills handing off to external agent CLIs. |
| TUI | Not shipped | Desktop GUI workspace focus. |
| Desktop GUI | Primary | Electron `traycer-desktop` (`desktop-v1.5.4`) bundling terminals, files, and diffs. |
| IDE | Retired | Legacy VS Code extension retired in favor of standalone desktop app. |
| Web | SaaS sync tier | Optional proprietary sync/inference backend; no local-first OSS web IDE. |
| Mobile | Not shipped | No native iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Planning skills:** `/traycer-epic-brief` and `/traycer-tech-plan` generate structured Epic Mode specifications and ticket breakdowns.
* **Supported external CLIs:** Dispatches work to installed `Claude Code`, `Codex`, `Cursor`, and `OpenCode` executables.
* **License split:** Core desktop source is `MIT`; cloud sync and managed inference remain proprietary.

---

## Architecture

```mermaid
flowchart LR
    Dev["Developer"] --> Desktop["traycer-desktop (Electron, MIT v1.5.4)"]
    Desktop --> Epic["Epic Mode (/traycer-epic-brief / /traycer-tech-plan)"]
    Epic --> Phases["Phased Mini-Specs & Tickets"]
    Phases --> Handoff["BYOA Hand-off (Claude / Codex / Cursor / OpenCode)"]
    Handoff --> WT["Isolated Git Worktrees"]
    WT --> Verify["Phase Diff vs Spec Verification"]
    Desktop -. "Optional" .-> Sync["Proprietary Cloud Sync & Inference"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `desktop-v1.5.4` holds `1,912` GitHub stars with daily-active commits pushed `2026-12-20`.
* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, cold-start latency, or terminal frame-time benchmarks against native Rust ADEs (`unmeasured` Electron Chromium + Node.js memory baseline).
* **Supported BYOA roster:** Targets `4` primary external agent ecosystems (`Claude Code`, `Codex`, `Cursor`, `OpenCode`).

---

## Architectural Trade-offs, Security & User Pain Points

* **Electron memory/CPU overhead:** Ships full Chromium + Node.js chrome for terminals and diff views—far heavier than `<50 MB` idle `srxd`.
* **Delegates core runtime externally:** Relies on third-party agent CLIs instead of owning the editor, PTY, VCS, and kernel sandbox.
* **Proprietary Sync/inference tiers:** Multi-device continuity and managed model routing sit behind closed commercial services.
* **No formal oracle separation:** Spec verification lacks isolated mount-namespace `srx-oracle` holdout attestations.
* **Standard Git worktree cost:** Lacks APFS `clonefile` / Linux `FICLONE` CoW cloning and transactional SQLite lease fencing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean standalone desktop UX uniting **Epic Mode** mini-specs (`/traycer-epic-brief`, `/traycer-tech-plan`), parallel Git worktrees, and phase-by-phase verification checks.

### How Sharbh Outperforms or Uses It

* **Pure-Rust native spec-verify ADE (`Supersede`):** Builds APFS/FICLONE CoW worktrees, compiled Task DAG IR, `srx-oracle` verification envelopes, and native GPU panes (`srx-ui`) directly inside Sharbh's `MIT` core—zero Electron bloat.
* **Encrypted P2P sync (`iroh`):** Replaces proprietary cloud sync tiers with zero-cost, end-to-end encrypted `iroh` P2P mailboxes across desktop, web, mobile, and tablet.
* **Optional `ACP` escape hatch:** Retains BYO-subscription CLIs cleanly over `ACP` without making external binaries the primary runtime.

### Structural Weaknesses Sharbh Refuses to Inherit

* Shipping an Electron shell to orchestrate local terminals and Git worktrees.
* Paywalling multi-device sync behind proprietary cloud tiers.
* Delegating core sandbox, VCS, and verification guarantees to external third-party CLIs.

---

## Primary Sources

* [traycerai/traycer GitHub repository](https://github.com/traycerai/traycer)
* [Traycer official website and docs](https://traycer.ai)
* [Traycer desktop releases](https://github.com/traycerai/traycer/releases)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 18.1)
* [OpenSpec Dossier](../openspec/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
