# Sharbh Business Model and Commercial Boundary

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Proposed (Pre-Revenue — Ready for /egm-review)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Concept Brief](./sharbh.md) | [GTM Strategy](./gtm.md) | [Venture Readiness](./venture.md) | [Dedicated Platforms](./platforms.md) | [Release Roadmap](./roadmap.md) | [Web Platform](./portal.md) | [Core Principles](../principles/README.md) | [ADR Index](../adr/README.md) | [ADR-0014](../adr/0014-platforms.md) | [Governance](../GOVERNANCE.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

Sharbh operates as a bootstrapped, high-margin software company (`$1M–$20M ARR`, `Target Model — Pre-Revenue Hypothesis`, lean team). It accepts zero venture-capital hypergrowth pressure. All `44` planned runtime crates remain `100% MIT`, uncrippled, local-first (`AirgapLocal` default), zero-account, zero-default-telemetry, and zero-markup on `BYOK` or local open-weight models under `P-01`, `P-08`, and `P-10`.

Commercial revenue comes from a **two-pillar model** that never forces lock-in or breaks `AirgapLocal` defaults:

1. **Pillar 1 — Enterprise Control Plane and Signed Air-Gap Supply Chain (Primary High-Margin Engine):** A separate, self-hosted commercial offering (`SharbhDev/sharbh-enterprise`) sold to regulated and air-gapped enterprises (CISO and VP of Engineering buyers). Zero customer source code, bearer keys, or telemetry leave customer infrastructure. Go-to-market uses a two-stage adoption path: free `MIT` CLI/TUI + OS sandbox + `Cedar` policy + guest-agent wrapper adoption first, converted via fixed-scope `$15k–$50k` Design Partner pilots (`100%` creditable toward Year-1 licensing) into annual contracts priced by an **Annual Platform Base plus Tiered Developer Seat Bands**.
2. **Pillar 2 — `Sharbh Gateway` (Optional Post-`v0.1.0` GA Convenience Revenue):** An opt-in, self-hostable `MIT` sibling repository (`SharbhDev/gateway` at `api.sharbh.dev` and `console.sharbh.dev`, specified in [platforms.md](./platforms.md) and [ADR-0014](../adr/0014-platforms.md)). After `v0.1.0` GA, it offers prepaid `metered` PAYG routing and quota-capped monthly `pack` tiers denominated in `wholesale_usd_micros` with zero uncapped GPU subsidies. It is never mandatory, never active in `AirgapLocal`, and never adds markup to `BYOK` or local inference.

### Five-Document Scope Split

This document owns commercial strategy and does not duplicate technical architecture, PLG funnels, or wire contracts.

| Document | Single-Source Scope |
| :--- | :--- |
| [sharbh.md](./sharbh.md) | Product and technical concept: `16`-track architecture, idle-RSS targets, dossier verdicts, and local workstation threat model. |
| [gtm.md](./gtm.md) | Product-led growth flywheel, acquisition channels, `16`-track displacement matrix, and `0.0.1` no-claimed-revenue rule. |
| [platforms.md](./platforms.md) | Technical wire contracts, `TUF` + `DSSE v1 PAE Ed25519` manifest trust, `ZdrAssurance`, and six-origin isolation for `Sharbh Hub` and `Sharbh Gateway` (`ADR-0014`). |
| `business.md` (this doc) | Commercial strategy, two-pillar revenue model, `MIT` vs. paid boundary, pricing, unit economics, enterprise control plane, and commercial risk frameworks. |
| [venture.md](./venture.md) | Trinity 90/10 priority, `M0`–`M4` proof gates, angel-readiness economics, and bus-factor controls. |

### Buyer-Facing Value Translation Table

External pitches translate internal Sharbh names into plain buyer outcomes on first use and omit internal IDs (`P-xx`, crate counts).

| Internal Term | Plain Buyer Outcome |
| :--- | :--- |
| `srx-oracle` (blind-holdout oracle) | Isolated evaluation suite that prevents AI coding agents from viewing or gaming acceptance tests. |
| `Cedar` + `cvc5` policy lifecycle | Mathematical pre-rollout proof that agent rules block secret exfiltration and unapproved tool access. |
| `ConfigLayer::OrgMdm` | Signed, root-owned organization policy file deployed through Jamf, Intune, or Ansible that users cannot weaken. |
| `SKILL.md` / `MCP` / `WASI` registry | Signed catalog of approved agent prompt instructions, external tool servers, and sandboxed plugins. |
| `srx-audit.db` / `DSSE` bundle | Tamper-evident, hash-chained local record of each agent action exported as auditor-ready proof. |
| `AirgapLocal` | Zero-egress operating mode that runs locally without external internet connections or vendor servers. |
| `ByoProxyInjected` | Local credential proxy that wraps third-party coding agents without exposing raw API keys to child processes. |

### Developer and Small-Team Permanence Pledge

Individual developers and small teams that share `Cedar` policies in Git and run local audits stay `100% MIT` permanently. Commercial gating applies only to enterprise fleet governance, compliance attestation, signed supply-chain feeds, and SLA support.

---

## The Problem

Five concrete economic and procurement contradictions drive this business model:

1. **MIT fork and free-rider risk:** Uncrippled `MIT` code (`P-01`, `P-08`) lets cloud vendors or internal platform teams self-compile `srxd`. They can connect existing MDM, GitOps, and SIEM tools for `$0`.
2. **No frontier model-vendor subsidy:** Model vendors subsidize free CLI clients through proprietary frontier API revenue. Sharbh owns no frontier model API and refuses forced token markups on `BYOK` or local inference (`P-08`, `P-10`).
3. **Regulated supply-chain and compliance barriers:** CISOs cannot run unsigned binaries, uncurated threat feeds, or unverified agent sessions inside regulated or air-gapped networks. Procurement also requires an accountable legal entity with MSA, SLA, patent grant, indemnity, E&O/Cyber insurance, and source escrow.
4. **Bootstrapped bandwidth and certification cliff:** A lean founder cannot build a `34`-crate multi-surface ADE (`34 + 3 + 2 + 5 = 44`), a persistent enterprise server, and `$150k–$400k+` custom NIST CMVP FIPS 140-3 validation before first revenue.
5. **Headcount compression under autonomous agents:** Pure per-developer seat pricing loses expansion revenue when parallel worktrees and CI agent fleets multiply software output per engineer.

---

## Goals

All financial, margin, and deal-count figures below are **`Target Model — Pre-Revenue Hypothesis`** until verified by paid contracts. Per [gtm.md](./gtm.md), Sharbh claims zero revenue, ARR, or customer counts during pre-ADE `0.0.1`.

* **Bootstrapped financial target (`Target Model — Pre-Revenue Hypothesis`):** Reach `$1M–$20M ARR` at `85%+` software gross margin through `50–400` paying organizations (`$15k–$250k+` ACV) on Pillar 1, supplemented post-`v0.1.0` GA by optional Pillar 2 `Sharbh Gateway` usage (`metered`/`pack`, [platforms.md](./platforms.md)). Keep vendor infrastructure costs near zero on Pillar 1 through self-hosted deployment.
* **Immutable `MIT` covenant:** Keep all `44` planned runtime crates under pure `MIT` with zero entitlement logic (`P-01`, `P-08`, `P-10`). Place explicit patent grants and indemnity inside the Commercial Enterprise MSA. Publish `TRADEMARKS.md` to reserve `Sharbh` and `srx` marks for official and certified distributions. Keep DCO-only sign-off on OSS pull requests.
* **Phase 0 (Pre-Pilot Readiness):**
  * Launch a CLI-first adoption wedge around Checkpoint `0C` (`19` crates: CLI/TUI, OS sandbox, `Cedar` policy, guest-agent wrapper) plus `srx-verify` DSSE/SBOM/advisory seams ahead of full `34`-crate `v0.1.0` GA (`34 + 3 + 2 + 5 = 44` per [roadmap.md](./roadmap.md)), either via a supported CLI pilot track or an approved roadmap re-slice.
  * Land `ADR-0015` (`CryptoProvider` seam, `BLAKE3` non-cryptographic CAS boundary, `cedar-policy-symcc` + `cvc5` alignment, Zero-Entitlement-Code-in-MIT wall) and the six open `MIT` extension seams before `v0.1.0` schema freeze.
  * Clean stale `Z3`, `OPA`, and `OrgMdm (4)` doc drift across existing specs.
  * Establish the corporate entity (EIN, D-U-N-S), Apple/Windows signing credentials, dedicated HSM/KMS release signing keys, `$2M+` Tech E&O + Cyber COI, BIS EAR `ECCN 5D002` filings, and a four-document legal kit.
* **Phase 1 (Smallest Viable Commercial Artifact — Zero-Infra Git/CI Control Plane):**
  * Close `3–5` fixed-scope `$15k–$50k` Design Partner pilots (`100%` creditable toward Year-1 licensing).
  * Deliver reproducible, Apple-notarized, Windows Authenticode-signed, CNSA 2.0 / PQC-ready (`ADR-0010`), SLSA-attested air-gap bundles with CycloneDX 1.6 SBOMs, reusing `Sharbh Hub`'s `TUF` + `DSSE v1 PAE Ed25519` manifest hierarchy ([platforms.md](./platforms.md)).
  * Deliver automated weekly signed `srx-advisory.db` feeds (OSV, RustSec, GHSA) and curated `Cedar` `OrgMdm` policy packs for guest coding agents.
  * Deliver a stateless CI binary that validates and signs `org-mdm.json` with `cvc5` and compiles `srx-audit.db` / `DSSE` exports into SOC 2 evidence archives inside customer Git/CI/SIEM.
  * Support one pinned headless LTS branch per year (`6-month` security-only pre-`v1.0.0`, CVSS `>= 7.0`) on Linux `x86_64`/`arm64` and macOS `arm64`.
* **Phase 2 (Persistent HA Control Plane, Post-GA Gateway, and Year-2+ FIPS):**
  * Ship a customer-funded stateless Rust + PostgreSQL + S3 Object-Lock (WORM) HA Control Plane server for `>=100`-seat fleets with physically isolated `srx-oracle-runner` pools.
  * Enforce seat bands through offline two-tier signed entitlement manifests (hybrid composite or dual Ed25519 + ECDSA P-384) using attestation-only degradation (`UNATTESTED_OVER_ENTITLEMENT`).
  * Activate optional Pillar 2 `Sharbh Gateway` (`api.sharbh.dev` / `console.sharbh.dev`, `metered`/`pack` per [ADR-0014](../adr/0014-platforms.md)) strictly post-`v0.1.0` GA once operations capacity exists.
  * Add optional `--features fips` commercial builds linking an upstream CMVP-validated module (`aws-lc-rs/fips` or OS FIPS crypto) once enterprise revenue funds the build matrix.
* **Two-axis Pillar 1 pricing alignment:** Combine an Annual Platform Base (scaled by Governed Enclaves / Policy Domains and concurrent CI `srx-oracle-runner` pools) with Tiered Developer Seat Bands (unlimited local workstation agents per licensed developer; zero token markup).

---

## Non-Goals

* Zero token markups on `BYOK` or local model routing, and zero pre-`v0.1.0` GA hosted billing or uncapped GPU subsidies (post-GA opt-in `Sharbh Gateway` `metered`/`pack` obeys [platforms.md](./platforms.md) and [ADR-0014](../adr/0014-platforms.md)).
* Zero open-core feature crippling, relicensing, or entitlement/nag code inside the `44` `MIT` runtime crates.
* Zero phone-home license telemetry, default telemetry, or mandatory SaaS accounts.
* Zero hard runtime lockouts that disable local `MIT` `srxd`, existing policy serving, emergency kill-switches, or audit ingestion after license expiry.
* Zero Year-1 custom NIST CMVP FIPS 140-3 certification claims or `FedRAMP` authorization claims.
* Zero Year-1 Sharbh-operated multi-tenant Enterprise Control Plane SaaS, managed relays, or managed cloud microVM fleets.
* Zero work-for-hire or bespoke consulting SOWs that divert engineering capacity from core product work.
* Zero JavaScript, trackers, cookies, or checkout widgets on `sharbh.dev` ([portal.md](./portal.md)).

---

## Open Questions

* **OQ-B1 (AWS Marketplace Contract-Only Private Offer):** Confirm with AWS Marketplace Seller Ops that an annual Contract-Only Private Offer satisfies customer EDP burn-down without requiring VPC-to-AWS `RegisterUsage` or `MeterUsage` runtime phone-home calls.
* **OQ-B2 (Year-2 FIPS Provider Selection):** Benchmark `aws-lc-rs/fips` against OS-native FIPS providers (RHEL OpenSSL FIPS, Windows CNG, macOS CoreCrypto) under `ADR-0015` when the first paying customer requests CMVP FIPS 140-3.
* **OQ-B3 (Commercial Price Sheet Calibration):** Validate exact Year-1 Platform Base, Seat Band, and post-GA `Sharbh Gateway` `metered`/`pack` list prices (`Target Model — Pre-Revenue Hypothesis`) across the first `3–5` Design Partner pilots.

---

## Critical User Journeys (CUJs)

### CUJ 1: Staff Engineer Adopts `MIT` CLI/TUI and Unblocks Security

* **Given:** A staff engineer uses `Claude Code`, `Codex`, or `OpenCode` on a laptop inside a restricted enterprise repo. Security has not yet approved unrestricted coding agents.
* **When:** The engineer installs the free `MIT` `srx` CLI/TUI, launches existing agents inside `ByoProxyInjected` with CoW worktrees and local `Cedar` confinement, and runs `srx audit-report`.
* **Then:**
  * The engineer gets parallel worktrees, instant rollback, and side-by-side local guest-agent metrics (RSS, latency, policy denials, token use) with zero Day-1 IDE replacement.
  * Raw API keys never enter child process environments.
  * `srx audit-report` outputs a verifiable confinement and provenance summary that the engineer gives to Security to request approval.

### CUJ 2: CISO Runs a 15-Minute Zero-Infra Phase-1 Governance Pilot

* **Given:** A regulated enterprise signs a `90-day` fixed-scope Design Partner pilot (`$15k–$50k`, `100%` creditable toward Year-1 licensing, capped at `4 hrs/week` support, preserving `100%` Sharbh IP).
* **When:** Platform Security downloads the notarized/signed air-gap bundle, configures `Cedar` `OrgMdm` rules in an existing internal Git repo, runs the stateless `srx-control` CI validator (`cvc5`), pushes `org-mdm.json` via Jamf or Intune, and exports `srx-audit.db` / `DSSE` bundles from CI.
* **Then:**
  * Fleet policy checks and SOC 2 evidence packaging run inside existing customer CI in under `15` minutes with zero new VPC servers.
  * Zero customer source code, bearer keys, or telemetry leave customer infrastructure.
  * Endpoints enforce tighten-only `OrgMdm` rules and emit policy digest attribution inside `srx doctor --json`.

### CUJ 3: Air-Gap Platform Admin Imports Signed Offline Advisory and Model Manifests

* **Given:** An isolated enclave lacks outbound internet access and pins Sharbh's detached release trust root inside its internal mirror.
* **When:** The administrator transfers one signed `.tar.zst` update archive across the air-gap boundary and runs `srx-control bundle verify` followed by `srx-control bundle import`.
* **Then:**
  * Verification checks `Sharbh Hub`'s `TUF` + `DSSE v1 PAE Ed25519` manifest chain ([platforms.md](./platforms.md)) plus `ADR-0010` composite envelopes where PQC applies, alongside monotonic anti-rollback epoch counters.
  * `srx-advisory.db` (vulnerable crates, malicious MCP servers, compromised `SKILL.md` profiles) and KB/MB `4 MiB`-chunk `WeightManifest` / `ModelManifest` digests (metadata only, zero multi-GB weights) update atomically.
  * Failed verification aborts cleanly and preserves the previous valid bundle.

### CUJ 4: Regulated Enterprise Scales Past Licensed Seat Bands Without Halting Work

* **Given:** An enterprise on a Phase-2 self-hosted Control Plane licenses a `100`-developer seat band and hires `15` additional engineers before annual renewal.
* **When:** Active unique human developer keys (`device_pubkey` / `oidc_sub`, rolling `30-day` window, exempting CI bots and local subagents) exceed `100` past the `30–60`-day grace period.
* **Then:**
  * Local `MIT` `srxd` execution, existing policy serving, emergency kill-switches, and audit ingestion continue operating with zero interruption.
  * The Control Plane pauses new policy rollouts and new bundle ingestion, and stamps excess-seat compliance records `UNATTESTED_OVER_ENTITLEMENT` inside exported audit packs.
  * The administrator exports a tiny, zero-PII signed count receipt to complete annual PO true-up and hot-reloads the new entitlement manifest with zero downtime.

---

## Technical Plan (Architecture)

This section defines the clean-room boundary between the `MIT` runtime workspace, opt-in sibling `MIT` platforms (`ADR-0014`), and the commercial Enterprise product. It also records pricing, unit economics, governance rules, and all five mandatory commercial analytical frameworks.

### 1. Four-Tier Artifact Taxonomy

Sharbh separates all software artifacts into four distinct tiers so commercial code never enters the `MIT` workspace.

| Tier | Location | License | Count / Artifacts | Entitlement Code |
| :--- | :--- | :--- | :--- | :--- |
| **Runtime Workspace** | Public repo (`crates/`) | `MIT` | `44` planned crates (`34 + 3 + 2 + 5 = 44` per [roadmap.md](./roadmap.md)) | **Zero (Forbidden)** |
| **Repository Tooling** | Public repo (`crates/srx-*`) | `MIT` | `7` standalone tools (`srx-xtask`, `srx-docgen`, `srx-track`, `srx-flow`, `srx-research`, `srx-dossier`, `srx-site`) | **Zero (Forbidden)** |
| **Opt-In Sibling Platforms** | `SharbhDev/sharbh-hub`, `SharbhDev/gateway` | `MIT` | Static `Hub` snapshot (`< 2 MiB`) and post-GA `Gateway` (`metered`/`pack`, [platforms.md](./platforms.md)) | Optional Gateway quota only |
| **Commercial Enterprise** | Private repo (`sharbh-enterprise`) | Commercial | `srx-control`, `srx-mirror`, `srx-oracle-runner`, compliance packs, LTS air-gap bundles | **Yes (Exclusive)** |

The private repository consumes versioned `MIT` `srx-*` crates and `Sharbh Hub` `TUF` + `DSSE` manifest schemas one-way with `NOTICE` attribution. Zero commercial code, closed dependency, or license check flows back into the `MIT` repository.

### 2. Clean-Room Boundary and Deployment Topology

Zero customer source code, bearer keys, or telemetry leave customer infrastructure under Pillar 1. Pillar 2 (`Sharbh Gateway`) stays strictly opt-in and post-`v0.1.0` GA.

```mermaid
flowchart LR
    subgraph Vendor["Sharbh Release Pipeline (One-Way Outbound)"]
        HSM["HSM/KMS Root Signer + Apple/Win Notarization"]
        Feeds["Automated OSV + RustSec + GHSA Builder"]
        Hub["Sharbh Hub TUF + DSSE Catalog (ADR-0014)"]
        HSM --> Bundle["Signed Air-Gap .tar.zst + CycloneDX 1.6 SBOM"]
        Feeds --> Adv["Signed srx-advisory.db + ModelManifest"]
        Hub --> Adv
    end

    subgraph Customer["Customer VPC or Air-Gap Enclave (Zero Telemetry to Sharbh)"]
        Mirror["Internal Mirror / GitOps Repo (srx-mirror)"]
        CP1["Phase 1: Stateless CI srx-control (Git + cvc5)"]
        CP2["Phase 2: HA srx-control serve (PG + S3 WORM)"]
        Oracle["Isolated srx-oracle-runner Pool (Zero Signing Keys)"]
        MDM["Enterprise MDM (Jamf / Intune / Ansible)"]
        Fleet["44-Crate MIT srxd Fleet (Zero Entitlement Code)"]

        Bundle --> Mirror
        Adv --> Mirror
        Mirror --> CP1
        Mirror --> CP2
        CP1 --> MDM
        CP2 --> MDM
        MDM -->|"Signed OrgMdm (tighten-only)"| Fleet
        Fleet -->|"DSSE Audit Slices + Diag Bundles"| CP1
        Fleet -->|"DSSE Audit Slices + Metrics"| CP2
        Fleet -->|"RemoteOracleTransport (mTLS)"| Oracle
        CP2 -->|"Job Queue Only"| Oracle
    end
```

### 3. Six Open `MIT` Extension Seams (Pre-`v0.1.0` Freeze)

Every seam below lands inside the `MIT` workspace with zero license logic. Self-hosters can sign their own `OrgMdm` files and ingest their own feeds for `$0`.

1. **Unified Signed `OrgMdm` Envelope, Hot-Reload, and Kill-Switch:**
   * Replace fragmented `#[serde(deny_unknown_fields)]` JSON and TOML config parsers with one unified signed `OrgMdm` envelope carrying `policy_epoch: u64` anti-rollback, `expires_ns`, key-rotation metadata, LLM rules, and kill-switch blocklists.
   * Fix `DefaultConfigResolver::resolve` in `crates/srx-kernel/src/config.rs` to enforce strict `P-02` tighten-only precedence (preventing `OrgMdm` from loosening autonomy, sandbox, or telemetry axes).
   * Wire `FsMdmPolicyLoader` into `DaemonRuntime::open()` (`crates/srxd/src/lib.rs`) and replace the dummy `[0u8; 32]` verifying key with a verified operator or org key.
   * Add Windows `SYSTEM` / `Administrators` owner SID and DACL verification inside `crates/srx-kernel/src/mdm.rs`.
   * Replace the no-op `reload_bundle` stub in `crates/srx-policy/src/engine.rs` with atomic `ArcSwap` reload (`CMD_POLICY_RELOAD`) and an `EmergencyFreeze` verb on `admin.sock`. Reject any overlay rule that is not `Effect::Forbid` or `@advice` so overlays cannot override `baseline.cedar`.
   * Separate **unmanaged local mode** (`AirgapLocal`, strictly local, zero remote kill-switch) from **Control-Plane-enrolled mode** (MDM file push or LAN/VPN polling with org-configured offline TTL grace and compromised tool-hash revocation).
   * Add opt-in, `K-INV-12`-scrubbed `PolicyDecisionLogV1` export so admins run dry-run impact simulations against historical decisions.
2. **Fleet Audit Export and Active-Digest Attribution:**
   * Add `AuditExporter` to `crates/srx-store/src/audit_db.rs` verifying and streaming all seven hash-chained tables: `audit_events`, `breaker_events`, `oracle_receipts`, `compute_receipts`, `verify_receipts`, `attestations`, and `tombstones`.
   * Add `srx audit export --since-seq <u64>` to `crates/srx/src/main.rs` and `CMD_AUDIT_EXPORT` to `crates/srx-proto/src/daemon_rpc.rs`.
   * Expose `org_mdm_sha256`, `policy_bundle_version`, `policy_bundle_sha256`, and `advisory_db_sha256` inside `DaemonStatus`, `srx doctor --json`, and `audit_events.ext_jcs`.
3. **`TUF` + `DSSE`-Verified Offline Bundle Loaders (Reusing `ADR-0014`):**
   * Reuse the single `DSSE v1 PAE Ed25519` + `TUF`-aligned metadata hierarchy defined in [platforms.md](./platforms.md) (extended with `ADR-0010` composite envelopes where PQC applies) to verify external signatures on `AdvisoryStore::open_read_only()` (`crates/srx-verify/src/advisory.rs`), metadata-only KB/MB `WeightManifest` / `ModelManifest` files (`crates/srx-llm/src/catalog.rs`), `WeightCasStore` positive allowlist checks (`crates/srx-llm/src/cas.rs`), and `SkillInstallRequest` / `McpManager` (`crates/srx-mcp/src/skill.rs`).
   * Enforce `require_signed_skills` and `require_signed_mcp` flags when set by `OrgMdm`.
4. **Zero-Code Air-Gap Support Bundle:**
   * Add `srx diag bundle --inspect` producing a customer-readable, `K-INV-12`-scrubbed archive containing zero source code, zero file paths, zero prompts, and zero secrets for offline SLA triage.
5. **`RemoteOracleTransport` Holdout Isolation Seam:**
   * Implement `RemoteOracleTransport` behind `OracleBarrier` (`crates/srx-oracle/src/barrier.rs`) so endpoints submit `AuthorView` plus worktree bundle digests over mTLS and receive signed `AuditorView` plus `OracleReceipt` verdicts.
   * Secret holdout suites stay inside isolated customer-VPC Linux runner pods and never copy onto macOS or Windows `LocalBestEffort` laptops.
6. **Versioned Interop Schemas, `CryptoProvider` Seam, and `cvc5` Alignment:**
   * Add a versioned `srx-enterprise-schemas` contract section in `srx-proto` covered by golden-vector CI tests and `N-1` `proto_minor` skew rules.
   * Draft `ADR-0015` extracting a `CryptoProvider` trait that restricts `BLAKE3` strictly to non-cryptographic CAS deduplication and mandates `SHA-256` / `SHA-384` for audit chains, integrity verification, and signed manifests.
   * Close `DEFERRED.md` `DEF-004` (`cedar-policy-symcc` + external `cvc5`) so endpoints and the commercial policy simulator share one SMT solver.

### 4. Two-Phase Enterprise Control Plane Architecture (Pillar 1)

| Capability | Phase 1: Zero-Infra Git/CI Binary (SVCA) | Phase 2: Persistent HA Server (`srx-control serve`) |
| :--- | :--- | :--- |
| **Deployment** | Single stateless binary inside existing customer CI (`15-min` setup, zero new servers) | Stateless Rust API + PostgreSQL + S3 Object-Lock (WORM) (SQLite for `<100`-seat pilots only) |
| **Scale Target** | `10–250` developers via Git and CI cadence | `100–5,000+` developers (`30–140` events/sec sustained, `1,000+` burst, `0.7–3.6 TB/yr` per `1,000` devs) |
| **Policy Rollout** | PR review + `cvc5` proof + signed `org-mdm.json` pushed via Jamf/Intune/Ansible | Staged fleet rollout, `2-of-3` Separation-of-Duties quorum approvals, LAN/VPN kill-switch |
| **Compliance Output** | SOC 2 `DSSE` evidence archive written to customer Git/S3/SIEM | Fleet Merkle rollup mapped to SOC 2, `ISO 42001`, and `EU AI Act` with `5–7 yr` WORM retention |
| **Oracle Pool** | Local `srx-oracle` only | Physically isolated ephemeral `srx-oracle-runner` workers holding zero Control Plane signing keys |
| **Identity & Ops** | Customer CI RBAC and Git commit signing | SSO/SCIM/RBAC plus customer-VPC Prometheus `/metrics` (`sync_lag`, `chain_seq`, `reload_failures`) |

### 5. Product Packaging, Two-Axis Pricing, and Offline Entitlement Contract

All pricing figures below are **`Target Model — Pre-Revenue Hypothesis`** subject to calibration during Pilots `#1–#3` (`OQ-B3`).

| Tier / SKU | Pillar | Annual Price (`Target Model`) | Deployment | Primary Deliverables |
| :--- | :--- | :--- | :--- | :--- |
| **Community `MIT`** | Base | `$0` | Local laptop / DIY Git | All `44` `MIT` crates, self-signed `OrgMdm`, local `srx-audit.db`, zero accounts. |
| **Design Partner Pilot** | Pillar 1 | `$15k–$50k` (`90 days`) | Zero-Infra CI/Git (SVCA) | Fixed scope, signed notarized bundles, weekly `srx-advisory.db`, `Cedar` packs, SOC 2 CLI, `4 hrs/wk` cap, `100%` Year-1 credit. |
| **Enterprise VPC** | Pillar 1 | `$25k–$75k` Base + Seat Bands | Self-hosted VPC (Phase 1 or 2) | Signed air-gap bundles, LTS SLA, `srx-advisory.db`, policy simulator, compliance packs, patent grant, indemnity, escrow. |
| **Sovereign Air-Gap** | Pillar 1 | `$100k+` Base + Seat Bands | Disconnected enclave | Dedicated offline archive delivery, higher-touch SLA, optional Year-2+ `--features fips` CMVP-provider builds. |
| **`Sharbh Gateway` (`metered` / `pack`)** | Pillar 2 | `Undisclosed` (post-`v0.1.0` GA) | Opt-in `api.sharbh.dev` or self-host | Prepaid PAYG (`metered`) or rolling-cap open-weight tier (`pack`, `wholesale_usd_micros`, [platforms.md](./platforms.md)). |

#### Seat-Counting and Enclave Rules (Pillar 1)

* **Human Developer Seat:** One unique human identity (`oidc_sub` or attested `device_pubkey`) active in a rolling `30-day` window across ingested audit streams or policy-sync clients. Contractors count when active human principals.
* **Exempt Principals:** Shared CI runners, headless service accounts, and spawned local subagents consume zero developer seats. Local workstation agents stay unlimited per licensed developer.
* **Governed Enclave / Pool Multiplier:** High-scale `DarkFactory` fleets expand Platform Base bands by number of Governed Policy Domains (regulated repositories or business units) and concurrent headless `srx-oracle-runner` pools. Zero token markup applies on `BYOK` or local inference at every tier.

#### Offline Entitlement State Machine (Pillar 1)

* **Customers `#1–#25` (`<$1M ARR`):** Enforce seat bands contractually through annual PO and private signed release download credentials. Skip custom license DRM plumbing until customer volume requires automation.
* **Post-25 Customers (`EntitlementManifestV1`):** Verify exclusively inside `srx-control` and `srx-mirror` (zero code in `MIT` crates). Use a two-tier offline trust chain (pinned Root key -> time-bounded Intermediate key + revocation list) signed with `ADR-0010` composite envelopes (or dual Ed25519 + ECDSA P-384). Persist a monotonic high-water timestamp to detect clock rollback without halting production.
  * **`T - 30d`:** Emit admin CLI, UI, and webhook renewal warning.
  * **`T + 0` to `T + grace_days` (`30–60d`):** Full operation with soft warning.
  * **`T > grace_days`:** Freeze *new* policy rollouts and *new* bundle ingestion; stamp excess-seat records `UNATTESTED_OVER_ENTITLEMENT` inside compliance exports. **Never** disable local `MIT` `srxd`, existing policy serving, emergency kill-switches, or audit ingestion.
  * **Zero-PII Renewal Receipt:** Emit a tiny signed count-only summary (`active_unique_signers_30d`, `policy_domains`) for customer transfer out of enclaves. Apply renewals live via `srx-control license verify && srx-control license apply <file>` with zero downtime.

#### LTS Support Scope Cap

* **Pre-`v1.0.0`:** Cap stabilization to `1` active branch (`6-month` security-only window, CVSS `>= 7.0` and critical data-loss fixes only; zero feature backports). Cover Linux `x86_64`/`arm64` and macOS `arm64` headless core only.
* **Post-`v1.0.0`:** Cap at `2` concurrent LTS branches (`12–18` months). Add Windows, Desktop GUI, and Mobile LTS only when funded by a `$100k+` contract. Lock `rust-toolchain.toml` and `Cargo.lock` per branch.

### 6. Go-To-Market Sequencing and Roadmap Alignment

Current [roadmap.md](./roadmap.md) partitions all `44` crates as **`34 + 3 + 2 + 5 = 44`**: `v0.1.0` includes `0A`–`0G` (including `srx-webview` in `0F` and `srx-debug`/`srx-wasm`/`srx-wit` in `0G`); `v0.2.0` holds `srx-design`, `srx-bots`, `srx-dream`; `v0.3.0` holds `srx-collab`, `srx-web`; `v0.4.0` holds `srx-voice`, `srx-computer`, `srx-remote`, `srx-cluster`, `srx-telemetry`.

| Stage | Roadmap Gate ([roadmap.md](./roadmap.md)) | Commercial Deliverable | Procurement Channel |
| :--- | :--- | :--- | :--- |
| **Phase 0** | `0.0.x` (`0A`–`0C` + `srx-verify` seams) | `MIT` CLI/TUI, sandbox, `Cedar`+`cvc5`, `ByoProxyInjected`, `6` open seams, `ADR-0015`, legal/signing kit | Free `MIT` adoption + `srx audit-report` Security handoff |
| **Phase 1** | CLI Pilot Track or re-sliced `v0.1.0` | `3–5` Design Partner pilots (`$15k–$50k`) using Zero-Infra Git/CI `srx-control` + signed air-gap bundles | Direct ACH/wire PO + `90-day` pilot order form |
| **Phase 1.5** | `v0.1.x` LTS | Commercial Regulated VPC annual subscriptions (`FinTech`, `HealthTech`, SaaS); optional post-GA `Sharbh Gateway` | AWS Marketplace Contract-Only Private Offer (`~3%` fee baked into list price; defer Azure/GCP until `$50k+` demand) |
| **Phase 2** | `v0.2.0–v0.4.0` | HA `srx-control serve`, remote oracle pools, `srx-telemetry`/`srx-remote`/`srx-cluster` integrations, Year-2+ FIPS | AWS Private Offer + direct PO / federal resellers for SCIF air-gap |

Note: Replace the term "BYOC" with **"Self-Hosted / Customer-VPC Deployment"** in all Pillar 1 buyer material because Pillar 1 operates zero SaaS control-plane tethers.

### 7. Unit Economics and Financial Model (`Target Model — Pre-Revenue Hypothesis`)

Table models Pillar 1 (Enterprise Control Plane and Air-Gap Supply Chain). Post-GA Pillar 2 (`Sharbh Gateway`) revenue and margin are incremental and tracked separately once launched.

| Metric | Milestone A (`10` Orgs) | Milestone B (`50` Orgs) | Milestone C (`150` Orgs) | Milestone D (`400` Orgs) |
| :--- | ---: | ---: | ---: | ---: |
| **Blended ACV** | `$25k` | `$35k` | `$45k` | `$50k` |
| **ARR** | `$250k` | `$1.75M` | `$6.75M` | `$20.0M` |
| **Gross Margin** | `~90%` | `~90%` | `~88%` | `~86%` |
| **Team Size** | `1–2` | `3–5` | `6–10` | `12–18` |
| **Primary COGS** | Signing certs, CI, object mirror (`<$5k/yr`) | Build infra, advisory pipeline, COI | Channel fees (`~3%`), support eng | Support eng, FIPS lab upkeep, reseller margins |

Self-hosted Pillar 1 deployment keeps per-customer hosting COGS near zero, preserving high bootstrapped margins without external venture funding.

### 8. Governance, Trademark, Legal, and Six-Origin Web Surface Boundary

* **Corporate and IP Readiness:** Incorporate operating entity (EIN, bank account, D-U-N-S). Execute founder IP assignment transferring commercial rights and marks while preserving the `MIT` grant on all `44` OSS crates.
* **License, Patent, and Trademark Wall:** Keep pure `MIT` and DCO-only sign-off on OSS pull requests (zero CLA barrier). Deliver explicit patent grants and IP indemnity inside the Commercial Enterprise MSA. Publish `TRADEMARKS.md` and register `Sharbh` and `srx` marks (Class 9 / Class 42) to prevent third-party "Sharbh Enterprise" confusion.
* **Signing, Insurance, Export, and Legal Kit:** Acquire Apple Developer ID + `notarytool` (`$99/yr`), Windows HSM Authenticode (`~$300–$600/yr`), dedicated YubiHSM/KMS release signing keys (separate from personal SSH commit keys), durable S3/R2 LTS storage, `$2M+` Tech E&O + Cyber COI, US BIS EAR `ECCN 5D002` filings (TSU for `MIT`, ENC 740.17 for closed Control Plane), automated source escrow for `srx-control`, and a four-document legal kit (Mutual NDA, `90-day` Pilot SOW, Self-Hosted MSA/SLA, Zero-Data-Access Security Addendum).
* **Six-Origin Isolation ([portal.md](./portal.md) and [platforms.md](./platforms.md)):** Keep `sharbhdev.github.io/sharbh` and `sharbh.dev` at `0 B` JS, zero trackers, zero cookies, and zero checkout widgets. Keep `app.sharbh.dev` (`srx-web`), `hub.sharbh.dev` (static signed catalog), `api.sharbh.dev` (`Sharbh Gateway`), and `console.sharbh.dev` (opt-in billing console) strictly origin-isolated with disjoint WebAuthn `rpId` values. Host private commercial mirrors and `srx-advisory.db` feeds on separate commercial origins.

---

### SWOT Analysis (Commercial and Go-To-Market)

Technical architecture SWOT lives in [sharbh.md](./sharbh.md). This table covers commercial, supply-chain, and procurement dimensions only.

| Quadrant | Evidence-Backed Commercial Assessment |
| :--- | :--- |
| **Strengths** | Near-zero Pillar 1 hosting COGS (self-hosted VPC/air-gap); zero token markup on `BYOK` and local inference; uncrippled `MIT` core builds fast developer trust and offers zero-vendor-death-risk continuity; pure-Rust binary portability fits regulated enclaves with tiny attack surface. |
| **Weaknesses** | Pre-revenue (`0.0.1`) with zero published `ADEMark` benchmarks or paying logos; solo maintainer bus factor triggers procurement risk reviews; pure `MIT` omits an explicit patent grant; signing pipeline currently uses GitHub Free Tier without Apple/Windows commercial certs. |
| **Opportunities** | High enterprise anxiety over cloud-indexed coding agents and secret leaks; rising regulatory demand (`SOC 2`, `ISO 42001`, `EU AI Act`) for cryptographically provable AI coding audit trails; budget shifts toward AWS/cloud committed spend Private Offers; developer adoption of multi-agent CLI workflows needing containment; optional post-GA `Sharbh Gateway` convenience demand. |
| **Threats** | Incumbent IDE vendors bundling free enterprise compliance dashboards inside existing seats; hyperscalers forking `MIT` `srxd` and selling managed wrappers; `12–18` month regulated enterprise procurement cycles starving bootstrapped cash flow; FIPS/CMVP delays or CVE spikes consuming lean engineering cycles. |

#### Strategic Takeaways

* **SO:** Lead Pillar 1 with zero-custody, zero-token-tax, `MIT`-survival security posture against cloud-indexed rivals for security-sensitive engineering teams.
* **WO:** Replace custom billing/SaaS ops with Phase-1 Zero-Infra CI `srx-control`, `90-day` fixed-scope pilots, source escrow, and `TRADEMARKS.md` to clear buyer risk fast.
* **ST:** Anchor the moat in continuous signed supply-chain curation, `cvc5` policy proof packs, and SLA accountability rather than easily cloned CRUD wrappers.
* **WT:** Cap LTS to `1` headless branch pre-`v1.0.0`, defer FIPS 140-3, HA servers, and hosted `Sharbh Gateway` billing until funded, and keep pilot scope focused on CLI/Sandbox/Verify.

---

### Competitive Positioning and Enterprise TCO

Rival commercial enterprise pricing fluctuates frequently and is marked `Undisclosed` where primary sources inside this repo do not pin a fixed figure (`P-06`).

| Platform | Commercial Pricing Shape | Token Markup | Hosting / Custody | Offline / Air-Gap | Audit / Policy Proof | Vendor Lock-In Exit |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Sharbh Enterprise (Pillar 1)** (`Target Model`) | Annual Platform Base + Seat Bands (`$25k–$100k+` base) | **None (`0%`)** on `BYOK`/local | Self-hosted VPC / air-gap | Full (`AirgapLocal` + signed bundles) | `Cedar`+`cvc5`, `DSSE` hash chain, `srx-oracle` | Keep running `MIT` `srxd` + exported files forever |
| **Cursor Enterprise** | Per-seat commercial tiers (`Undisclosed`) | Cloud plans (`Undisclosed`) | Cloud-coupled index & relay | No full air-gap | Proprietary dashboard | Closed IDE fork |
| **Claude Code Enterprise** | Commercial API / seat tiers (`Undisclosed`) | Model-vendor API | Anthropic cloud API | No offline frontier model | Vendor API logs | Closed CLI / API |
| **Codex / OpenAI Enterprise** | Commercial API / seat tiers (`Undisclosed`) | Model-vendor API | OpenAI cloud API | No offline frontier model | Vendor API logs | OSS CLI, cloud API |
| **DIY Self-Compiled `MIT` Sharbh** | `$0` license + internal eng hours | **None (`0%`)** | Self-managed | Full (manual build/sign) | Self-authored rules & logs | Full ownership; zero SLA/indemnity/notarization |

---

### Jobs-to-be-Done, Buyer Personas, and Switching Costs

Developer adoption personas live in [sharbh.md](./sharbh.md) and [gtm.md](./gtm.md). These four personas own commercial budget and approval.

| Buyer Persona | Primary Job (JTBD) | Commercial Friction | Switching Cost / Approval Gate | Sharbh Commercial Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **CISO / Security Architect** | Approve AI coding agents inside regulated repos without risking secret leaks or prompt injection. | Opaque cloud agents, unsigned binaries, no formal policy proofs or kill-switches. | AppSec review of any new internal server; CVE liability. | Zero-Infra Phase-1 CI binary, `Cedar`+`cvc5` proofs, signed `OrgMdm`, weekly `srx-advisory.db`. |
| **VP Engineering / Platform Lead** | Scale developer velocity across multiple agents without surprise token bills or IDE migrations. | Per-token markups, vendor lock-in, brittle shell wrappers around rival CLIs. | Developer pushback on forced editor switches; CI migration cost. | Works alongside existing IDEs and guest CLIs; predictable seat bands with zero token tax. |
| **Compliance Officer (`SOC 2` / `ISO 42001`)** | Pass audits showing who authorized which AI code changes under which policy version. | Manual screenshot collection, unverified agent logs, mutable local histories. | Auditor acceptance of new evidence schemas. | Hash-chained `srx-audit.db` -> `DSSE` / `in-toto` packs mapped to control IDs. |
| **Procurement / FinOps** | Sign low-risk annual contracts on predictable budgets with clear exit rights. | Unincorporated vendors, work-for-hire IP disputes, variable token invoices, multi-year lock-in. | Vendor onboarding, COI, security questionnaire (SIG/VSA). | Zero-Data-Access Addendum, `$2M+` COI, source escrow, AWS Private Offer, `MIT` exit proof. |

---

### STRIDE Threat Model (Commercial Control Plane and Supply Chain)

Local workstation `srxd` threats live in [sharbh.md](./sharbh.md). Gateway threats live in [platforms.md](./platforms.md). This table covers Pillar 1 commercial distribution, control-plane, and entitlement threats.

| STRIDE Category | Commercial Threat Vector | Controlling Components | Key Mitigation | Residual Risk |
| :--- | :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue fork markets itself as "Sharbh Enterprise"; forged offline entitlement or fake update archive. | `TRADEMARKS.md`, `srx-mirror`, `srx-control` | Registered marks; pinned two-tier offline root + `TUF`/`DSSE` + `ADR-0010` composite signatures. | Compromised customer trust-root provisioning channel. |
| **Tampering** | Compromised release CI injects backdoor into air-gap `.tar.zst` or poisons `srx-advisory.db` / `SKILL.md` feed. | Release pipeline, HSM/KMS, `srx-verify` | Reproducible builds, offline HSM release signing separate from SSH commit keys, CycloneDX 1.6 SBOM + SLSA attestation, anti-rollback `policy_epoch`. | Zero-day flaw inside upstream build toolchain or OS kernel. |
| **Repudiation** | Admin weakens `OrgMdm` policy or approves unreviewed internal `MCP` server without trace. | Phase-2 `srx-control`, `srx-audit.db`, S3 WORM | `2-of-3` Separation-of-Duties quorum signatures, monotonic WORM archival, active `policy_bundle_sha256` logged on every decision. | Colluding quorum admins inside customer org. |
| **Information Disclosure** | Air-gap SLA support bundle leaks proprietary source code or keys; `srx-oracle` leaks holdout tests to endpoints. | `srx diag bundle`, `RemoteOracleTransport` | `K-INV-12` secret scrubbing + mandatory `--inspect` flag; keep holdout suites inside isolated VPC runner pods holding zero signing keys. | Custom proprietary secret formats evading regex scrubbers. |
| **Denial of Service** | Audit ingestion flood at `1,000` devs overwhelms SQLite; license expiry disables kill-switch during active incident. | `srx-control serve`, `EntitlementManifestV1` | PostgreSQL + S3 WORM for `>=100` seats; bounded ingestion queues; attestation-only degradation never halts kill-switches or `srxd`. | Customer VPC storage exhaustion if WORM retention misconfigured. |
| **Elevation of Privilege** | Compromised `srx-oracle-runner` executing untrusted code steals Control Plane signing keys or DB credentials. | `srx-oracle-runner` isolation boundary | Separate ephemeral microVM/K8s worker pods; mTLS job pull only; zero DB write access and zero signing keys inside runners. | Hypervisor escape zero-day inside customer infrastructure. |

---

### Failure-Mode and Effects Analysis (Commercial and Business Continuity)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection Gate | Deterministic Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Design Partner consulting trap** | High | High | Stalls core product roadmap | Weekly hours tracker (`>4 hrs/wk` per pilot) | Fixed-scope `90-day` pilot SOW; decline bespoke work outside shared `MIT` roadmap. |
| **Solo-maintainer bandwidth collapse** | Critical | High | Missed `v0.1.0` and SLA breaches | Milestone slip `>4` weeks; LTS CVE backlog | Headless CLI pilot track; Phase-1 zero-infra CLI; cap LTS to `1` branch pre-`v1.0.0`. |
| **HSM / release signing key compromise** | Critical | Low | All customer update pipelines | Out-of-band transparency check; key-usage alerts | Revoke intermediate key via pinned root; rotate release keys; publish signed incident advisory. |
| **Zero-telemetry air-gap support overload** | High | Medium | Founder burns `20+ hrs/wk` in calls | Ticket hours per customer metric | Mandate `srx diag bundle --inspect` before live calls; price true SCIF air-gap at `$100k+`. |
| **Entitled seat drift in offline enclaves** | Medium | High | Revenue leakage (`NDR` drag) | Quarterly signed zero-PII count receipt | Attestation-only `UNATTESTED_OVER_ENTITLEMENT` stamp triggers audit-driven PO true-up. |
| **Community fork backlash ("open-core" perception)** | High | Medium | Loss of bottom-up adoption | GitHub/social feedback; contributor churn | Enforce Zero-Entitlement-Code-in-MIT CI audit; uphold DCO-only + Developer Permanence Pledge. |

---

### Six TRIZ Contradictions and Unified Business Model IFR

| # | Contradiction | Pattern | Mechanism | Accepted Secondary Trade-Off |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Uncrippled `MIT` Core vs. Defensible Moat | Extraction + Preliminary Action | Anchor moat in signed supply-chain bundles, curated `srx-advisory.db`, `cvc5` compliance proof packs, and vendor SLA/indemnity. | Release HSM discipline and continuous feed curation risk. |
| 2 | Zero Phone-Home Air-Gap vs. Accurate Seat Expansion | Inversion + Blessing in Disguise | Bind rolling `30-day` human signer keys to compliance co-signing; stamp excess seats `UNATTESTED_OVER_ENTITLEMENT` without halting `srxd`. | Key-rotation/deprovisioning hygiene required to avoid false counts. |
| 3 | Zero `BYOK` Token Markup vs. 10x Agent Output | Segmentation + Dynamics | Keep local dev agents unlimited and `BYOK`/local tokens pass-through; scale Pillar 1 by Governed Enclaves and CI `srx-oracle-runner` pools (and opt-in Pillar 2 post-GA). | Requires clear contractual definitions for Governed Enclaves. |
| 4 | Lean Bootstrapped Team vs. Enterprise Procurement / FIPS | Intermediary + Beforehand Cushioning | Delegate FIPS to upstream CMVP modules in Year 2+; use AWS Private Offers, COI, source escrow, and `MIT` exit proof. | `~3%` marketplace fee; dual FIPS build matrix in Year 2+. |
| 5 | Zero SaaS Custody vs. Low-Friction Team Adoption | Self-Service + Cheap Dispensables | Phase-1 stateless Git/CI binary (`15-min` deploy) promoting to Phase-2 HA VPC daemon using identical Git-native policy state. | Git-native mode has sync-interval kill-switch latency. |
| 6 | Guest-Agent Wrapper Wedge vs. Pure-Rust ADE Sovereignty | Inversion + Blessing in Disguise | Build Checkpoint `0C` as the sovereign local runtime hosting rival CLIs as untrusted guests; surface local benchmarks pulling users to native modules. | Ongoing upstream guest-CLI compatibility matrix upkeep. |

**Ideal Final Result (IFR):** All `44` `MIT` crates spread bottom-up as an uncrippled local kernel that contains and audits every coding agent a team runs. Pillar 1 requires zero SaaS custody, zero phone-home telemetry, zero `BYOK` token tax, and zero Day-1 VPC servers, earning high-margin annual revenue from continuously signed supply-chain provenance, curated threat intelligence, delegated compliance builds, and auditor-enforced cryptographic evidence packs. Post-`v0.1.0` GA, optional Pillar 2 (`Sharbh Gateway`) adds pure convenience revenue for teams wanting managed open-weight routing without altering `AirgapLocal` defaults.

---

## Alternatives Considered

All options below were evaluated during brainstorming and rejected with documented reasons.

### Alternative A: Venture-Scale Hypergrowth (`$50M–$100M+ ARR`)

* **Pros:** Higher capital budget for sales teams, compliance staff, and multi-cloud hosting.
* **Cons:** Forces investor-driven expansion, dilution, and pressure to monetize telemetry, tokens, or open-core locks.
* **Reason for Rejection:** Rejected by author: conflicts with the goal of a lean, bootstrapped, high-margin software company.

### Alternative B: Open-Core Runtime Split (Relicensing `srx-cluster`, `srx-collab`, or `srx-ui`)

* **Pros:** Creates a direct code feature wall inside the runtime workspace.
* **Cons:** Violates `P-01` (`MIT` core), splits community trust, increases fork incentives, and complicates `cargo deny` audits.
* **Reason for Rejection:** Rejected by author: violates `P-01` and weakens bottom-up developer adoption.

### Alternative C: Pure `MIT` Studio With Zero Commercial Product

* **Pros:** Zero private repository maintenance, zero commercial licensing machinery, and minimal legal surface.
* **Cons:** Caps revenue at consulting and sponsorships (`$200k–$2M/yr`), leaving no scalable product moat for `$1M–$20M ARR`.
* **Reason for Rejection:** Superseded during clarification: kept all `44` crates `MIT` while placing commercial supply-chain packaging, governance, and SLA commitments inside a separate product. Phase 1 reuses the Red Hat / Chainguard supply-chain model before adding a persistent server.

### Alternative D: Day-1 Hosted Multi-Tenant SaaS Control Plane, Managed Relay, and Cloud MicroVMs

* **Pros:** Lowers setup friction for small non-air-gapped teams.
* **Cons:** Adds 24/7 SRE on-call, SOC 2 Type II cloud-operations cost, subprocessor DPA liability, and cryptomining abuse risk on hosted microVMs.
* **Reason for Rejection:** Rejected by author: erodes bootstrapped margins and contradicts regulated zero-custody buyer requirements. (Optional post-`v0.1.0` GA `Sharbh Gateway` remains separated under Pillar 2 and `ADR-0014`.)

### Alternative E: Mandatory Token Markup and Forced Inference Proxy

* **Pros:** Captures revenue from every LLM call automatically.
* **Cons:** Compresses margins against hyperscalers and model vendors, creates perverse incentives to bloat prompts, and breaks `AirgapLocal`.
* **Reason for Rejection:** Rejected by author: conflicts with `P-08` and `P-10` (minimal token overhead). Contrasted with opt-in post-GA `Sharbh Gateway` (`metered`/`pack`, zero markup on `BYOK`/local).

### Alternative F: Seat-Only Pricing and Hard Runtime License Lockouts

* **Pros:** Simple price sheet and strict mechanical enforcement.
* **Cons:** Under-prices small high-assurance teams (`25` devs running heavy CI fleets); hard lockouts fail in air-gapped enclaves and disable safety controls during incidents.
* **Reason for Rejection:** Rejected by author: violates `P-08` and CISO incident-safety requirements.

### Alternative G: Year-1 Custom NIST CMVP FIPS 140-3 Validation and `FedRAMP`

* **Pros:** Unlocks direct federal and defense contracts earlier.
* **Cons:** Costs `$150k–$500k+` and `18–36` months per platform boundary; conflicts with `deny.toml`, `ADR-0010`, and `BLAKE3` (`srx_proto::ContentDigest`).
* **Reason for Rejection:** Rejected after 7-Goldfish audit: unviable for bootstrapped Year-1 economics. Year 1 ships CNSA 2.0 / PQC-ready notarized air-gap bundles; Year 2+ delegates FIPS to upstream CMVP modules (`aws-lc-rs/fips` or OS FIPS crypto) under `ADR-0015`.

### Alternative H: Day-1 Multi-Cloud Marketplace BYOC Metering

* **Pros:** Broad cloud procurement coverage across AWS, Azure, and GCP.
* **Cons:** Runtime `MeterUsage` / `RegisterUsage` calls violate air-gap rules; parallel multi-cloud listings add maintenance overhead before a buyer requests them.
* **Reason for Rejection:** Rejected after 7-Goldfish audit: close Pilots `#1–#3` via direct ACH/wire, use AWS Contract-Only Private Offers next, and defer Azure/GCP until required by a `$50k+` buyer.

---

## Non-Functional Requirements

### Security and Privacy

* **Zero Custody (Pillar 1):** Zero customer source code, bearer keys, prompts, or telemetry leave customer VPC or air-gap infrastructure.
* **Zero Entitlement Code in `MIT`:** CI audits confirm zero commercial licensing, telemetry, or expiry code inside the `44` `MIT` runtime crates and `7` `MIT` repo tools.
* **Least-Privilege Isolation:** Untrusted `srx-oracle-runner` worker pods hold zero Control Plane signing keys, zero DB write credentials, and reset state after every probe.
* **Supply-Chain Integrity:** Separate offline HSM/KMS release signing keys from personal SSH commit keys. Verify all offline bundles against pinned two-tier root keys using `Sharbh Hub`'s `TUF` + `DSSE v1 PAE Ed25519` hierarchy ([platforms.md](./platforms.md)) plus `ADR-0010` composite envelopes where PQC applies, with monotonic anti-rollback epoch counters.
* **Tighten-Only Enforcement:** `ConfigLayer::OrgMdm` narrows autonomy, sandbox, and egress axes only; malformed or unsigned bundles fail closed without weakening `baseline.cedar`.

### Performance and Storage Scale

* **Phase-1 CI Latency:** Stateless `srx-control` policy validation (`cvc5`) and `org-mdm.json` signing finish in under `15` minutes end-to-end inside customer CI.
* **Phase-2 Throughput (`1,000` Developers):** Support `30–140` audit events/sec sustained and `1,000+` events/sec burst across PostgreSQL plus S3 Object-Lock (WORM), handling `2–10 GB/day` (`0.7–3.6 TB/yr`; `5–25 TB` for `5–7` year regulated retention).
* **Bundle Size Discipline:** Metadata-only `WeightManifest` / `ModelManifest` archives stay in the KB/MB range (zero multi-GB model weights bundled).
* **Local Runtime Impact:** `MIT` `srxd` stays under `<50 MB` idle RSS with zero entitlement overhead; `OrgMdm` hot-reload swaps atomically (`ArcSwap`) without dropping live `srx-pty` sessions.

### Observability

* **Customer-VPC Metrics:** Phase-2 `srx-control serve` exposes Prometheus `/metrics` (`audit_outbox_pending`, `audit_chain_verified_seq`, `control_plane_sync_lag_secs`, `policy_reload_failures_total`, `entitlement_grace_days_remaining`, `oracle_pool_queue_depth`, `policy_sim_drift_count`).
* **Digest Attribution:** `DaemonStatus`, `srx doctor --json`, and `audit_events.ext_jcs` record `org_mdm_sha256`, `policy_bundle_version`, `policy_bundle_sha256`, and `advisory_db_sha256`.
* **Air-Gap Diagnostics:** `srx diag bundle --inspect` emits a customer-readable, `K-INV-12`-scrubbed snapshot containing zero code, zero paths, zero prompts, and zero secrets.

### Rollout and Rollback

* **Compatibility Window:** Enforce `N-1` `proto_minor` compatibility between `srx-control` and `MIT` `srxd` endpoints using `srx-enterprise-schemas` golden vectors.
* **Atomic Updates and Fail-Closed Rollback:** Stage and verify offline `.tar.zst` bundles before swapping active symlinks or tables. Failed signature or schema checks keep the previous valid bundle active and emit `AuditCategory::ConfigDrift`.
* **Database Backups:** Take automated pre-migration backups (`VACUUM INTO` on SQLite pilots; `pg_dump` / snapshot on PostgreSQL HA) before every Control Plane schema bump.
* **Zero-Downtime Renewal:** Hot-reload `EntitlementManifestV1` via `srx-control license verify && srx-control license apply <file>` with zero process restart.

---

## Future Improvements

* **Revenue-Gated Single-Tenant Managed Relay:** Offer an optional Sharbh-operated single-tenant `srx-relay` instance only after recurring revenue funds dedicated 24/7 SRE headcount.
* **Additional Compliance Framework Packs:** Add `ISO 42001`, `EU AI Act`, and `FedRAMP` evidence crosswalk templates after SOC 2 packs pass auditor reviews with early Design Partners.
* **Additional Cloud Marketplaces:** Onboard Azure Marketplace and GCP Marketplace private offers once a `$50k+` committed customer requires them.
* **Expanded LTS Coverage:** Add Windows, Desktop GUI (`srx-ui`), and Mobile (`srx-mobile`) LTS tracks strictly when funded by `$100k+` annual enterprise contracts.

---

## Detailed Implementation Plan

This section enumerates every repository file, schema contract, external commercial prerequisite, and verification gate required to implement this business model. No implementation code appears here; schemas, trait boundaries, and CLI contracts specify the exact changes.

### Target Files to Create or Modify (Public `MIT` Repository)

#### Group A — Design, Governance, ADR, and Doc-Hygiene Updates

1. **`design/business.md` (Create — This Document)**
   * **Scope:** Canonical commercial strategy document covering the two-pillar revenue model, `MIT` vs. paid boundary, and five commercial frameworks.
2. **`design/README.md` (Modify)**
   * **Scope:** Design index.
   * **Proposed Changes:** Register `[business.md](./business.md)` right after `[gtm.md](./gtm.md)` inside `Technical Design Documents`.
3. **`design/sharbh.md` and `design/gtm.md` (Modify)**
   * **Scope:** Technical concept brief and GTM strategy.
   * **Proposed Changes:** Link TCO and optional commercial rows to `[business.md](./business.md)`. Reconcile stale `Z3` policy mentions to `cedar-policy-symcc` + `cvc5` (`ADR-0007`).
4. **`design/roadmap.md` and `AGENTS.md` §6 (Modify)**
   * **Scope:** Release sequencing and SemVer gates (`34 + 3 + 2 + 5 = 44`).
   * **Proposed Changes:** Define a supported CLI pilot track around Checkpoint `0C` + `srx-verify` DSSE/SBOM/advisory seams (or approve an explicit `v0.1.0` re-slice) without losing exact `44`-crate accounting.
5. **`adr/0015-commercial.md` (Create) and `adr/README.md` (Modify)**
   * **Scope:** Architecture Decision Record and index (renumbered past `ADR-0012` font, `ADR-0013` arcade, and `ADR-0014` platforms).
   * **Proposed Changes:** Lock (a) the `CryptoProvider` seam and `BLAKE3` non-cryptographic CAS deduplication boundary (leaving `deny.toml` unchanged for `MIT` builds and preparing optional Year-2+ `aws-lc-rs/fips` commercial profile), (b) `cedar-policy-symcc` + `cvc5` shared solver alignment (`ADR-0007`), and (c) the Zero-Entitlement-Code-in-MIT wall with one-way private-repo consumption. Register `ADR-0015` in `adr/README.md`.
6. **`GOVERNANCE.md` (Modify) and `TRADEMARKS.md` (Create)**
   * **Scope:** Governance, brand, and IP stewardship.
   * **Proposed Changes:** Document the pure `MIT` `44`-crate covenant, DCO-only OSS contribution rule (zero CLA), Commercial MSA patent grant/indemnity split, corporate entity handoff, two-repo wall, and `Sharbh` / `srx` mark rules separating official signed distributions from third-party `MIT` forks.
7. **`.srx/ste-glossary.toml` (Modify)**
   * **Scope:** Project ASD-STE100 Technical Names dictionary.
   * **Proposed Changes:** Declare commercial Technical Names (`ARR`, `ACV`, `ACH`, `CMVP`, `COI`, `D-U-N-S`, `DCO`, `E&O`, `EAR`, `ECCN`, `EDP`, `EIN`, `EU AI Act`, `FIPS`, `FedRAMP`, `GHSA`, `HSM`, `ISO 42001`, `KMS`, `LTS`, `MDM`, `MSA`, `NDR`, `NIST`, `OCI`, `OSV`, `PO`, `SCIF`, `SCIM`, `SIEM`, `SLA`, `SOC 2`, `SOW`, `SSO`, `SVCA`, `TSU`, `VPC`, `WDAC`, `WORM`).
8. **`specs/README.md`, `specs/kernel.md`, `specs/sandbox.md`, `specs/verify.md`, `specs/compute.md` (Modify)**
   * **Scope:** Stale specification hygiene.
   * **Proposed Changes:** Add `OrgMdm (4)` where `ConfigLayer` omits it (matching `crates/srx-proto/src/policy.rs`), and replace stale `OPA`/`Z3` references (`specs/sandbox.md` Mermaid, `specs/verify.md` `V-INV-11`/`V-TEST-11`) with `cedar-policy-symcc` + `cvc5` per `ADR-0007`.

#### Group B — Six Open `MIT` Extension Seams (Pre-`v0.1.0` Schema Freeze, Zero Entitlement Code)

9. **`crates/srx-proto/src/policy.rs` and `crates/srx-proto/src/daemon_rpc.rs` (Modify)**
   * **Scope:** Interop wire schemas and `admin.sock` RPC contracts.
   * **Proposed Changes:** Add the versioned `srx-enterprise-schemas` contract section (`OrgMdmEnvelopeV1`, `AuditBatchExportV1`, `AdvisoryDbManifestV1`, `ModelManifestV1`, `SignedRegistryIndexV1`, `PolicyDecisionLogV1`) with `N-1` `proto_minor` compatibility and golden vectors. Add `CMD_POLICY_RELOAD`, `CMD_EMERGENCY_FREEZE`, and `CMD_AUDIT_EXPORT` opcodes. Extend `DaemonStatus` with `org_mdm_sha256`, `policy_bundle_version`, `policy_bundle_sha256`, and `advisory_db_sha256`.
10. **`crates/srx-kernel/src/mdm.rs` and `crates/srx-kernel/src/config.rs` (Modify)**
    * **Scope:** Unified `OrgMdm` loader and tighten-only config resolution.
    * **Proposed Changes:** Replace fragmented `#[serde(deny_unknown_fields)]` JSON/TOML parsing with `OrgMdmEnvelopeV1` (`policy_epoch: u64` anti-rollback, `expires_ns`, key-rotation chain, LLM rules, kill-switch blocklist). Fix `DefaultConfigResolver::resolve` to enforce strict `P-02` tighten-only semantics for `OrgMdm`. Add Windows `SYSTEM`/`Administrators` owner SID and DACL checks in `mdm.rs`.
11. **`crates/srx-policy/src/engine.rs` (Modify)**
    * **Scope:** Hot-reloadable deny-wins `Cedar` overlays and `PolicyDecisionLogV1`.
    * **Proposed Changes:** Replace static `PolicySet` storage with `ArcSwap<PolicySet>`, implement `reload_bundle` with `TrustRoot` signature verification and anti-rollback epoch checks, and reject any overlay rule that is not `Effect::Forbid` or `@advice` (protecting `baseline.cedar`'s catch-all `permit`). Add `PolicyMode::Observe` and opt-in `K-INV-12`-scrubbed `PolicyDecisionLogV1` emission with active `policy_bundle_version` and `policy_bundle_sha256`.
12. **`crates/srxd/src/lib.rs` (Modify)**
    * **Scope:** Daemon wiring, hot-reload, and kill-switch handling.
    * **Proposed Changes:** Wire `FsMdmPolicyLoader` into `DaemonRuntime::open()` instead of `None`, replace the dummy `[0u8; 32]` key in `CedarPolicyEngine::new` with a verified operator/org key, add `CMD_POLICY_RELOAD` / `CMD_EMERGENCY_FREEZE` handlers (suspending active leases and blocking `srx-proxy` egress on valid signed freeze orders), and emit `AuditCategory::ConfigDrift` plus reload failure counters on rejected bundles.
13. **`crates/srx-store/src/audit_db.rs` (Modify)**
    * **Scope:** Multi-table chain verification and cursor export.
    * **Proposed Changes:** Add `AuditExporter` covering all seven hash-chained tables (`audit_events`, `breaker_events`, `oracle_receipts`, `compute_receipts`, `verify_receipts`, `attestations`, `tombstones`) with `verify_all_chains()` and paginated `export_table_range(table, since_seq, limit)` emitting signed `AuditCheckpointCursor` metadata (`device_id`, `table`, `start_seq..=end_seq`, `head_hash`).
14. **`crates/srx-verify/src/advisory.rs`, `crates/srx-verify/src/dsse.rs`, `crates/srx-verify/src/sbom.rs`, and `DEFERRED.md` (Modify)**
    * **Scope:** Verified offline advisory bundles, SBOM attestation, and `DEF-004`.
    * **Proposed Changes:** Verify external `TUF` + `DSSE v1 PAE Ed25519` signatures ([platforms.md](./platforms.md)) and on-disk SHA-256 hashes inside `AdvisoryStore::open_read_only()` before atomic staging/import. Close `DEF-004` by wiring `cedar-policy-symcc` + pinned external `cvc5` inside `VerifyLane::Lane1`.
15. **`crates/srx-llm/src/catalog.rs` and `crates/srx-llm/src/cas.rs` (Modify)**
    * **Scope:** Signed metadata-only model allowlists.
    * **Proposed Changes:** Add an offline `TUF` + `DSSE`-verified `WeightManifest` / `ModelManifestV1` loader (KB/MB metadata only, zero weights) supplementing `StaticModelCatalog`. Check `WeightCasStore::import()` SHA-256 digests against the active positive allowlist when required by `OrgMdm` (`P-13`).
16. **`crates/srx-mcp/src/skill.rs` and `crates/srx-mcp/src/manager.rs` (Modify)**
    * **Scope:** Signed internal `SKILL.md` and `MCP` registries.
    * **Proposed Changes:** Add optional `attestation: Option<OfflineProofBundle>` plus `TrustRoot` verification on `SkillInstallRequest` and `ManagedServerConfig`. Enforce valid org signatures whenever `OrgMdm` enables `require_signed_skills` or `require_signed_mcp`.
17. **`crates/srx-oracle/src/barrier.rs` (Modify)**
    * **Scope:** Remote blind-holdout enclave transport.
    * **Proposed Changes:** Add `RemoteOracleTransport` implementing `OracleBarrier` (sending `AuthorView` + worktree bundle digest over mTLS and validating `TrustRoot`-signed `AuditorView` + `OracleReceipt`), keeping secret holdout fixtures off macOS/Windows `LocalBestEffort` laptops.
18. **`crates/srx/src/main.rs` (Modify)**
    * **Scope:** CLI subcommands for operators and champions.
    * **Proposed Changes:** Add `srx audit export --since-seq <u64>`, `srx audit-report` (champion-to-Security confinement summary), `srx bundle verify` / `srx bundle import`, and `srx diag bundle --inspect` (zero code, zero paths, zero prompts, zero secrets, `K-INV-12`-scrubbed).
19. **`crates/srx-xtask/src/release.rs` and `scripts/README.md` (Modify)**
    * **Scope:** Reproducible air-gap release assembly.
    * **Proposed Changes:** Add reproducible `sharbh-airgap-bundle-vX.Y.Z.tar.zst` packager bundling signed binaries, `oci-layout` image tarball, `srx-advisory.db`, `WeightManifest` / `ModelManifestV1`, CycloneDX 1.6 SBOM + VEX, SLSA provenance, and offline verifier metadata. Document paid signing storage and hardware-backed key separation in `scripts/README.md`.

### External Prerequisites (Outside the Public `MIT` Repository)

* **Corporate, IP, Trade, and Insurance Setup:** Form operating entity (EIN, bank, D-U-N-S), execute founder IP assignment (preserving `MIT` grant on OSS crates), file `Sharbh` and `srx` trademarks (Class 9 / Class 42), bind `$2M+` Tech E&O + Cyber Liability COI, submit US BIS EAR `ECCN 5D002` filings (TSU for `MIT`, ENC 740.17 for closed Control Plane), configure automated source escrow for `srx-control`, and prepare the four-document legal kit (Mutual NDA, `90-day` Pilot SOW, Self-Hosted MSA/SLA, Zero-Data-Access Security Addendum).
* **Commercial Signing and Distribution Pipeline:** Procure Apple Developer ID Application + Installer certs (`notarytool` stapling), Windows HSM Authenticode cert, dedicated YubiHSM/KMS release signing root, and durable immutable S3/R2 + private OCI mirror storage.
* **Opt-In Sibling `MIT` Repositories (`ADR-0014`):** `SharbhDev/sharbh-hub` (static `TUF` + `DSSE` catalog snapshot) and `SharbhDev/gateway` (post-`v0.1.0` GA `metered`/`pack` gateway).
* **Private Commercial Repository (`sharbh-enterprise`):**
  * `srx-control` (Phase 1 stateless Git/CI binary -> Phase 2 HA `serve` mode with PostgreSQL + S3 Object-Lock WORM, `2-of-3` SoD quorum, SSO/SCIM/RBAC, Prometheus `/metrics`, `EntitlementManifestV1` attestation-only degradation).
  * `srx-mirror` (automated OSV/RustSec/GHSA -> signed `srx-advisory.db` builder reusing `Sharbh Hub` `TUF` + `DSSE` schemas and customer-scoped release distribution mirror).
  * `srx-oracle-runner` (Phase 2 isolated ephemeral microVM/K8s worker pods holding zero Control Plane signing keys).

### Verification Plan

* **Docs, Sync, and Standards Gates:**
  * Run `cargo xtask docs check`, `cargo xtask track check`, and `cargo xtask validate` in a dedicated Git worktree (`~/Knowledge/worktrees/sharbh-<slug>`).
  * Verify `design/business.md`, `adr/0015-commercial.md`, and `TRADEMARKS.md` pass `srx-docgen` headers, Mermaid syntax, link checks, and banned-term scans.
* **License, Clean-Room, and Zero-Entitlement Audits:**
  * Run `cargo deny check licenses bans sources` on root `Cargo.toml` and `crates/srx-pqc-sys/Cargo.toml`.
  * Verify zero commercial crate names, zero license-key parsers, and zero phone-home endpoints appear inside `crates/` via `cargo tree` and static symbol/string audit.
* **Unit, Contract, and Integration Tests (`cargo test`):**
  * `srx-proto`: golden-vector serialization and `N-1` `proto_minor` compatibility tests for `srx-enterprise-schemas`.
  * `srx-kernel` + `srx-policy` + `srxd`: tighten-only `OrgMdm` rejection tests (verifying `OrgMdm` cannot loosen axes), Windows ACL check tests, anti-rollback `policy_epoch` tests, non-`Effect::Forbid` overlay rejection tests, live `CMD_POLICY_RELOAD` + `CMD_EMERGENCY_FREEZE` tests without dropping `srx-pty`, and active-digest assertions in `DaemonStatus`.
  * `srx-store`: `AuditExporter` chain verification and cursor pagination across all seven `srx-audit.db` tables.
  * `srx-verify` + `srx-llm` + `srx-mcp`: tampered/unsigned/rolled-back bundle rejection tests for `srx-advisory.db`, `WeightManifest` / `ModelManifestV1`, `WeightCasStore`, `SKILL.md`, and `MCP`; `DEF-004` `cvc5` policy equivalence tests.
  * `srx-oracle`: `RemoteOracleTransport` mTLS round-trip tests confirming zero holdout fixture leakage to endpoints.
  * `srx`: `srx diag bundle --inspect` canary tests confirming `K-INV-12` strips planted secrets, prompts, code, and absolute paths.
* **End-to-End Air-Gap Rehearsal:**
  * Assemble one `sharbh-airgap-bundle-vX.Y.Z.tar.zst` archive, transfer it to an egress-blocked container (`AirgapLocal`), verify detached signatures offline, import via `srx-control bundle import`, and execute CUJs `1–4` end-to-end.
* **Pre-Commit Hygiene:**
  * Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `.githooks/pre-commit`, SSH-signed commit verification (`Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>`), and rebase/push to `origin/main` per `worktree-commit`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Model |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar authorization underpins verifiable `OrgMdm` policy bundles and `cvc5` enterprise compliance proofs. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL capability isolation anchors Sharbh's zero-custody containment wedge for regulated enterprise teams. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults ground tighten-only `OrgMdm` precedence and air-gap safety. |

---

<!-- Provenance: Reconciled against origin/main (12c836bf), design/gtm.md, design/platforms.md (ADR-0014), and design/roadmap.md (34+3+2+5=44) -->

*Drafted with EGM*
