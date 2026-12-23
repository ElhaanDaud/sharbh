# Sharbh Trinity Canonical Narrative Playbook

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Concept Brief](./sharbh.md) | [GTM Strategy](./gtm.md) | [Business Model](./business.md) | [Venture Readiness](./venture.md) | [Dedicated Platforms](./platforms.md) | [Web Platform](./portal.md) | [Sovereignty](./sovereignty.md) | [Two-Track Pointer](./shulini.md) | [Brand System](../brand/DESIGN.md) | [Iconography](../brand/ICONOGRAPHY.md) | [ADR-0009](../adr/0009-shulini.md) | [Workspace Rules](../AGENTS.md)

<!-- srx:sync:start:design_index_stats -->
* **Total Tool Dossiers:** 648 (7 manual source-level audits + 641 track dossiers)
* **Verdict Breakdown:** `Supersede`: 259 | `Foundation`: 65 | `Interop`: 252 | `Disqualified`: 72
* **Roadmap Partition:** `38 + 3 + 0 + 3 = 44` crates (`v0.1.0` through `v1.0.0`)
* **Core Artifacts:** 15 principles | 10 crate specs | 20 ADRs | 20 feature docs (16 subsystem) | 223 papers
<!-- srx:sync:end:design_index_stats -->

> [!NOTE]
> **Release honesty (`VERSION 0.0.1`):** This specification governs public language across `0.0.1` design work and future releases. All runtime memory, token, and cold-start figures stay `Target Budget (Unmeasured)` until `v0.1.0` binaries pass shared-hardware tests.

---

## Overview

This document serves as the canonical Narrative Kernel for the Sharbh Trinity: **Sharbh** (`SHAR-buh`), **Shulni** (`SHOOL-nee`), and **Prangri** (`PRAHN-gree`). It governs public wording, pronunciation, origin framing, visual registers, and honesty rules across `README.md`, `sharbh.dev`, `brand/social/`, factual press boilerplate, and sibling repository front doors.

This document defines the **Six-Document Strategic Split**. It delegates commercial pricing, growth channels, wire contracts, proof gates, and visual tokens to dedicated owners. It also obeys [Venture Readiness](./venture.md) `M0` rules: it defines factual boilerplate and release-gated copy rules, with zero promotional campaigns or pitch decks during `M0`.

| Document | Single-Source Scope |
| :--- | :--- |
| [sharbh.md](./sharbh.md) | Technical concept, 16-track architecture, idle-RAM budgets, and local threat model. |
| [gtm.md](./gtm.md) | Acquisition channels, product-led growth loop, and 16-track displacement matrix. |
| [platforms.md](./platforms.md) | Wire contracts, `TUF` and `DSSE` manifest trust, and six-origin isolation. |
| [business.md](./business.md) | `Apache-2.0` vs. commercial boundary, pricing bands, pilot credit, and legal setup. |
| [venture.md](./venture.md) | Trinity `90/10` priority, `M0`–`M4` proof gates, and bus-factor controls. |
| `narrative.md` (this doc) | Spine, headline order, phonetics, cultural airlock, visual registers, and copy projection. |

---

## The Problem

Five concrete defects weaken public comprehension and trust across Sharbh front doors today:

1. **Specification prose fails the five-second test:** `README.md` omits the words *editor* and *workspace* above the fold. New readers hit crate counts and kernel terms before a plain product statement.
2. **Visual and tone conflict:** Mythic oil banners with volcanoes, fire, and skull garlands appear beside calm safety copy. Regulated enterprise buyers and mainstream press reject harsh imagery on default links and profile cards.
3. **Esoteric leaks and legal trademark limits:** Current front doors print esoteric terms (`Dakshinacara`, `Vamacara`, `Aghora`, `Ugra-Shulini`, `Maha-Pratyangira`, `Sharabheshwara`). [Sovereignty](./sovereignty.md) documents Juniper `SRX` Nice Class 9 and 42 trademarks, deity-name trademark risk under India Trade Marks Act Section 9(2)(b), and US copyright limits on AI-generated raster art.
4. **Live factual contradictions across surfaces:**
   * `README.md` calls Prangri a pure-Rust GPU GUI toolkit, which contradicts `prangri/adr/0003-shulni-exclusive.md` (Shulni-exclusive `.sn` toolkit).
   * `shulni/README.md` and `prangri/README.md` show `MIT` badges despite `Apache-2.0` license files.
   * `sharbh.dev` (`crates/srx-site/src/routes.rs`) draws three equal `33/33/33` Trinity cards instead of `90/10`.
   * `README.md` and `routes.rs` show live `app.sharbh.dev` launch buttons despite the `design/portal.md` rule and the Cloudflare Zero Trust wall.
