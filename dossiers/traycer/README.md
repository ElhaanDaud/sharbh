# Traycer (`traycerai/traycer`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [traycerai/traycer](https://github.com/traycerai/traycer)
* **Access & License:** **Mixed** — core desktop app **`MIT`**; Sync and managed inference tiers **Proprietary** (legacy VS Code extension retired for standalone Electron desktop app)
* **Language / Stack:** **TypeScript / Electron** (`traycer-desktop`) coordinating BYOA coding agents (`Claude Code`, `Codex`, `Cursor`, `OpenCode`) over Git worktrees
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Traycer** (`traycerai/traycer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `traycerai/traycer` | SPDX `MIT` | release `desktop-v1.5.4` | stars `1,915` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`desktop-v1.5.4`, pushed `2026-12-20`):** Upstream sustains daily-active commits with `1,912` GitHub stars (`MIT` desktop core; proprietary Sync and managed inference).
* **Extension-to-desktop pivot:** Retired its legacy VS Code extension to launch standalone Electron `traycer-desktop` owning terminals, files, diffs, and plans.
* **Epic Mode and mini-specs:** Added structured breakdown workflows (`/traycer-epic-brief`, `/traycer-tech-plan`) generating PRDs, edge-case clarifications, and phased tickets.
* **BYOA parallel worktrees:** Coordinates external agent CLIs (`Claude Code`, `Codex`, `Cursor`, `OpenCode`) across concurrent Git worktrees with inline diff panes.
* **Phase verification loop:** Checks completed phase diffs against original mini-spec acceptance criteria before advancing.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Clean-Room Replacement |
| --- | --- | --- | --- |
| `/traycer-epic-brief` | Skill | Turns rough goals into structured Epic Mode mini-spec briefs. | Canonical `.agents/` planning workflow linked to typed Task DAG IR. |
| `/traycer-tech-plan` | Skill | Produces scoped technical plans and phase ticket breakdowns. | Compiled Task DAG nodes persisted in `srx-kernel.db` with `ChangeId`. |
| BYOA CLI roster | Execution | Dispatches tickets to `Claude Code`, `Codex`, `Cursor`, or `OpenCode`. | Native `srx-agent` primary runtime plus optional `ACP` escape hatch. |
| Worktree panes | Workspace | Spawns standard Git worktrees with bundled terminal and diff panes. | APFS `clonefile` / Linux `FICLONE` CoW worktrees with `gpui` panes. |
| Sync & inference tier | Cloud | Proprietary commercial service for multi-device sync and routing. | End-to-end encrypted `iroh` P2P sync and local `srx-llm` routing. |

---

## Developer Workflow Analysis

1. **Clarify intent:** The developer runs `/traycer-epic-brief` and `/traycer-tech-plan` in `traycer-desktop` to generate reviewable mini-specs and edge-case notes.
2. **Dispatch to BYOA:** Traycer assigns phased tickets to external CLIs (`Claude Code`, `Codex`, `Cursor`, `OpenCode`) running inside parallel Git worktrees.
3. **Verify phase diff:** Completed diffs are checked against mini-spec acceptance criteria before starting the next phase.
4. **Replace Electron core in Sharbh:** Sharbh delivers the spec-verify loop inside a native pure-Rust `gpui` ADE with CoW worktrees, isolated `srx-oracle` holdouts, and encrypted `iroh` sync.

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

## SWOT Analysis

* **Strengths:** Thoughtful standalone Epic Mode UX, compact mini-specs reducing prompt drift, clear 4-stage phase verification, and daily-active `MIT` desktop cadence (`1,912` stars).
* **Weaknesses:** Heavy Electron + Node.js overhead, delegates core execution to third-party CLIs, proprietary Sync/inference tiers, and standard non-CoW Git worktrees.
* **Opportunities:** Reinforces Sharbh's native spec-plan-execute-verify workflow while proving demand for unified diff, artifact, and terminal workspaces.
* **Threats:** Multi-device continuity stays locked behind commercial cloud services, and missing oracle isolation lets external CLIs self-approve weak phase diffs.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | External BYOA CLIs run with independent auth states outside one trust plane. | Centralize session identity and capability tokens inside `srxd`. |
| Tampering | External agents can edit tests and phase specs inside the same worktree. | Isolate blind holdout checks inside read-only `srx-oracle` namespaces. |
| Repudiation | Phase verification lacks signed proof receipts bound to immutable tree hashes. | Store signed `VerificationEnvelope` records inside `srx-audit.db` and refs. |
| Information Disclosure | Optional proprietary Sync routes plans and context through vendor servers. | Replace vendor cloud sync with end-to-end encrypted `iroh` P2P mailboxes. |
| Denial of Service | Multiple Electron windows plus external Node/CLI workers exhaust laptop RAM. | Run one native `gpui` shell and `<50 MB` idle pure-Rust `srxd` daemon. |
| Elevation of Privilege | Delegated CLIs inherit broad host rights unless configured individually. | Enforce fail-closed `Landlock`/microVM sandboxes and `Cedar` policies natively. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Traycer (`desktop-v1.5.4`) | Standalone BYOA CLI + `tmux` | Sharbh Pure-Rust ADE (`gpui` + `srxd`) |
| --- | --- | --- | --- |
| License | `MIT` desktop; proprietary Sync | Mixed OSS / proprietary CLIs | Core `MIT` including P2P sync |
| Runtime stack | Electron (Chromium + Node.js) | Terminal + multiple agent CLIs | Native pure-Rust `gpui` + `srxd` |
| Idle RSS / footprint | Heavy Electron baseline (`Unmeasured`) | Multiple CLI processes | Target `<50 MB` idle `srxd` RSS |
| Worktree cloning | Standard Git worktrees | Manual Git worktree setup | APFS `clonefile` / `FICLONE` CoW clones |
| Air-gap / offline mode | Limited; Sync tier is cloud SaaS | Depends on CLI backend | Full offline mode + local `iroh` P2P |
| Operating cost / TCO | Free core; paid Sync/inference tiers | Multiple CLI subscriptions | Zero proprietary sync paywall |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Tech lead (spec-driven):** Needs compact mini-specs and edge-case clarifications before dispatching parallel work to agents.
* **Multi-agent developer:** Needs side-by-side PTY, plan, and phase-diff verification inside one window instead of juggling terminals.
* **Privacy-first team:** Needs multi-device workspace sync across desktop, web, and mobile without proprietary cloud subscriptions.
* **Switching friction and migration:** Teams keep familiar `Claude Code`/`Codex` access via optional `ACP` escape hatches while eliminating Electron overhead and sync lock-in.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Weak phase verification | External CLI inspects and validates its own edits | Defective code passes to next phase | Critical | Run isolated `srx-oracle` holdouts outside agent write permissions. |
| Electron RAM pressure | Chromium shell plus multiple concurrent BYOA CLIs | Laptop swaps or freezes under load | High | Deliver native `gpui` UI and lean pure-Rust `srxd` worker pool. |
| Sync vendor lock-in | Continuity tied to proprietary Sync/inference tier | Cost or outage halts multi-device work | Medium | Ship built-in encrypted `iroh` P2P sync under `MIT` core. |
| Worktree disk overhead | Standard Git checkouts duplicate files per branch | Slow task startup and wasted disk | Medium | Create instant APFS `clonefile` / Linux `FICLONE` CoW worktrees. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and tech leads who run `Claude Code`, `Codex`, `Cursor`, or `OpenCode` across parallel branches. |
| **Positioning & Messaging** | Spec-driven `BYOA` desktop workspace (`traycer-desktop`) that replaces scattered terminals with compact mini-specs, worktrees, and phase checks. |
| **Distribution & Acquisition Channels** | Open-source GitHub repo (`traycerai/traycer`, `1,915` stars, `desktop-v1.5.4`), `traycer.ai`, and skills (`/traycer-epic-brief`, `/traycer-tech-plan`). |
| **Pricing, Packaging & Monetization** | Freemium open-core model: `MIT`-licensed Electron desktop app paired with proprietary Sync and managed inference cloud tiers (`Undisclosed` prices). |
| **Sales Motion & Adoption Loop** | Bottom-up desktop install after VS Code retirement. Teams start with local mini-specs and convert to paid Sync for multi-device continuity. |
| **Ecosystem, Partnerships & Moats** | `BYOA` handoff across four external agent CLIs plus bundled PTY, file, and diff panes inside one Electron window. |
| **Retention, Expansion & Risks** | Paid cloud sync drives team lock-in. Electron RAM overhead, non-CoW Git checkouts, and missing `srx-oracle` isolation raise churn risk. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target developers who hit Electron RAM pressure or slow non-CoW Git copies. Also target teams blocked by proprietary Sync paywalls across multiple CLIs.
* **Concrete migration & proof-of-value motion:** Import `/traycer-epic-brief` and `/traycer-tech-plan` workflows into `.agents/` Task DAG IR inside `srx-kernel.db`. Run `srx-ui` (`ADR-0001`), CoW worktrees, blind `srx-oracle` proofs (`specs/kernel.md`), encrypted `iroh` sync (`ADR-0006`), and optional `ACP`.
* **Crisp counter-messaging:** Keep spec-driven planning, CoW worktrees, isolated oracle proofs, and encrypted P2P sync inside one `<50 MB` `MIT` Rust runtime with zero paywalls.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean standalone desktop UX uniting **Epic Mode** mini-specs (`/traycer-epic-brief`, `/traycer-tech-plan`), parallel Git worktrees, and phase-by-phase verification checks.

### How Sharbh Outperforms or Uses It

* **Pure-Rust native spec-verify ADE (`Supersede`):** Builds APFS/FICLONE CoW worktrees, compiled Task DAG IR, `srx-oracle` verification envelopes, and native GPU panes (`srx-ui`) directly inside Sharbh's `Apache-2.0` core—zero Electron bloat.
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
* [UI ADR](../../adr/0001-ui.md)
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Shulini ADR](../../adr/0009-shulini.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
