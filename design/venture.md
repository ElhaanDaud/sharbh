# Sharbh, Prangri, and Shulni Venture Readiness and Organic Proof Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed (Ready for /egm-review)
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Concept Brief](./sharbh.md) | [Business Model](./business.md) | [GTM Strategy](./gtm.md) | [Dedicated Platforms](./platforms.md) | [Release Roadmap](./roadmap.md) | [Two-Track Pointer](./shulini.md) | [Web Platform](./portal.md) | [Core Principles](../principles/README.md) | [ADR Index](../adr/README.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0014](../adr/0014-platforms.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document defines the organic angel-investor readiness and proof-gate architecture for the **Sharbh Trinity**: **Sharbh**, **Prangri**, and **Shulni**. It complements [business.md](./business.md) without weakening Sharbh's default-alive, bootstrapped posture (`$1M–$20M ARR` target model, zero venture-capital dependency).

* **Sharbh** (*Local-First Pure-Rust Agentic Workspace & Policy Runtime*, `SharbhDev/sharbh`, `44` active `MIT` workspace crates across `36 + 3 + 1 + 4 = 44`) is the Act-1 adoption wedge. Principles `P-01` through `P-15` stay intact.
* **Commercial Pillar 1** (`SharbhDev/sharbh-enterprise`, codified in [business.md](./business.md) and reserved `adr/0015-commercial.md`) serves Chief Information Security Officers (`CISOs`) and Platform Engineering buyers. It deploys strictly as bring-your-own-cloud (`BYOC`) or self-hosted VPC software over open `MIT` seams.
* **Optional Pillar 2** (`SharbhDev/sharbh-hub` and `SharbhDev/sharbh-gateway`, [platforms.md](./platforms.md), [ADR-0014](../adr/0014-platforms.md)) activates post-`v0.1.0` GA with prepaid `metered`/`pack` routing and zero `BYOK` markup.
* **Sharbh Labs Submodules — `Prangri`** (`./prangri`, `SharbhDev/prangri`, pointers at [gui.md](./gui.md) and [renderer.md](./renderer.md), *Sub-32 MiB Edge & Embedded UI — Gated Act-2 R&D*) and **`Shulni`** (`./shulni`, `SharbhDev/shulni`, pointer at [shulini.md](./shulini.md), *Systems & AI Language — Gated Act-2 R&D*) stay subordinated at 90/10 visual hierarchy. Track A keeps zero Cargo dependency edges on both submodules, and [ADR-0009](../adr/0009-shulini.md) stop-loss gates (`G0`, `G2`, `G14`) govern advancement.

### Five-Document Strategic Split

This document owns angel-readiness sequencing, 90/10 Trinity framing, signed proof receipts, and anti-vanity pull gates. It does not duplicate pricing sheets or wire specs.

| Document | Single-Source Scope |
| :--- | :--- |
| [sharbh.md](./sharbh.md) | Technical concept: `16`-track architecture, idle-RSS targets, dossier verdicts, and workstation threat model. |
| [gtm.md](./gtm.md) | PLG flywheel, acquisition channels, `16`-track displacement matrix, and `0.0.1` no-claimed-revenue rule. |
| [platforms.md](./platforms.md) | Wire contracts, `TUF` + `DSSE v1 PAE Ed25519` trust, `ZdrAssurance`, and six-origin isolation (`ADR-0014`). |
| [business.md](./business.md) | Two-pillar revenue model, `MIT` vs. paid boundary, `$15k–$50k` pilot terms, pricing bands, `ADR-0015`, and risk frameworks. |
| `venture.md` (this doc) | Organic angel-investor attractiveness, 90/10 Trinity submodule framing, `design/proofs.yaml`, non-`SKIP` gates, and `M0`–`M4` pull targets. |

---

## The Problem

Five diligence gaps remain open on `origin/main` (`b2e52900`, `44` active workspace crates, `11` excluded `srx-*` crates, `632` tool dossiers, `14` accepted ADRs) even after [business.md](./business.md) and [gtm.md](./gtm.md) landed:

1. **No angel-readiness thesis across the Trinity:** [business.md](./business.md) states zero venture-capital dependency, yet gives technical angels no structured milestone proof thesis uniting `Sharbh`, `Prangri`, and `Shulni`.
2. **Three-repo scope-sprawl perception:** Running `Sharbh` (`44` crates), `Prangri` (custom GUI toolkit), and `Shulni` (custom systems language) in parallel risks solo-founder focus objections unless a 90/10 hierarchy, CI `0`-edge isolation badge, and explicit Track A Rust permanence guarantee stay visible.
3. **Skipped Wave 0 stop-loss gates:** `crates/srx-xtask/src/sn.rs` still skips `G0`, `G2`, and `G14` checks when hardware, cross-compilers, or local models are absent instead of failing non-zero under strict flags.
4. **Missing proof ledger and portal routes:** `sharbh.dev` (`crates/srx-site/src/routes.rs`) lacks `/benchmarks/`, `/enterprise/`, and `/labs/` routes backed by one `SSHSIG`-signed YAML receipt ledger (`design/proofs.yaml`).
5. **Stubbed policy reload and missing TLV reservation:** `PolicyEngine::reload_bundle` (`crates/srx-policy/src/engine.rs`) still returns `Ok(())` as a no-op stub, and `RpcEnvelope::ext_bytes` (`crates/srx-proto/src/codec.rs`) lacks a reserved optional commercial TLV range (`0x0080..=0x00BF`).

---

## Goals

* **90/10 Trinity subordination with zero rename:** Keep `Sharbh`, `Prangri`, and `Shulni` names intact with plain-English category subtitles. Present `Sharbh` as the primary Act-1 product and `Prangri`/`Shulni` submodules as `Sharbh Labs` stop-loss-gated Act-2 R&D call options.
* **Permanent Track A pure Rust and strict `ADR-0009` gates:** Ban Wave 1–3 rewrites of Track A host security crates (`srxd`, `srx-kernel`, `srx-sandbox`, `srx-pty`, `srx-mobile`) into `.sn` per `P-11` ([language.md](../principles/language.md)). Freeze Wave 1–4 Track B code growth until `M1` ships and Wave 0 runs with `--require-hardware` and `--require-models` (zero `SKIP`). Publish signed `M4` `G0`/`G2`/`G14` receipts or public archival postmortems.
* **Aligned `ADR-0010` freeze and `ADR-0015` open-core boundary:** Freeze [ADR-0010](../adr/0010-pqc.md) PQC off the Act-1 critical path until post-`v0.1.0`. Align optional commercial FIPS 140-3 builds with [business.md](./business.md) (`SharbhDev/sharbh-enterprise`, reserved `adr/0015-commercial.md`, `TRADEMARKS.md`, pure `MIT` DCO-only core).
* **Single-source signed proof pipeline (`design/proofs.yaml`):** Verify every `Measured` receipt against `.srx/allowed_signers` (`SSHSIG`). Render `/benchmarks/`, `/enterprise/`, and `/labs/` on `sharbh.dev` within `verify.rs` limits (`0 B` JS, `0 B` WASM, `script-src 'none'`).
* **Working open extension seams:** Replace the stubbed `PolicyEngine::reload_bundle` with `ArcSwap<PolicySet>`, shadow-mode counting (`shadow_would_forbid_total`), atomic rollback, and `srx-audit.db` / `srx doctor --json` metadata. Reserve optional `RpcEnvelope::ext_bytes` `u16` TLV range `0x0080..=0x00BF` with `flags = 0`.
* **CLI-first `M1` wedge aligned with `business.md` Phase 0:** Ship Checkpoint `0C` (`19` crates: CLI/TUI, OS sandbox, `Cedar` policy, guest-agent wrapper, `srx-verify` seams) on macOS and Linux ahead of full `36`-crate `v0.1.0` GA. Pull `ADEMark` forward from `v1.0.0` to `M1`.
* **Anti-vanity organic pull targets (`M0`–`M4`):**
  * `M0`: Zero due-diligence contradictions on a 90-second inspection.
  * `M1` (`v0.1.0-alpha.1` + `ADEMark` Drop #1): `>= 500` unique signed downloads and `>= 10` external issues/PRs in 30 days; `>= 3` inbound angel/operator intros. Pivot at 60 days (`< 100` downloads or `< 3` issues) to standalone `srx-proxy` + `srx-tui`.
  * `M2` (`v0.1.0` GA + CVE/`srx-oracle` Drop #2): `>= 2,000` downloads, `>= 25` external reporters, and `>= 5` qualified CISO pilot requests (`>= 50` seats) in 60 days. Pivot at 90 days (`0` pilot requests) to 15 CISO budget interviews.
  * `M3` (Act-1 Pilots + Drop #3): `>= 2` active design partners in 90 days, `>= 1` paid annual contract (`$25k–$50k+` ACV, matching [business.md](./business.md) `$15k–$50k` pilot credit), and `>= 1` warm lead-angel diligence loop.
  * `M4` (Track B Wave 0 + Drops #4–#5): Strict `ADR-0009` execution on signed `G14`, `G0`, and `G2` receipts (`G14` fail archives `srx-sbc`; `G2` fail retains the patch harness for Rust; two slips pause Track B).

---

## Non-Goals

* Do not require venture-capital funding to survive; keep Sharbh default-alive under [business.md](./business.md).
* Do not move any committed `MIT` crate behind a commercial paywall or add a CLA to `SharbhDev/sharbh`.
* Do not rename `Sharbh`, `Prangri`, or `Shulni`, and do not remove the `prangri` or `shulni` Git submodules.
* Do not duplicate [business.md](./business.md) pricing sheets or [platforms.md](./platforms.md) wire specs inside this document.
* Do not run client-side JavaScript, WASM trackers, cookies, Web Storage, or phone-home telemetry inside `srx` or on `sharbh.dev`.
* Do not launch Year-1 vendor-hosted multi-tenant SaaS or managed `Firecracker` fleets.
* Do not author pitch decks, hype marketing copy, or vanity star-growth campaigns.
* Do not build a pure-HTML `POST` intake backend or edit `_headers` `form-action` during `M0`.

---

## Open Questions

None for this document. All six `/egm-brainstorm` strategy decisions are locked and reconciled with `origin/main` (`b2e52900`):

1. **90/10 `Sharbh Labs` submodule framing and CLI-first `M1` wedge:** Keep `prangri` and `shulni` submodules subordinated with a CI `0`-edge badge; ship the macOS/Linux CLI/TUI + `Cedar` proxy wedge first.
2. **Track A Rust permanence:** Ban Wave 1–3 rewrites of Track A host crates into `.sn` in [ADR-0009](../adr/0009-shulini.md) and `shulni/design/shulni.md`.
3. **Track B freeze and `M4` publicity:** Freeze Wave 1–4 Track B expansion pending non-`SKIP` Wave 0 runs; publish signed `M4` receipts or public stop-loss archival after `M1`/`M2` clear.
4. **Pure `MIT` two-repo split:** Keep `SharbhDev/sharbh` pure `MIT` (DCO-only) with `TRADEMARKS.md`; isolate Pillar 1 commercial code in `SharbhDev/sharbh-enterprise` (reserved `adr/0015-commercial.md`, matching [business.md](./business.md)).
5. **FIPS 140-3 and `ADR-0010` freeze:** Decouple optional commercial FIPS 140-3 builds in `sharbh-enterprise` and freeze [ADR-0010](../adr/0010-pqc.md) PQC until post-`v0.1.0`.
6. **Zero-backend `M0` intake:** Ship static `/enterprise/` with a copyable YAML charter, `mailto:pilots@sharbh.dev?subject=[sharbh-enterprise-ciso]`, and external link (`0 B` JS, zero `_headers` edits).

Commercial pricing and AWS Marketplace contract questions (`OQ-B1`–`OQ-B3`) stay owned by [business.md](./business.md).

---

## Critical User Journeys (CUJs)

### CUJ 1: Technical Angel 90-Second Due Diligence (`M0`–`M1`)

* **Given:** A technical angel visits `SharbhDev/sharbh` on GitHub or opens `https://sharbh.dev/`.
* **When:** The angel inspects the workspace strip, runs one pure-Rust check command (`cargo xtask docs check`), opens `/benchmarks/`, and checks `/enterprise/` and `/labs/`.
* **Then:**
  * The command exits `0` with exact synced counts (`44` active crates, `11` excluded `srx-*` crates, `632` dossiers, `14` ADRs).
  * A CI-verified `0 cargo tree edges` badge proves Track A has zero dependency on `./prangri` or `./shulni`.
  * `/benchmarks/` renders only `SSHSIG`-verified `Measured — <sha>` entries or explicit `Target Ceiling` entries, and `/enterprise/` explains the `N = 1` `MIT` vs. `N = Fleet` BYOC boundary clearly.

### CUJ 2: Enterprise CISO Evaluates `MIT` Core and Converts to Pilot (`M2`–`M3`)

* **Given:** A CISO evaluates coding-agent governance across `50+` laptops inside a compliance-bound repository.
* **When:** The CISO runs `srx doctor --audit-existing` and the reproducible CVE replay demo locally, downloads the `/enterprise/` security packet, and starts a `90-day` pilot charter (`$15k–$50k`, `100%` creditable per [business.md](./business.md)).
* **Then:**
  * Local evaluation completes with zero accounts, zero cloud indexing, and verified `Cedar` confinement.
  * Signed `OrgMdm` bundles hot-reload via `PolicyEngine::reload_bundle`, emit `policy_bundle_digest`, `org_key_id`, and `shadow_would_forbid_total`, and export only `K-INV-12`-scrubbed Merkle roots and `DSSE` receipts (zero source code or prompts).

### CUJ 3: Developer Disconnects Enterprise Control Plane Without Lock-In (`P-01`/`P-08`)

* **Given:** A workstation runs `srxd` with a pinned `ConfigLayer::OrgMdm` TTL bundle from `sharbh-enterprise`.
* **When:** The workstation loses network access or exits the commercial contract.
* **Then:**
  * While the cached bundle TTL stays valid, `srxd` stays fail-closed offline without breaking local workflows.
  * After an operator clears the `OrgMdm` bundle, `srxd` returns cleanly to `Local-Full` `MIT` defaults with zero SQLite schema rollback.

### CUJ 4: Maintainer Runs Non-`SKIP` `M4` Submodule Gate and Enforces Stop-Loss

* **Given:** `M1` and `M2` have cleared, and `./prangri` and `./shulni` are initialized with Wave 1–4 expansion frozen under [ADR-0009](../adr/0009-shulini.md).
* **When:** The maintainer runs `cargo xtask sn probe --require-hardware` (`G14`, `G0`) and `cargo xtask sn bench --require-models` (`G2`).
* **Then:**
  * Both commands fail non-zero on missing hardware, compilers, or local models instead of printing `SKIP:`.
  * Completed runs emit `SSHSIG`-signed receipts into `design/proofs.yaml` for `sharbh.dev/labs/`.
  * If `G14` or `G2` fails its threshold, the maintainer executes the documented stop-loss (`G14` archives `srx-sbc`; `G2` retains the patch harness for Rust) and publishes the signed postmortem.

---

## Technical Plan (Architecture)

### 1. Trinity Topology and Open-Core Boundary (Extending `ADR-0015`)

This topology unites the `origin/main` submodule layout (`./prangri`, `./shulni`), the Pillar 1 commercial split ([business.md](./business.md), reserved `adr/0015-commercial.md`), and the optional Pillar 2 sibling repos ([platforms.md](./platforms.md), [ADR-0014](../adr/0014-platforms.md)).

```mermaid
flowchart TD
    subgraph MIT["SharbhDev/sharbh (MIT, DCO-Only, TRADEMARKS.md)"]
        Core["Act-1 Core: 44 Active Workspace Crates + 11 Excluded Tools"]
        Seams["Open Seams: OrgMdm, DSSE Receipts, ext_bytes TLV 0x0080..=0x00BF, TelemetrySink"]
        Core --> Seams
    end

    subgraph LABS["Sharbh Labs Submodules (Excluded, 0 cargo tree edges)"]
        Prangri["./prangri (SharbhDev/prangri) — G14 Stop-Loss Gate"]
        Shulni["./shulni (SharbhDev/shulni) — G0 and G2 Stop-Loss Gates"]
    end

    subgraph P1["Pillar 1: SharbhDev/sharbh-enterprise (Private BYOC)"]
        Control["srx-control: OrgMdm Fleet Compiler, cvc5 Proofs, Zero-Knowledge DSSE Warehouse"]
        Mirror["srx-mirror + Optional FIPS 140-3 Build + HA Relay + Cluster Scheduler"]
    end

    subgraph P2["Pillar 2: Opt-In MIT Sibling Repos (ADR-0014, Post-v0.1.0 GA)"]
        Hub["SharbhDev/sharbh-hub (Static TUF + DSSE Catalog)"]
        Gw["SharbhDev/sharbh-gateway (Prepaid metered/pack Routing)"]
    end

    MIT -. "CI enforces 0 Cargo edges" .-> LABS
    Seams --> Control
    Seams --> Mirror
    Core -. "Opt-in online only" .-> Hub
    Core -. "Opt-in online only" .-> Gw
```

| Layer | Repository | License | Angel-Thesis Role |
| :--- | :--- | :--- | :--- |
| **Act-1 Core (`N = 1` host)** | `SharbhDev/sharbh` (`44` active crates) | `MIT` (DCO-only) | Bottom-up developer adoption wedge (`CLI`/`TUI` + `Cedar` proxy first). |
| **Commercial Pillar 1 (`N = Fleet`)** | `SharbhDev/sharbh-enterprise` (private) | Commercial MSA | Primary high-margin BYOC revenue engine (`85%+` gross margin target). |
| **Optional Pillar 2** | `sharbh-hub`, `sharbh-gateway` | `MIT` (post-`v0.1.0` GA) | Convenience catalog and prepaid routing with zero `BYOK` markup. |
| **`Sharbh Labs` (`Prangri`)** | `./prangri` (`SharbhDev/prangri` submodule) | `MIT` (excluded) | Sub-32 MiB SBC/embedded UI call option (`G14` stop-loss gated). |
| **`Sharbh Labs` (`Shulni`)** | `./shulni` (`SharbhDev/shulni` submodule) | `MIT` (excluded) | Systems/AI language call option (`G0`/`G2` stop-loss gated). |

### 2. Open Runtime Seams Extending [business.md](./business.md)

* **`OrgMdm` hot reload and observability:** Extend `FsMdmPolicyLoader` (`crates/srx-kernel/src/mdm.rs`) and replace the no-op `PolicyEngine::reload_bundle` stub (`crates/srx-policy/src/engine.rs`) with `ArcSwap<PolicySet>` staging, `TrustRoot` signature verification, anti-rollback epoch checks, shadow-mode evaluation (`shadow_would_forbid_total`), and atomic rollback to the previous-known-good bundle digest. Emit `policy_bundle_digest`, `policy_bundle_version`, `org_key_id`, shadow counters, and rollback receipts to `srx-audit.db` and `srx doctor --json`.
* **Forward-compatible IPC TLV range:** Reserve `u16` tag range `0x0080..=0x00BF` inside `RpcEnvelope::ext_bytes` (`crates/srx-proto/src/codec.rs`, `ExtTlvEntry`). Commercial control-plane metadata uses `flags = 0` (never `EXT_TLV_MUST_UNDERSTAND` on local `MIT` hosts), so disconnecting `sharbh-enterprise` degrades cleanly to `Local-Full` `MIT` with zero SQLite `user_version` rollback.
* **Inverted zero-knowledge compliance warehouse:** Workstations keep source code and prompts local. Only opt-in, `K-INV-12`-scrubbed `srx-audit.db` Merkle roots, `DSSE`/`in-toto` `Bucket D` receipts, and scrubbed W3C `traceparent` metadata leave the host through `TelemetrySink`.

### 3. `Sharbh Labs` Submodule Governance (`Prangri` and `Shulni`)

* **Track A Rust permanence (`P-11`):** Amend [ADR-0009](../adr/0009-shulini.md) and `shulni/design/shulni.md` to ban Wave 1–3 rewrites of Track A host security crates (`srxd`, `srx-kernel`, `srx-sandbox`, `srx-pty`, `srx-mobile`) into `.sn`. Restrict `Prangri` and `Shulni` strictly to Edge, SBC, and MCU targets.
* **Wave 1–4 freeze and CI isolation:** Freeze Track B Wave 1–4 code growth until `M1` clears and Wave 0 executes without `SKIP`. Add a CI `cargo tree` `0`-edge check proving `srxd`, `srx`, `srx-policy`, and `srx-kernel` hold zero dependency edges on `prangri`, `shulni`, or `crates/srx-pqc-sys`.
* **Non-`SKIP` proof flags (`crates/srx-xtask/src/sn.rs`):** Add `--require-hardware` to `cargo xtask sn probe` (`G14`, `G0`) and `--require-models` to `cargo xtask sn bench` (`G2` 3-arm `7B`/`14B` runner, `N >= 3`, pinned GGUF SHA-256, 95% confidence intervals). Exit non-zero on missing hardware, compilers, or models. Emit `SSHSIG`-signed receipts on pass.
* **Public `M4` stop-loss rule:** Publish signed `M4` receipts after `M1`/`M2` clear. If `G14` fails (`> 32 MiB` RSS or `> 5%` CPU), archive `srx-sbc` publicly. If `G2` fails against harness-matched constrained Rust, keep the patch harness for Track A Rust and pause `.sn` syntax work. If any gate slips two review cycles, pause Track B.
* **`ADR-0010` Act-1 freeze:** Freeze [ADR-0010](../adr/0010-pqc.md) PQC off the pre-`v0.1.0` critical path. Keep optional commercial FIPS 140-3 builds inside `sharbh-enterprise` (aligning with `OQ-B2` in [business.md](./business.md)).

### 4. Executable Due-Diligence Portal, `design/proofs.yaml`, and Zero-Telemetry Pull Pipeline

```mermaid
flowchart LR
    Run["CI, ADEMark, and Hardware Harnesses"] --> Ledger["design/proofs.yaml (SSHSIG-Signed Receipts)"]
    Ledger --> Docgen["srx-docgen (Sync Counts and DESIGN_INDEX_MISSING)"]
    Ledger --> Site["crates/srx-site (0 B JS, 0 B WASM)"]
    Docgen --> Readme["README.md Live Strip and Verified Quickstart"]
    Site --> Bench["sharbh.dev/benchmarks/ (Measured vs. Target Ceiling)"]
    Site --> Ent["sharbh.dev/enterprise/ (MIT vs. BYOC + Static Intake)"]
    Site --> Labs["sharbh.dev/labs/ (90/10 Submodule Stop-Loss Scoreboard)"]
    Site --> Tools["sharbh.dev/tools/ (632-Tool Matrix)"]
```

* **Single receipt ledger (`design/proofs.yaml`):** Store each record with `id`, `gate`, `milestone`, `status` (`TargetBudget | Measured | Skipped_NoHardware | Failed`), `git_sha`, `hardware_profile`, `command`, `metrics_95ci`, and `sshsig_ref`. Verify signatures against `.srx/allowed_signers`. CI fails if any `Skipped_*` or unsigned number renders as `Measured`.
* **`sharbh.dev` routes (`crates/srx-site`):** Preserve `verify.rs` gates (`0` `.js`, `0` `.wasm`, `script-src 'none'`, `frame-ancestors 'none'`, `X-Frame-Options: DENY`). Add `/benchmarks/`, `/enterprise/` (linking [business.md](./business.md) pilot charter, CISO security packet, and static `mailto:pilots@sharbh.dev?subject=[sharbh-enterprise-ciso]`), and `/labs/` (90/10 `Prangri`/`Shulni` stop-loss scoreboard).
* **Zero-telemetry (`P-08`) organic pull channels:**
  1. Voluntary `K-INV-12`-scrubbed `srx bench --export-receipt` community `SSHSIG` hardware receipts.
  2. Signed GitHub Release download counts.
  3. Cookie-free Cloudflare edge aggregate HTTP route counts (`0 B` JS).
  4. Signed offline `srx-airgap-bundle` requests and tagged `/enterprise/` `mailto:` inquiries.

### 5. Narrow CLI-First `M1` Wedge and `M0`–`M4` Milestone Proof Gates

Align `M1` with [business.md](./business.md) Phase 0: ship the Checkpoint `0C` macOS and Linux CLI/TUI + `Cedar` proxy wedge (`19` crates + `srx-verify` seams) ahead of full `36`-crate `v0.1.0` GA. Pull `ADEMark` forward from `v1.0.0` ([empiricism.md](../principles/empiricism.md)) to `M1`.

| Milestone | Engineering Proof Gate | Public Proof Drop | Quantitative Pull Target | Hard Pivot / Stop-Loss Trigger |
| :--- | :--- | :--- | :--- | :--- |
| **`M0` (`0.0.1` Hygiene)** | Workspace checks, `cargo deny`, `docs check`, `site check`, `adr/0015-commercial.md`, `TRADEMARKS.md` | `design/proofs.yaml` live, `/benchmarks/` + `/enterprise/` + `/labs/` deployed, baseline `hello_tax_tokens` + `srxd` cold-start receipt | Zero due-diligence contradictions on 90-second inspection | Block all outreach until `M0` passes CI |
| **`M1` (`v0.1.0-alpha.1`)** | Signed macOS + Linux CLI/TUI + `Cedar` proxy wedge, `DEF-005` closed, `SHA256SUMS.sig` | **Drop #1 (`ADEMark` v1):** Measured RSS, cold start, and token tax vs. Electron ADEs and rival CLIs | `>= 500` unique signed downloads + `>= 10` external issues/PRs in 30 days; `>= 3` inbound angel/operator intros | `< 100` downloads or `< 3` issues at 60 days -> narrow wedge to standalone `srx-proxy` + `srx-tui` |
| **`M2` (`v0.1.0` GA)** | `DEF-004` (`cvc5`) closed, `srx-verify` warm `< 200 ms`, `CycloneDX 1.6` SBOM, `>= 75%` branch coverage | **Drop #2 (Security & Oracle):** Reproducible CVE replay block (`CVE-2025-54135`, `CVE-2026-19592`) + `srx-oracle` anti-cheat catch | `>= 2,000` downloads + `>= 25` external reporters; `>= 5` qualified CISO pilot requests (`>= 50` seats) in 60 days | `0` pilot requests at 90 days -> pause commercial plane; run 15 CISO interviews on proxy vs. full-ADE budget |
| **`M3` (Act-1 Pilots)** | Private `SharbhDev/sharbh-enterprise` Phase 1; `OrgMdm` rollout, `DSSE` SOC 2 export, `MIT` rollback drill | **Drop #3 (Design-Partner Briefs):** 2–3 named or anonymized CISO pilot reports showing `< 1 day` air-gap setup | `>= 2` active design partners in 90 days; `>= 1` paid annual contract (`$25k–$50k+` ACV); `>= 1` warm lead-angel diligence loop | If InfoSec stalls pilots, activate optional FIPS 140-3 build profile |
| **`M4` (Track B Wave 0)** | Strict `--require-hardware` / `--require-models` runs for `G14`, `G0`, `G2` after `M1`/`M2` clear | **Drops #4–#5 (`Prangri` `G14`, `Shulni` `G0`/`G2`):** Signed hardware/LLM receipts or public archival postmortem | Technical-angel credibility gain on pass or disciplined public kill | `G14` fail -> archive `srx-sbc`; `G2` fail -> keep patch harness for Rust; two slips -> pause Track B |

---

## Alternatives Considered

### Alternative A: Single-Wedge Seed Without an Open-Core Plan

* **Pros:** Focuses early work purely on developer adoption and delays enterprise packaging decisions.
* **Cons:** Leaves zero commercial capture boundary inside an `MIT` local-first runtime and weakens venture-scale conviction.
* **Reason for Rejection:** Rejected by author: leaves zero commercial capture boundary inside an `MIT` local-first runtime and weakens equity conviction.

### Alternative B: Defense-Only Air-Gap Stack or Bottom-Up Prosumer SaaS as First Paying Buyer

* **Pros:** Defense buyers value air-gapped sovereignty; prosumer SaaS matches common developer-tool pricing.
* **Cons:** Defense certification timelines stall Act-1 velocity. Prosumer SaaS adds cloud COGS and conflicts with `AirgapLocal` sovereignty.
* **Reason for Rejection:** Rejected by author: defense certification stalls Act-1 velocity, while prosumer SaaS conflicts with `AirgapLocal`. CISOs and Platform Engineering teams hold immediate budget for policy fleets.

### Alternative C: Unified Day-1 Laptop-to-MCU Pitch or Independent Spin-Out Repos

* **Pros:** A unified pitch highlights full-stack ambition; independent spin-out syndicates isolate risk.
* **Cons:** Pitching laptop ADEs alongside `512 MiB` SBC GUIs and `RP2350` MCUs signals scope sprawl. Independent spin-out syndicates fragment brand cohesion.
* **Reason for Rejection:** Rejected by author: pitching laptop ADEs alongside `512 MiB` SBC GUIs and `RP2350` MCUs signals scope sprawl, while separate spin-out syndicates fragment cohesion.

### Alternative D: Renaming `Prangri` and `Shulni` Externally to Generic Technical Names

* **Pros:** Lowers first-10-seconds naming friction for visitors unfamiliar with Sharbh iconography.
* **Cons:** Discards distinctive brand identity and breaks existing submodule naming (`SharbhDev/prangri`, `SharbhDev/shulni`).
* **Reason for Rejection:** Rejected by author: discards distinctive identity. Plain-English subtitles plus 90/10 hierarchy solve comprehension without renaming.

### Alternative E: Fixed-Date Pre-Seed Raise or Post-Revenue Bootstrap Hold

* **Pros:** A fixed raise date sets a hard fundraising schedule; a post-revenue hold avoids early dilution.
* **Cons:** Raising at `0.0.1` pre-proof invites weak terms. Holding all external signals until full revenue misses organic inbound pull across `M0`–`M4`.
* **Reason for Rejection:** Rejected by author: raising pre-proof invites weak terms, while staying silent misses continuous organic inbound pull across `M0`–`M4`.

### Alternative F: Hiding `Prangri` and `Shulni` Completely From `SharbhDev/sharbh`

* **Pros:** Removes secondary R&D tracks from the main repository view completely.
* **Cons:** Hides active `ADR-0009` stop-loss discipline and conflicts with the existing `./prangri` and `./shulni` submodule layout on `origin/main`.
* **Reason for Rejection:** Rejected by author: 90/10 `Sharbh Labs` subordination with a CI `0`-edge isolation badge preserves Trinity identity while proving zero Track A drag.

### Alternative G: Full `36`-Crate `v0.1.0` Desktop Alpha as First Shipping Binary

* **Pros:** Demonstrates full multi-surface ADE and IDE parity inside the first alpha release.
* **Cons:** Delays first external users and slows CISO proxy validation.
* **Reason for Rejection:** Rejected by author: a CLI-first macOS/Linux alpha (`0C` + `srx-verify` seams) shortens time-to-first-user and proves the CISO wedge faster.

### Alternative H: Retaining Wave 1–3 Track A Rust-to-`.sn` Host Security-Crate Migration

* **Pros:** Keeps long-term optionality to unify all Track A crates into `.sn`.
* **Cons:** Violates `P-11` ([language.md](../principles/language.md)) and blocks enterprise CISO adoption.
* **Reason for Rejection:** Rejected by author: Track A host security crates stay permanently pure Rust per `P-11`. `Prangri` and `Shulni` stay restricted to Edge, SBC, and MCU targets.

### Alternative I: Keeping Track B `G0`/`G2`/`G14` Results Internal-Only

* **Pros:** Avoids public distraction if `.sn` loses `G2` against harness-matched constrained Rust (`MultiPL-E` risk).
* **Cons:** Hides empirical kill-switch rigor from technical angels evaluating Track B discipline.
* **Reason for Rejection:** Rejected by author: publishing signed `M4` receipts (and public stop-loss archival on failure) turns empirical kill-switch discipline into verifiable angel credibility.

### Alternative J: Dual-Licensing Core as `MIT OR Apache-2.0`

* **Pros:** Adds an explicit patent grant favored by enterprise legal teams.
* **Cons:** Weakens strict `P-01` pure `MIT` licensing and adds relicense overhead across contributors.
* **Reason for Rejection:** Rejected by author: keep `SharbhDev/sharbh` strictly pure `MIT` (DCO-only, zero CLA), backed by `TRADEMARKS.md`, commercial MSA patent grants, and `SharbhDev/sharbh-enterprise` (reserved `adr/0015-commercial.md`).

### Alternative K: Keeping [ADR-0010](../adr/0010-pqc.md) PQC Active on the Act-1 Critical Path Without a Commercial FIPS 140-3 Build

* **Pros:** Ships custom hybrid post-quantum TLS primitives inside Track A early.
* **Cons:** Regulated CISOs require NIST FIPS 140-3 validated modules rather than custom non-FIPS TLS providers. Adds `-fno-lto` archive drag before `v0.1.0`.
* **Reason for Rejection:** Rejected by author: freeze `ADR-0010` until post-`v0.1.0` and decouple an optional commercial FIPS 140-3 build profile inside `sharbh-enterprise`.

### Alternative L: Pure-HTML `POST` Intake Form With `_headers` `form-action` Edits in `M0`

* **Pros:** Lowers pilot form-submission friction compared to a `mailto:` client link while keeping `0 B` JS.
* **Cons:** Adds an intake endpoint to host, secure, and monitor during `M0`.
* **Reason for Rejection:** Rejected by author (deferred): static `/enterprise/` with a copyable YAML charter, `mailto:pilots@sharbh.dev?subject=[sharbh-enterprise-ciso]`, and external link requires zero backend ops and zero `_headers` edits in `M0`.

---

## Non-Functional Requirements

* **Security and Privacy (`P-01`, `P-02`, `P-03`, `P-08`):** Workstations export zero bearer secrets, prompts, or source code to commercial control planes (`K-INV-12` scrub plus `DSSE` Merkle roots only). `sharbh.dev` keeps `0 B` JS, `0 B` WASM, zero cookies, and zero Web Storage (`verify.rs`). Signed `OrgMdm` bundles enforce `O_NOFOLLOW`, Unix root UID checks, and detached Ed25519 verification (`MDM_SIGNATURE_DOMAIN`).
* **Performance and Build Overhead:** `srx-docgen` stays zero-dependency pure Rust. `sharbh.dev` pages stay within `<= 60 KB` gzip (`<= 150 KB` `/tools/`). `PolicyEngine::reload_bundle` swaps `ArcSwap<PolicySet>` atomically without blocking active `srxd` RPCs. `M1` `ADEMark` validates measured RSS (`< 50 MiB` `srxd`) and `< 1k`-token base prompt budgets.
* **Rollout and Rollback:** Additive-only `N-1` `OrgMdm` and `DSSE` schema rules (`G16`) preserve compatibility. Reserved `RpcEnvelope::ext_bytes` TLV `0x0080..=0x00BF` uses `flags = 0` so disconnecting `sharbh-enterprise` degrades cleanly to `Local-Full` `MIT` with zero SQLite `user_version` rollback. `PolicyEngine::reload_bundle` reverts atomically to the previous-known-good bundle digest on failure.

---

## Future Improvements

* **Pure-HTML `/enterprise/` Intake Upgrade:** Replace the static `mailto:` intake with a pure-HTML `<form method="POST">` and explicit `form-action` directive in `_headers` (`0 B` JS) if pilot volume justifies an intake endpoint.
* **Post-Seed Managed Cloud Option:** Evaluate optional vendor-hosted multi-tenant SaaS or managed `Firecracker` preview fleets (`*.sharbh-preview.net`) strictly post-Seed under a separate RFC.
* **Resume `ADR-0010` Post-Quantum Work:** Restart [ADR-0010](../adr/0010-pqc.md) PQC work after `v0.1.0` GA or when a funded regulated pilot demands it.

---

## Detailed Implementation Plan

Only remaining deltas against `origin/main` (`b2e52900`) appear below. Items already landed on `origin/main` (such as [business.md](./business.md), [gtm.md](./gtm.md), `44`-crate `Cargo.toml`, and `srx-site` pure-Rust deploy) are reused without duplication.

### Target Files to Create/Modify

1. **`design/proofs.yaml`** (Create) — Single machine-readable proof receipt ledger (`id`, `gate`, `milestone`, `status: TargetBudget | Measured | Skipped_NoHardware | Failed`, `git_sha`, `hardware_profile`, `command`, `metrics_95ci`, `sshsig_ref`). Seed explicit `TargetBudget` rows until signed `M0`–`M4` receipts publish.
2. **[crates/srx-docgen/src/scan.rs](../crates/srx-docgen/src/scan.rs)** and **[crates/srx-docgen/src/check.rs](../crates/srx-docgen/src/check.rs)** (Modify) — Load `design/proofs.yaml` receipt statuses when present and enforce `DESIGN_INDEX_MISSING` verifying every `design/*.md` file appears in [design/README.md](./README.md).
3. **`adr/0015-commercial.md`** and **`TRADEMARKS.md`** (Create, shared with [business.md](./business.md)) — Codify the `N = 1` `MIT` vs. `N = Fleet` `SharbhDev/sharbh-enterprise` boundary, zero-entitlement rule, optional FIPS 140-3 build profile, `ADR-0010` freeze, and trademark rules. Register `ADR-0015` in [adr/README.md](../adr/README.md).
4. **[adr/0009-shulini.md](../adr/0009-shulini.md)** and **[adr/0010-pqc.md](../adr/0010-pqc.md)** (Modify) — Ban Wave 1–3 rewrites of Track A host crates into `.sn` (`P-11`); freeze Track B Wave 1–4 code growth pending non-`SKIP` Wave 0; record `ADR-0010` Act-1 freeze. Mirror host-rewrite ban inside `shulni/design/shulni.md` submodule.
5. **[design/business.md](./business.md)** and **[design/gtm.md](./gtm.md)** (Modify) — Add concise cross-links to `./venture.md` for organic angel-readiness sequencing and `M0`–`M4` proof gates while keeping `business.md` authoritative for pricing and legal terms.
6. **[principles/empiricism.md](../principles/empiricism.md)** (Modify) — Pull `ADEMark` forward from `v1.0.0` to `v0.1.0-alpha.1` (`M1`).
7. **[crates/srx-site/src/ingest.rs](../crates/srx-site/src/ingest.rs)**, **[crates/srx-site/src/routes.rs](../crates/srx-site/src/routes.rs)**, **[crates/srx-site/src/verify.rs](../crates/srx-site/src/verify.rs)**, and **[design/portal.md](./portal.md)** (Modify) — Load `design/proofs.yaml` with `.srx/allowed_signers` `SSHSIG` verification; add `/benchmarks/`, `/enterprise/` (copyable pilot charter + `mailto:pilots@sharbh.dev?subject=[sharbh-enterprise-ciso]`), and `/labs/` (90/10 `Prangri`/`Shulni` stop-loss scoreboard); fail CI if any `Skipped_*` or unsigned record renders as `Measured`.
8. **[crates/srx-proto/src/codec.rs](../crates/srx-proto/src/codec.rs)** and **[crates/srx-proto/tests/proto.rs](../crates/srx-proto/tests/proto.rs)** (Modify) — Reserve `u16` TLV range `0x0080..=0x00BF` (`flags = 0`, optional-only on local `MIT` hosts) with round-trip and unknown-optional-tag tests.
9. **[crates/srx-policy/src/engine.rs](../crates/srx-policy/src/engine.rs)** and **[crates/srx-policy/tests/policy.rs](../crates/srx-policy/tests/policy.rs)** (Modify) — Replace the `Ok(())` no-op stub in `PolicyEngine::reload_bundle` with `ArcSwap<PolicySet>`, `TrustRoot` signature validation, `shadow_would_forbid_total` counters, and atomic rollback to the previous-known-good bundle digest.
10. **[crates/srxd/src/lib.rs](../crates/srxd/src/lib.rs)** and **[crates/srx/src/main.rs](../crates/srx/src/main.rs)** (Modify) — Expose `policy_bundle_digest`, `policy_bundle_version`, `org_key_id`, and `shadow_would_forbid_total` in `srx doctor --json`; add `srx doctor --audit-existing` and `srx bench --export-receipt` (`K-INV-12`-scrubbed `SSHSIG` export).
11. **[crates/srx-xtask/src/sn.rs](../crates/srx-xtask/src/sn.rs)** and **[crates/srx-xtask/src/bench.rs](../crates/srx-xtask/src/bench.rs)** (Modify) — Add `--require-hardware` (`G14`, `G0`) and `--require-models` (`G2` 3-arm `7B`/`14B` runner, `N >= 3`, pinned GGUF SHA-256, 95% CI) failing non-zero on absent prerequisites; emit `SSHSIG`-signed `ADEMark` receipts into `design/proofs.yaml`.
12. **[.github/workflows/ci.yml](../.github/workflows/ci.yml)** (Modify) — Add a `cargo tree` `0`-edge check proving `srxd`, `srx`, `srx-policy`, and `srx-kernel` hold zero dependency edges on `prangri`, `shulni`, or `crates/srx-pqc-sys`.

### Verification Plan

* **Docs and Hygiene:** `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask validate`.
* **Standalone Tool Suites:** `cargo test --manifest-path crates/srx-docgen/Cargo.toml`, `cargo test --manifest-path crates/srx-site/Cargo.toml`, `cargo test --manifest-path crates/srx-xtask/Cargo.toml`.
* **Workspace and Seam Tests:** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p srx-policy -p srx-kernel -p srx-proto -p srx-store`, `cargo deny check`.
* **Isolation and Proof Gates:** `cargo tree -p srxd -p srx -p srx-policy` verifying zero `prangri`/`shulni`/`srx-pqc-sys` edges; `cargo xtask sn probe --require-hardware` and `cargo xtask sn bench --require-models` failing non-zero on missing prerequisites; `srx-site` `verify.rs` passing `0 B` JS, `0 B` WASM, and CSP header gates.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar authorization anchors verifiable `OrgMdm` hot reload and `cvc5` fleet proofs across `MIT` and BYOC boundaries. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL capability isolation supports Sharbh's zero-custody CISO wedge and `K-INV-12` receipt scrubbing. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults ground `Local-Full` degradation, `flags = 0` TLVs, and tighten-only `OrgMdm`. |
| [`10.1109/TSE.2023.3267446`](https://doi.org/10.1109/TSE.2023.3267446) | `counter` | [agents](../research/agents.md) | `MultiPL-E` documents low-resource LLM codegen loss, justifying permanent Track A Rust and `G2` stop-loss rigor for `Shulni`. |

---

*Drafted with EGM*