5. **Pre-binary credibility cliff at `0.0.1`:** `README.md` labels `cargo xtask docs check` as `Quick Start`. Unqualified budget numbers invite dismissal when readers find no downloadable `v0.1.0` installer.

---

## Goals

* **Five-second clarity:** State what Sharbh is and what risk it stops within ten words above the fold on every front door.
* **Four concentric audiences:** Serve everyday developers, self-hosters/students/prompt-first builders, general tech readers/press, and security leaders from one layered source.
* **Honest `90/10` Trinity arc:** Keep Sharbh as the `90%` Act-1 core and frame Shulni and Prangri as an optional, stop-loss-gated Act-2 edge horizon.
* **Global cultural accessibility:** Pair every coined name with a phonetic guide and plain-English subtitle; quarantine esoteric terms to iconography archives.
* **Two-Ledger Present Tense:** Route all four audiences to shipped `0.0.1` proof artifacts today while tagging `v0.1.0` figures as pre-registered targets.
* **Safe visual registers:** Enforce Register A geometric vectors on default front doors, enterprise, press, and OpenGraph cards; restrict Register B oil art to framed lore, community, and arcade lanes.
* **Zero drift across docs:** Reconcile `prangri` `ADR-0003`, per-repo licenses, `90/10` web cards, and `app.sharbh.dev` labels through one repository update plan.

## Non-Goals

* Do not duplicate pricing (`business.md`), growth channels (`gtm.md`), proof thresholds (`venture.md`), or color tokens (`brand/DESIGN.md`).
* Do not launch promotional campaigns, pitch decks, or `POST` intake backends during `M0` (`venture.md`).
* Do not build a custom narrative manifest parser (`.srx/narrative.toml` or `brand/narrative.yaml`) during `M0`.
* Do not present unmeasured memory, latency, or token targets as measured benchmark results.
* Do not promote `SRX` as a consumer brand name, register deity names as trademarks, or claim US copyright over AI-generated raster art.
* Do not rewrite `sharbh`, `shulni`, or `prangri` copy inside this specification step before review.

## Open Questions

* **OQ-N1 (`SRX` prefix clearance):** Await counsel review under `OQ-S3` in [sovereignty.md](./sovereignty.md). If rejected before `v0.1.0`, execute a prefix rename and update canonical copy atoms.
* **OQ-N2 (`/press/` route activation):** Gate a standalone `sharbh.dev/press/` page and downloadable media kit behind `M1` measured CLI proof per [venture.md](./venture.md).

## Critical User Journeys (CUJs)

### CUJ 1: Everyday Developer Scans `README.md` or `sharbh.dev`

* **Given:** A VS Code, Cursor, or terminal developer opens the repository for the first time.
* **When:** The developer reads the first screen for 30 seconds.
* **Then:** The developer reads the 10-word category headline, `"Calm Power, Owned Locally"`, shipped `0.0.1` proofs, and accurate `v0.1.0` target labels with zero unexplained jargon.

### CUJ 2: Student or Edge Builder Explores Today and Act 2

* **Given:** A prompt-first builder or Raspberry Pi hobbyist wants safe local tools without vendor accounts.
* **When:** The builder visits the `0.0.1` proof ledger and the Act-2 edge section.
* **Then:** The builder launches shipped `0.0.1` artifacts (`CEDAR: BREACH`, `srx-font`, pure-Rust checks) and reads exact `G0`/`G2`/`G14` stop-loss terms for Shulni and Prangri.

### CUJ 3: Journalist or General Reader Verifies Name and Story

* **Given:** A tech writer prepares a brief on local AI containment and sees the name `Sharbh`.
* **When:** The writer checks the `M0` factual boilerplate and cultural airlock.
* **Then:** The writer gets `SHAR-buh` phonetics, a one-paragraph universal origin fable, Register A geometric assets, and accurate sole `Apache-2.0` Trinity license facts (plus `LLVM-exception` on `sn-base`).

### CUJ 4: CISO or Lead Audits Brand Safety and Honesty

* **Given:** A security leader inspects shared LinkedIn links and repository claims for a regulated team.
* **When:** The leader opens default OpenGraph previews and the evidence ledger.
* **Then:** Default cards display clean geometric vectors (no volcanic or skull imagery), zero unmeasured claims appear as facts, and Track B archival rules read openly.

---

## Technical Plan (Architecture)

### 1. Central Spine, Category Anchor, and Cultural Airlock

Every front door displays one mandatory 10-word category and containment headline above the fold:

> **Local pure-Rust workspace that isolates and verifies AI code agents.**

The emotional sub-tagline sits directly beneath it: **"Calm Power, Owned Locally."**

A **3-Stage Cultural Airlock** protects five-second clarity while it preserves project identity:

* **Stage 1 (Three seconds — front doors):** Show the plain-English role, pronunciation, and license. Include zero Sanskrit or deity terms.
* **Stage 2 (One paragraph — About and Origin section):** Tell the zero-prerequisite *Linga Purana* fable. *One ancient fable tells of a calm winged form called Sharabha that gave steady counsel first and restrained unchecked fury only when anger threatened harm. Sharbh applies that same rule to AI code agents: fast parallel workers under one calm, predictable kernel.* Do not assume readers know `Narasimha`.
* **Stage 3 (Deep iconography canon):** Keep art-historical details, iconography terms, and legacy aliases solely inside [Iconography](../brand/ICONOGRAPHY.md), [Brand System](../brand/DESIGN.md), and `brand/tokens.toml`.

| Name | Pronunciation | Subtitle (First Mention) | License | Scope and Trademark Rule |
| :--- | :--- | :--- | :--- | :--- |
| **Sharbh** | `SHAR-buh` | Local workspace for isolated code agents | `Apache-2.0` (core) | Act-1 `90%` core; coined mark only (no deity trademark). |
| **Shulni** | `SHOOL-nee` | Low-memory edge systems language (`.sn`) | `Apache-2.0` (`sn-base`: `LLVM-exception`) | Act-2 gated R&D; coined mark only. |
| **Prangri** | `PRAHN-gree` | Shulni-exclusive low-memory UI toolkit (`pn`) | `Apache-2.0` | Act-2 gated R&D per `prangri/adr/0003-shulni-exclusive.md`. |
| `srx` / `srxd` | Tech prefix only | CLI binary and local daemon prefix | `Apache-2.0` | Never promote `SRX` as a consumer brand (Juniper overlap, `OQ-S3`). |

* **Two-Zone Terminology Boundary:** Zone 1 (all front doors, social cards, and press text) forbids `Vamacara`, `Dakshinacara`, `Aghora`, `Sharabheshwara`, `Kampaharesvara`, `Ugra-Shulini`, `Maha-Pratyangira`, `Mundamala`, public `Shulini` spelling, `pg`, `prx`, and consumer `SRX` branding. Zone 2 (`brand/ICONOGRAPHY.md`, `brand/DESIGN.md`, `brand/tokens.toml`) keeps legacy references intact.
* **IP anchor:** Tie ownership statements solely to first-party geometric vector marks (`mark.svg`, `mono.svg`, `srx-icons`), never AI-generated raster images ([Sovereignty](./sovereignty.md)).

### 2. Concentric Four-Audience Ladder and Persona Crosswalk

One **3-Rung Zoom Ladder** lets every audience read at the right depth on `0 B` JavaScript HTML (`<details>`):

```mermaid
flowchart LR
    R0["Rung 0: Human Fact (0 jargon)"] --> R1["Rung 1: Practical Delta (builder view)"]
    R1 --> R2["Rung 2: Kernel Proof (spec link)"]
    R0 -. "Front doors and press" .-> A3["Public and Press"]
    R1 -. "README and docs" .-> A1["Developers and Builders"]
    R2 -. "Expand details tag" .-> A4["CISOs and Leads"]
```

| Audience | `/learn/` Track | [GTM](./gtm.md) ICP | Default Rung | First 30-Second `0.0.1` Artifact |
| :--- | :--- | :--- | :--- | :--- |
| Everyday developers | `/learn/developer/` | Solo Staff Engineer | Rung 1 | `README.md`, `budgets-dark.svg`, and feature matrix |
| Self-hosters, students, prompt-first builders, edge tinkerers | `/learn/intern/` | Fleet Operator / Edge | Rung 0 to 1 | `CEDAR: BREACH` trainer and `srx-font` suite |
| General tech readers and press | `/learn/intern/` | Non-buyer reader | Rung 0 | `M0` boilerplate, origin fable, and Register A marks |
| CISOs, leads, and Rust contributors | `/learn/architect/`, `/learn/manager/` | Enterprise / Maintainer | Rung 2 | `648`-tool audit, `219` papers, `cargo xtask validate` |

### 3. The 90/10 Trinity Arc and Stop-Loss Resilience

* **Act 1 (`90%` — permanent stable Rust core):** Sharbh leads every top screen. Surface order stays core-first: **Desktop, Terminal UI, and CLI** lead; **Mobile, Web, and TV** (team status wallboard, never code on a TV) sit under *"Beyond the Desk."*
* **Act 2 (`10%` — Falsifiable Labs Contract):** Act 1 reads complete if Act 2 disappears. Frame Act 2 as an optional experiment: *"Test how lightweight craft scales down to low-cost `512 MiB` boards (such as a `$15`-class Raspberry Pi Zero 2 W) and `520 KiB` `RP2350` microcontrollers."* Keep `shulni` ([SharbhDev/shulni](https://github.com/SharbhDev/shulni), pointer [shulini.md](./shulini.md)) and `prangri` ([SharbhDev/prangri](https://github.com/SharbhDev/prangri), pointer [gui.md](./gui.md)) linked by HTTPS URLs only.
* **Current gate status:** `G0`, `G2`, and `G14` all report `Blocked_MissingPrereq` today (`crates/srx-xtask/src/sn.rs`).

| Track B State | Narrative Copy Rule | Visual Surface Rule |
| :--- | :--- | :--- |
| Both active (gated R&D) | Show `90/10` Sharbh core plus gated Act-2 horizon. | Solo `mark.svg` on defaults; Trinity banner in Labs only. |
| `G14` fired (Prangri archived) | State `srx-sbc` stopped at its public gate; keep `srx-tui`. | Remove Prangri card; keep Sharbh plus Shulni Labs note. |
| `G0`/`G2` fired (Shulni paused) | State Shulni paused; note **Prangri `ADR-0003` transitive impact**. | Remove Act-2 dual cards until Prangri names a new host. |
| Full Track B archived | Publish public kill-switch receipt; frame Track A as whole product. | Revert `trinity-banner.jpg`/`og-trinity` to solo `mark.svg`/`og-sharbh`. |

### 4. Evidence Honesty Ledger (`0.0.1` vs. `v0.1.0`)

Sharbh uses the **Two-Ledger Present Tense** so every audience gets verifiable truth at `0.0.1`:

| Bucket | Status Label | Exact Examples and Guardrails |
| :--- | :--- | :--- |
| **Ledger A (`shipped_0_0_1`)** | Built and verifiable today | `CEDAR: BREACH` trainer, `0 B` non-arcade JS `sharbh.dev`, `Apache-2.0` `srx-font`, `648`-tool audit, `219` papers, `cargo xtask validate`. |
| **Access-Gated Preview** | Live Preview (Access-Gated) | `app.sharbh.dev` behind Cloudflare Zero Trust Access (no public login claim before `v0.3.0`, matching [portal.md](./portal.md)). |
| **Ledger B (`budget_v0_1_0`)** | Target Budget (`Unmeasured`) | `<50 MB` `srxd`, `<15 MB` `srx-pty`, `<= 180 MiB` `srx-ui` PSS, `<1k`-token base prompt. Never print as measured results. |

* **Rule:** Ban `Quick Start` as a heading for `cargo xtask docs check`. Label it **Verify Locally**.
* **Stage promotion (`M0` to `M4`):** `M0` (`0.0.1` blueprint, Ledger A + factual boilerplate) -> `M1` (`0.0.x` CLI pilot, CLI numbers move to Measured) -> `0.1.0-alpha.N` -> `M2` (`v0.1.0` GA, Desktop numbers move to Measured; press kits open) -> `v0.3.0` (public `app.sharbh.dev` web CTA).

### 5. Dual-Register STE-100 Voice, Visual Surface Contract, and Translation Table

* **Dual-Register Voice:** All in-repo docs, CLI text, and UI labels obey strict `ASD-STE100 Issue 9` (*Aerospace Flight-Manual Minimalism*). Pair every public `ASD-STE100` mention with its benefit: *"unambiguous plain English for aviation manuals and reliable human or AI instructions."* Off-repo talks and interviews adapt into natural plain speech while keeping exact facts and phonetic guides.
* **Eight Sharbh Flight Rules** (each `<= 12` words):
  1. An agent never holds a key it does not need.
  2. Hidden tests stay outside every agent workspace.
  3. Every edit receives a turn snapshot before the next step.
  4. Policy checks block unsafe actions before execution.
  5. Local work runs offline with zero vendor accounts.
  6. Unmeasured numbers carry a target label until tests run.
  7. Every failed experiment ends at its public kill-switch.
  8. Core code stays open with zero telemetry by default.
* **Two-Tier Visual Surface Contract:**
  * **Register A (`Calm` — default everywhere):** Geometric vector marks (`mark.svg`, `mono.svg`) and clean UI/topology/budget SVGs on `README.md` top screen, `sharbh.dev`, LinkedIn, press links, and default OpenGraph cards.
  * **Register B (`Power` — opt-in showcase only):** Mythic dark-oil artwork (`hero.jpg`, `face.jpg`, `trinity-banner.jpg`) strictly inside framed origin-story, community lore, and arcade lanes.
* **Mass Plain-English Translation Table** (Layers 1–2 ban left-column jargon; Layers 3–4 add `<= 8`-word inline definitions; CISO terms stay in [business.md](./business.md)):

| Internal Term | Mass Plain-English Equivalent (Layers 1–2) |
| :--- | :--- |
| `ADE` | Local workspace for AI code agents |
| `idle-RSS` / `PSS` / `VmRSS` | Memory used while open with no task |
| `Electron bloat` | Desktop apps that embed a full web browser |
| `Cedar` + `cvc5` | Rule gate checked by math before work starts |
| `ScopedReverseProxy` / `CAS` | Local key vault / instant per-turn file undo |
| `srx-oracle` holdouts | Hidden acceptance tests agents cannot read |
| `copyleft` | License that requires derivative code to stay open |
| `Track A` / `Track B` / `SBC` | Core Rust app / optional edge labs / `$15`-class board |

### 6. Downstream Surface Governance and Copy Blueprints

```mermaid
flowchart TD
    N["design/narrative.md (Narrative Kernel)"] --> R["README.md (Layer 1-2)"]
    N --> W["sharbh.dev (srx-site, 0 B non-arcade JS)"]
    N --> S["brand/social/ (Register A defaults)"]
    N --> P["M0 Boilerplate (future /press/ at M1)"]
    N -. "Cross-repo PR" .-> E["shulni and prangri READMEs"]
```

| Surface | Default Rung | Register | Word Cap | First-30s CTA | Sync Mechanism |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `README.md` | Rung 1 | A (B in origin) | `<= 120` above fold | Verify Locally / Docs | `srx:sync` + manual review |
| `sharbh.dev` | Rung 0 to 2 | A | `<= 40` hero | Drills / Docs / Preview | `srx-site` `ingest.rs` |
| `brand/social/` | Rung 0 | A default | `<= 25` card | `sharbh.dev` | Asset matrix review |
| `M0` boilerplate | Rung 0 | A | `<= 75` | Repo + `sharbh.dev` | Copy atoms below |
| `shulni` / `prangri` | Rung 1 | A | `<= 80` above fold | Submodule specs | Separate HTTPS repo PRs |

* **Canonical 10-word headline:** `Local pure-Rust workspace that isolates and verifies AI code agents.`
* **Canonical 25-word summary:** `Sharbh (SHAR-buh) is a local-first pure-Rust workspace that isolates AI code agents from secrets and unverified edits, across terminal, desktop, and CLI surfaces. MIT licensed.`
* **Canonical 75-word `M0` boilerplate:** `Sharbh (SHAR-buh) is an open-source, MIT-licensed workspace that runs, isolates, and verifies AI code agents on local hardware with zero accounts and zero telemetry by default. Calm Power, Owned Locally. At version 0.0.1, Sharbh ships architecture specifications, 648 tool audits, 219 verified papers, MIT fonts, and a static portal; v0.1.0 targets remain unmeasured. Optional Apache-2.0 Labs wings—Shulni (SHOOL-nee) and Prangri (PRAHN-gree)—test edge targets behind public stop-loss gates.`

### 7. Strategic Framework Delegation and Narrative Risk Register

Per [Venture Readiness](./venture.md), this playbook delegates standard frameworks to single-source owners and keeps only narrative-specific risks:

| Framework | Single-Source Owner | Residual Scope Here |
| :--- | :--- | :--- |
| `SWOT Analysis` | [sharbh.md](./sharbh.md), [business.md](./business.md) | `0.0.1` clarity vs. hype risk |
| `STRIDE Threat Model` | [sharbh.md](./sharbh.md), [sovereignty.md](./sovereignty.md) | Front-door spoofing and `SRX` collision |
| `Competitive Positioning & TCO` | [sharbh.md](./sharbh.md), [business.md](./business.md) | Anti-bloat and zero-account framing |
| `JTBD, Personas & Switching Costs` | [gtm.md](./gtm.md), [business.md](./business.md) | Four-audience `/learn/` crosswalk |
| `FMEA` & `GTM Strategy` | [gtm.md](./gtm.md), [business.md](./business.md) | Five narrative failure modes below |

| Narrative Risk | Severity | Likelihood | Detection Gate | Recovery |
| :--- | :--- | :--- | :--- | :--- |
| `0.0.1` vaporware backlash | High | High | Community feedback on launch posts | Enforce Two-Ledger labels and Verify Locally heading. |
| Visual brand-safety rejection | High | Medium | CISO or press review of OG cards | Lock Register A vectors on all default surfaces. |
| `SRX` or deity trademark claim | High | Medium | `OQ-S3` legal review ([sovereignty.md](./sovereignty.md)) | Use coined marks only; trigger `srx` prefix rename. |
| Track B `G2`/`G14` archival shock | Medium | High | `sn.rs` strict wave gate result | Apply 4-state playbook; highlight public kill-switch. |
| Downstream copy drift | Medium | High | `srx-docgen` + `srx-site` checks | Update `STYLE_STRICT_DOCS`, `PUBLIC_DOCS`, and PR checklist. |

---

## Alternatives Considered

### Alternative A: Equal Three-Pillar Trinity Narrative

* **Pros:** Gives `Sharbh`, `Shulni`, and `Prangri` equal visibility on front doors.
* **Cons:** Breaks `90/10` focus, raises scope-sprawl skepticism at `0.0.1`, and fails if a Track B stop-loss gate fires.
* **Reason for Rejection:** Rejected by author: `Sharbh` stays the `90%` Act-1 core, and `Shulni`/`Prangri` sit behind honesty-gated Act-2 rules.

### Alternative B: Fold Narrative Rules Into `design/gtm.md` §3

* **Pros:** Avoids a new file in `design/` and reduces index entries.
* **Cons:** Overloads `gtm.md` with phonetics, origin fable, visual registers, copy atoms, and stop-loss matrices needed across non-GTM surfaces.
* **Reason for Rejection:** Rejected by author: a lean standalone Narrative Kernel cleanly anchors all downstream surfaces inside the Six-Document Split.

### Alternative C: Machine-Readable Narrative Manifest (`.srx/narrative.toml` or `brand/narrative.yaml`) in `M0`

* **Pros:** Enables automated string substitution across `README.md` and `srx-site`.
* **Cons:** Adds parser and codegen work during `M0`, conflicting with [Venture Readiness](./venture.md) minimalism.
* **Reason for Rejection:** Rejected by author: use Phase-1 Markdown canon, `srx:sync` blocks, and `srx-docgen` lint rules first.

### Alternative D: Lead With `"Calm Power, Owned Locally"` or Replace It Entirely

* **Pros:** Emotional-first copy feels memorable; pure technical copy avoids metaphor.
* **Cons:** Emotional-first fails the five-second category test; pure technical copy loses the human thesis across broad audiences.
* **Reason for Rejection:** Rejected by author: lead with the 10-word category and containment headline, and keep `"Calm Power, Owned Locally"` as the sub-tagline.

### Alternative E: Keep Mythic Oil Art on Default Front Doors and OG Cards

* **Pros:** High visual drama and immediate mythic identity.
* **Cons:** Triggers enterprise CISO and HR brand-safety friction on default LinkedIn, press, and link previews.
* **Reason for Rejection:** Rejected by author: enforce Register A geometric vectors on defaults and keep Register B oil art inside framed lore, community, and arcade lanes.

### Alternative F: Strict `M0` Exclusion of General-Public and Builder Layers

* **Pros:** Avoids any `0.0.1` pre-binary expectation mismatch for non-core readers.
* **Cons:** Turns away students, tinkerers, and readers who can try shipped `0.0.1` proofs today.
* **Reason for Rejection:** Rejected by author: apply the Two-Ledger Present Tense so every audience lands on a shipped `0.0.1` artifact.

### Alternative G: Remove `app.sharbh.dev` CTA Until `v0.3.0` or Defer `90/10` Fixes

* **Pros:** Reduces immediate portal edits.
* **Cons:** Leaves live contradictions across `README.md`, `srx-site`, and `portal.md`.
* **Reason for Rejection:** Rejected by author: lock all four contradiction fixes into this document's Repository Wiring plan.

---

## Non-Functional Requirements

* **Style compliance:** All edits pass `cargo xtask docs check` (`STYLE_STRICT_DOCS`, `PUBLIC_DOCS`, `MERMAID_INVALID`, `DESIGN_INDEX_MISSING`) and `srx-lint` ASD-STE100 rules.
* **Portal weight:** `sharbh.dev` keeps `0 B` JavaScript on all non-arcade routes (`<details>` handles 3-Rung Zoom expansion).
* **Evidence accuracy:** Every unmeasured metric carries a `Target Budget (Unmeasured)` label until `M1`/`M2` proofs land.
* **Legal and IP safety:** Zero consumer `SRX` branding, zero deity-name trademark claims, and zero US copyright claims on AI-generated raster images ([Sovereignty](./sovereignty.md)).
* **Stop-loss resilience:** Act-2 removal leaves Act-1 prose, navigation, and brand marks structurally intact.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Playbook |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds the plain-English "rule gate checked by math" containment claim. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Grounds capability isolation in the 10-word headline and Flight Rules. |
| [`10.1109/TSE.2023.3267446`](https://doi.org/10.1109/TSE.2023.3267446) | `counter` | [agents](../research/agents.md) | Grounds honesty-gated Act-2 `Shulni` stop-loss framing versus permanent Track A Rust. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Grounds fail-safe defaults behind the zero-account, local-first Flight Rules. |

---

## Detailed Implementation Plan

This specification contains zero implementation code. Execute the file edits below inside a dedicated Git worktree under `~/Knowledge/worktrees/sharbh-narrative`.

### Target Files to Create or Modify

#### 1. `design/narrative.md` (Create)

* **Scope:** Canonical Narrative Kernel finalized from this draft.
* **Change:** Publish sections above with live `srx:sync` block `design_index_stats` and zero Zone-1 prohibited terms.

#### 2. `design/README.md` (Modify)

* **Scope:** Design directory index (`DESIGN_INDEX_MISSING` gate).
* **Change:** Add a row for `[narrative.md](./narrative.md)` that lists spine, phonetics, cultural airlock, visual registers, and copy projection.

#### 3. `design/business.md`, `design/venture.md`, and `design/gtm.md` (Modify)

* **Scope:** Strategic document split reconciliation.
* **Change:** Upgrade `Five-Document Scope Split` in `business.md` and `venture.md` to **Six-Document Scope Split** with `./narrative.md` rows. Update `gtm.md` §3 to delegate mass headlines, phonetics, origin fable, and visual registers to `./narrative.md`.

#### 4. `crates/srx-docgen/src/check.rs` and `crates/srx-docgen/tests/docgen.rs` (Modify)

* **Scope:** Automated style and Zone-1 front-door linting.
* **Change:** Add `"design/narrative.md"` to `PUBLIC_DOCS` and `STYLE_STRICT_DOCS`. Add a front-door lint rule that rejects Zone-1 esoteric terms and consumer `SRX` branding on `README.md` and `srx-site` front-door templates (excluding the Zone-1 denylist in `design/narrative.md`), with pass and fail unit tests in `docgen.rs`.

#### 5. `crates/srx-docgen/src/render.rs` (Modify)

* **Scope:** Generated index drawers and duplicate cleanup.
* **Change:** Add `design/narrative.md` entries to `readme_research_drawer` and `support_docs`. Delete duplicate `design/venture.md` entries at lines `36/42` and `82/88`.

#### 6. `crates/srx-site/src/ingest.rs` and `crates/srx-site/src/routes.rs` (Modify)

* **Scope:** `sharbh.dev` publication, `90/10` layout, Register A OG image, and Access-Gated Preview label.
* **Change:** Add `("narrative", "design/narrative.md")` to `load_guide_docs` in `ingest.rs`. In `routes.rs`, add `"Guide &middot; Narrative"` in `render_docs_hub`, change the `grid-3` (`33/33/33`) Trinity block (around lines `1656–1662`) to `90/10` layout weighting, relabel the `app.sharbh.dev` CTA (around line `1563`) as an Access-Gated Preview consistent with [portal.md](./portal.md), and point default `og:image` (around line `675`) to a Register A geometric asset.

#### 7. `.srx/ste-glossary.toml` (Modify)

* **Scope:** Project `ASD-STE100` Technical Names list.
* **Change:** Register `Calm Power`, `Sharabha`, `Narasimha`, `Sharbh Trinity`, `Sharbh Labs`, `Raspberry Pi`, `VS Code`, `Claude Code`, and `Electron`.

#### 8. `README.md` (Modify)

* **Scope:** Primary GitHub front door.
* **Change:** Apply the 10-word category headline plus `"Calm Power, Owned Locally"` sub-tagline, add `SHAR-buh` phonetics, correct Prangri wording to match `prangri/adr/0003-shulni-exclusive.md` and sole `Apache-2.0` Trinity licenses (`sn-base` adds `LLVM-exception`), rename `Quick Start` to **Verify Locally**, label `app.sharbh.dev` **Live Preview (Access-Gated)**, and place `hero.jpg`, `face.jpg`, and `trinity-banner.jpg` inside the framed origin-story section only.

#### 9. `brand/ICONOGRAPHY.md` and `brand/social/README.md` (Modify)

* **Scope:** Visual asset register tagging and typo fix.
* **Change:** Fix the `pg` to `pn` typo in `brand/ICONOGRAPHY.md` (line `45`). Label every asset in both files as **Register A (default front-door)** or **Register B (opt-in lore, community, and arcade)**.

#### 10. Cross-Repo Sibling Front Doors (External PRs)

* **Scope:** `https://github.com/SharbhDev/shulni` (`README.md`) and `https://github.com/SharbhDev/prangri` (`README.md`).
* **Change:** Remove Zone-1 esoteric terms (`Dakshinacara`, `Vamacara`, `Aghora`, `Ugra-Shulini`, `Maha-Pratyangira`), update stale `License-MIT` badges to `Apache-2.0`, and add canonical phonetics (`SHOOL-nee`, `PRAHN-gree`). Bump submodule pointers in a separate PR after merges land.

### Verification Plan

Run all checks inside `~/Knowledge/worktrees/sharbh-narrative` before commit:

* **Sync and doc checks:** `cargo xtask docs sync`, `cargo xtask docs check`, `cargo xtask track check`, and `cargo xtask validate`.
* **Unit tests:** `cargo test --manifest-path crates/srx-docgen/Cargo.toml` and `cargo test --manifest-path crates/srx-site/Cargo.toml`.
* **STE-100 lint:** Run `srx-lint` on `design/narrative.md` and `README.md`.
* **Pass criteria:** Zero `DESIGN_INDEX_MISSING`, `PUBLIC_JARGON`, `MERMAID_INVALID`, `SYNC_UNKNOWN_ID`, Zone-1 esoteric-term, or STE-100 errors. Confirm `sharbh.dev` non-arcade routes stay `0 B` JS and default `og:image` resolves to a Register A geometric file.
