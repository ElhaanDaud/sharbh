# Sharbh Trinity Enterprise Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-24
* **Version:** `0.0.1`
* **Status:** Proposed (Pre-Revenue)
* **Standard:** ASD-STE100 Issue 9
* **References:** [Business Model](./business.md) | [Dedicated Platforms](./platforms.md) | [Release Roadmap](./roadmap.md) | [Venture Readiness](./venture.md) | [GTM Strategy](./gtm.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Shulni Business Model](https://github.com/SharbhDev/shulni/blob/main/design/business.md) | [Prangri Business Model](https://github.com/SharbhDev/prangri/blob/main/design/business.md)

> [!NOTE]
> All ARR, pricing, ACV, margin, and headcount figures in this document represent a **Target Model — Pre-Revenue Hypothesis**. Sharbh, Shulni, and Prangri claim zero revenue, zero ARR, and zero customers during pre-ADE `0.0.1`.

---

## Overview

This document defines the staged 5-horizon enterprise architecture across the Sharbh Trinity (`Sharbh`, `Shulni`, and `Prangri`). It maps the path from `$0` to `$200M` annual recurring revenue (`ARR`) in two regimes:

* **Regime 1 (Bootstrapped, Horizons `H1–H2`, `$0` to `$20M` ARR):** Default-alive company of `1–25` staff. Self-hosted customer deployment only.
* **Regime 2 (Optional Scale-Up, Horizons `H3–H5`, `$20M` to `$200M` ARR):** Activated after an explicit capital and expansion gate (`>$15M` ARR, `>120%` net revenue retention, and `<12` month payback).

All three open-source runtimes stay pure `Apache-2.0` with zero entitlement code ([ADR-0019](../adr/0019-licensing.md), [ADR-0020](../adr/0020-commercial.md)). External material states the boundary plainly: **"100% Apache-2.0 Developer Runtime + Commercial Enterprise Control Plane and Living Intelligence."** Paid components live inside the private repository `SharbhDev/sharbh-enterprise`, which consumes versioned `Apache-2.0` crates one-way with `NOTICE` attribution.

Target revenue weights follow market benchmarks instead of equal splits:

* **`Sharbh Enterprise Suite`:** `$185M–$190M` ARR (`92%–95%`).
* **Act-2 `Shulni` and `Prangri` Regulated Add-Ons:** `$10M–$15M` ARR (`<= 8%`), unlocked strictly after `M4` and `G14` record `Measured` passes.

### Document Ownership Matrix

This document owns the enterprise horizon architecture. Sibling files link here rather than copy SKU or horizon tables.

| Document | Single-Source Scope |
| :--- | :--- |
| `design/enterprise.md` (this doc) | `H1–H5` horizons, gate crosswalks, 3-axis SKU taxonomy, `sharbh-enterprise` topology, custody matrix, and pre-`v1.0.0` seam list. |
| [business.md](./business.md) | Entity setup, legal/escrow checklists, Regime 1/2 unit economics, and commercial risk frameworks. |
| [platforms.md](./platforms.md) | Public/opt-in Six-Origin matrix, `Sharbh Hub`, and `Sharbh Gateway` contracts ([ADR-0014](../adr/0014-platforms.md)). |
| [adr/0020-commercial.md](../adr/0020-commercial.md) | Zero-entitlement CI gate, one-way private repository wall, and Act-2 stop-loss rule. |
| `adr/0023-enterprise.md` (reserved) | Future lock for `H4` Dedicated Cloud invariants and `#26+` offline attestation (skips reserved `0021-morph` and `0022-mesh`). |
| [shulni/design/business.md](https://github.com/SharbhDev/shulni/blob/main/design/business.md) | `Shulni` zero-royalty compiler posture, `LLVM-exception` scope, and Act-2 rationale. |
| [prangri/design/business.md](https://github.com/SharbhDev/prangri/blob/main/design/business.md) | `Prangri` zero-royalty toolkit posture and `G14`/`M4` rationale. |

### Buyer-Facing Value Translation Table

External sales material replaces internal names with plain buyer outcomes on first use.

| Internal Term | Plain Buyer Outcome |
| :--- | :--- |
| `srx-control serve` | Self-hosted high-availability policy server that connects corporate identity (`OIDC`/`SCIM`) to agent rules. |
| `srx-fleet-agent` | Optional outbound-only daemon sidecar that receives signed policy reloads and `<5s` freeze commands. |
| `srx-oracle-pool` | Isolated Customer-VPC test pool that blocks code agents from access to acceptance tests. |
| `2-of-3` quorum / `1-of-3` freeze | Dual-approval control for normal policy changes plus single-key emergency stop for active incidents. |
| Inline FinOps circuit-breaker | Hard spend and retry limit that stops runaway agent loops in milliseconds and switches to local models. |
| `DEP-VPC` / `DEP-CLOUD` | Turnkey Customer-VPC appliance (zero vendor custody) or optional `H4` control-plane-only single-tenant cloud. |
| `20`-gate HMI compliance pack | Signed automated report that proves contrast, color-blind safety, non-occlusion, and content-security checks. |

---

## The Problem

Phase-1 static notarization, triaged Vulnerability Exploitability eXchange (`VEX`), and CI validation stall around `$15M–$30M` ARR. Six bottlenecks block a `$200M` ARR enterprise business under the current `design/business.md` posture:

1. **MDM latency and single-key governance:** Mobile Device Management (`MDM`) check-ins take `15` minutes to `24+` hours. Large enterprises (`1,000+` developers) require instant fleet revocation and multi-person (`2-of-3`) policy approval.
2. **Low ACV and AI seat compression:** Current pricing (`$150–$200/dev/yr`, `$48k–$68k` blended ACV) requires `2,200–2,350` regulated logos for `$150M+` ARR. Pure seat pricing loses expansion revenue when parallel agents raise output per engineer.
3. **Custody and margin traps:** Vendor-hosted Dedicated Cloud or sandbox compute adds `$3k–$8k/mo` raw cloud COGS per tenant and triggers Data Processing Agreements (`DPAs`), HIPAA Business Associate Agreements (`BAAs`), and `$1.5M–$6M+` `FedRAMP` audits. Standalone observability and WORM storage lose to Datadog, Grafana, and S3 Object-Lock. Pre-`$15M` ARR `24x7` support (`$1.8M–$3.0M/yr` floor) and in-house Forward-Deployed Software Engineer (`FDSE`) consulting cut gross margins.
4. **Open-source free-riding and seat leakage:** Pure `Apache-2.0` runtime seams let hyperscalers recompile `srxd` and let third parties build `Headscale`-style wrappers. Without a clear non-blocking seat-count contract, large organizations under-report seats or delay purchase orders.
5. **Unverified Act-2 TAM and lifecycle gaps:** Benchmarks for `Ferrocene` (`$3M–$10M`), `AdaCore` (`~$40M–$60M`), `IAR` (`~$45M–$50M`), and royalty-free `Qt` cap realistic `Shulni`/`Prangri` upside at `$5M–$15M` ARR. `Shulni` has high `G2` risk, `Prangri` depends on `Shulni` (`ADR-0003`), and `6–18` month LTS windows fail `5–15` year embedded lifecycles.
6. **Pre-`v1.0.0` runtime seam limits:** `srxd` reads `srx-advisory.db` into memory with a `16 MiB` cap (`crates/srxd/src/lib.rs:171-209`). `deny.toml` (`lines 79–82`), `sbom.rs` (`lines 30–33`), and non-FIPS `BLAKE3` hashes conflict with FIPS 140-3 builds. `srx-proto` and the `7`-table `srx-audit.db` schema freeze at `v1.0.0`.

---

## Goals

* **Two-regime revenue path:** Define `Regime 1` (`H1–H2`, `$0` -> `$20M` ARR, bootstrapped) and `Regime 2` (`H3–H5`, `$20M` -> `$200M` ARR, optional scale-up after explicit capital gate).
* **Preserve zero-entitlement `Apache-2.0` cores:** Keep `Sharbh`, `Shulni`, and `Prangri` open-source repositories free of license checks, expiry timers, account gates, and default telemetry (`check_zero_entitlement_boundary`).
* **Reach sustainable `$200M` unit economics:** Target `$185M–$190M` ARR from `Sharbh Enterprise Suite` and `$10M–$15M` ARR (`<= 8%`) from gated Act-2 suites. Move `H2–H5` pricing to `$480–$900/dev/yr` across modular attach SKUs (`$250k–$350k` blended ACV across `550–750` logos) at `75%–85%` target gross margin.
* **Lock a 2-meter order form:** Limit primary commercial meters to **Governed Active Developers** (soft-cap annual true-up inside `srx-control`; zero `srxd` lockout) and **Isolated Security Enclaves / Concurrent Remote Oracle Runner Lanes**.
* **Protect zero-custody posture by default:** Ship Turnkey Customer-VPC Appliances (`DEP-VPC`) across `H1–H3`. Gate optional **Control-Plane-Only Single-Tenant Dedicated Cloud** (`DEP-CLOUD`) strictly at `H4` (`>= $50M–$100M` ARR, `$250k+` ACV floor, customer `CMK`/`EKM`, zero source/prompt/key ingress, verified self-hosted exit).
* **Monetize upstream governance over commodity dashboards:** Export open `OTLP`, `OCSF`, `FOCUS`, `OSCAL`, and `DSSE` records to customer tools and S3 Object-Lock buckets. Charge for inline FinOps circuit-breakers, outcome-adjusted ROI, causal blast-radius forensics, and isolated verification pools.
* **Keep support margins above `65%–75%`:** Use `8x5`/`12x5` response-only SLAs and automated `CMD_DIAG_BUNDLE` triage in `H1–H2`. Gate `24x7` P1 SLA at `>= $15M–$20M` ARR (`+20%` uplift, `$50k` floor, `$250k+` ACV). Cap Technical Account Managers (`TAMs`) at `1` per `$3M–$5M` ARR and route custom integration to Certified SI Partners.
* **Reserve pre-`v1.0.0` `Apache-2.0` seams:** Schedule streaming `srx-advisory.db` hashing, `SHA-256` on all security boundaries, `OrgMdm` multi-sig (`2-of-3`/`1-of-3`) + monotonic `policy_epoch` + optional dead-man lease, `CMD_POLICY_RELOAD`/`CMD_EMERGENCY_FREEZE`, and `compute_receipts.ext_jcs` FinOps/trace tags before `v1.0.0` freeze.
* **Gate Act-2 suites on measured proof:** Block paid `Shulni` and `Prangri` SKUs until `M4` (`G0`, `G2`, `G14`) records a `Measured` pass (`crates/srx-xtask/src/sn.rs` wired and physical `G14-HW-PI-ZERO` passed).

---

## Non-Goals

* Sharbh does not add license checks, expiry warnings, phone-home telemetry, or runtime lockouts inside `Apache-2.0` crates (`srxd`, `srx-sn`, `sn-base`, `srx-sbc`).
* Sharbh does not charge `BYOK` token markups, local inference fees, or per-device embedded royalties.
* Sharbh does not build standalone APM dashboards, FinOps BI platforms, WORM log storage backends, or custom OCI registries.
* Sharbh does not operate Dedicated Cloud or vendor-hosted multi-tenant oracle/sandbox compute pools during `H1–H3`.
* Sharbh does not ingest customer source code, bearer keys, or prompts into Dedicated Cloud control-plane cells at any horizon.
* Sharbh does not offer in-house FDSE consulting SOWs or pre-`$15M` ARR `24x7` P1 SLAs.
* Sharbh does not promise `1`-hour P1 *resolution* inside disconnected air-gapped enclaves.
* Sharbh does not pursue `DO-178C` aviation certification during `H1–H4`.
* Sharbh does not call cloud marketplace runtime metering APIs (`MeterUsage`, `RegisterUsage`).

---

## Open Questions

* **`OQ-E1` (`Prangri` fallback on `Shulni` `G2` failure):** Decide whether `Prangri` archives alongside `Shulni` (`prangri/adr/0003-shulni-exclusive.md`) or permits a pure-Rust `Prangri` SBC fallback if `Shulni` fails `G2` at `M4`.
* **`OQ-E2` (Primary `H5` safety standard and embedded LTS):** Select one primary `H5` `Shulni` qualification target (`ISO 26262 ASIL-D` vs. `IEC 61508 SIL-4`, `$1M+` anchor co-funded) and confirm `3–5+` year frozen embedded LTS.
* **`OQ-E3` (Pre-`H1` legal blockers from `ADR-0019`):** Lock the closure track for `OQ-S3` (Juniper Networks `srx` Class 9/42 trademark conflict) and the offline employer IP waiver for founding `sarvex@ethara.ai` commits before Pilot `#1` indemnity.
* **`OQ-E4` (List-price band calibration):** Calibrate exact `H2–H5` price bands (`$480–$900/dev/yr`, Enclave fees, and Oracle Runner Lane rates) across Design Partners `#1–#10` before publishing `SRX-ENT` quotes.

---

## Critical User Journeys (CUJs)

### CUJ 1: CISO Enforces Quorum Policy and `<5s` Fleet Freeze (`H2`, `DEP-VPC`)

* **Given:** A `1,200`-developer bank deploys `srx-control serve` inside its own AWS VPC via signed Terraform/Helm charts and connects Okta (`OIDC`/`SCIM`). Developers run `Apache-2.0` `srxd` with the optional `srx-fleet-agent` sidecar.
* **When:** A security team pushes a new `OrgMdm` rule set, and an incident responder later flags a compromised `MCP` server.
* **Then:**
  * Normal policy updates require `2-of-3` hardware-backed approvals before `srx-control` signs and broadcasts the updated `policy_epoch`.
  * The incident responder triggers a `1-of-3` tighten-only `EmergencyFreeze` targeted at the affected `MCP` server digest; connected `srx-fleet-agent` sidecars apply it over `CMD_EMERGENCY_FREEZE` in under `5` seconds.
  * Disconnected laptops fall back safely to their `OrgMdm` dead-man lease grace action (`DowngradeToReadOnly` or `AuditWarning`) without halting audit writes.

### CUJ 2: VP of Engineering Controls `BYOK` Spend and Exports ROI (`H2`, `DEP-VPC`)

* **Given:** Engineering teams run parallel coding agents with their own Anthropic and OpenAI `BYOK` keys plus local open-weight models. The organization uses Datadog for dashboards.
* **When:** An agent enters a retry loop against a failing build and crosses the team's daily spend limit.
* **Then:**
  * The inline FinOps circuit-breaker halts the retry loop in milliseconds using signed `srx-pricing.yaml` rate cards (zero token markup) and routes fallback tasks to a local model.
  * `srx-control` reconciles spend with read-only cloud billing exports and emits `OTLP` and `FOCUS` metrics (cost per verified merged commit, team/repo/model aggregates only) directly into Datadog.
  * Zero individual keystroke or developer stack-rank metrics appear by default.

### CUJ 3: Compliance Officer Audits Agent Evidence and Blind Oracle Runs (`H3`, `DEP-VPC`)

* **Given:** A regulated enterprise archives signed `DSSE` receipts inside its own S3 Object-Lock bucket and runs `srx-oracle-pool` Firecracker workers inside its VPC (`Stage 1` untrusted build without holdouts, `Stage 2` secret holdout verdict only).
* **When:** An external `ISO 42001` or `EU AI Act` auditor requests proof for a merged production release.
* **Then:**
  * The on-demand Auditor Portal queries the customer's S3 Object-Lock bucket (zero Sharbh storage) and renders the causal chain: `Principal -> Policy Epoch -> MCP Digest -> Oracle Verdict -> Commit OID`.
  * The portal confirms the agent never accessed Stage 2 holdout tests and exports an `OSCAL` / `DSSE` bundle compatible with Vanta or Drata.

### CUJ 4: Global Platform Lead Operates Control-Plane-Only Dedicated Cloud (`H4`, `DEP-CLOUD`)

* **Given:** A Global-2000 buyer (`$350k/yr` ACV) selects `DEP-CLOUD` with customer-managed `EKM` (`AWS XKS` or `GCP EKM`). Source code, prompts, bearer keys, and oracle runner pools stay inside the customer's own VPC.
* **When:** The customer tests a brief `HSM` network blip and later executes an annual exit drill.
* **Then:**
  * During transient `EKM` loss, the tenant cell honors its `<= 60s` KMS cache TTL and trips a crash-safe WAL circuit-breaker rather than corrupting state or exposing data.
  * The `Export-to-Self-Hosted` drill moves tenant policy history and `DSSE` metadata into a customer-owned `DEP-VPC` appliance with zero lock-in.

### CUJ 5: Embedded Safety and HMI Lead Deploys Zero-Royalty Trinity Packs (`H3–H5`, Post-`M4`/`G14`)

* **Given:** `Shulni` (`M4`: `G0`, `G2`, `G14`) and physical `Prangri` (`G14-HW-PI-ZERO`) hold `Measured` pass receipts. An industrial device maker ships `100,000` Linux kiosks using `srx-sbc` and `.sn` codec leaves.
* **When:** The team upgrades a certified firmware leaf and rolls out a canary UI update.
* **Then:**
  * Offline CI consumes HSM-signed `srx-sn` LTS archives (`3–5+` yr frozen errata), `DSSE` contract/stack-bound receipts, and (at `H5`) an accredited `ISO 26262` or `IEC 61508` Site Qualification Report.
  * `Prangri` deploys a signed Layer-1 `A/B` userspace UI slot swap with watchdog rollback (OS updates stay in `RAUC`/`Mender` `Interop`) plus `20`-gate `WCAG`/`CVD`/Safety Capsule `DSSE` evidence.
  * Compiled `.sn` binaries and deployed kiosks incur `$0` per-unit royalties.

---

## Technical Plan (Architecture)

### 1. System Topology and One-Way Repository Boundary

Private repository `SharbhDev/sharbh-enterprise` consumes versioned `Apache-2.0` crates one-way with `NOTICE` attribution. Commercial packages use a distinct namespace label (for example, `sharbh-enterprise-*`) so buyers and contributors distinguish them from `Apache-2.0` `srx`/`srxd` artifacts. Zero customer source code, bearer keys, or prompts enter Sharbh infrastructure under `DEP-VPC` or `DEP-AIRGAP`, and zero source code, bearer keys, or prompts enter `DEP-CLOUD` control-plane cells at `H4+`.

```mermaid
flowchart LR
    subgraph Vendor["Sharbh Release Pipeline (One-Way Outbound)"]
        HSM["HSM Signer and OS Notarization"]
        Intel["Daily srx-advisory.db + srx-pricing.yaml"]
        HSM --> Bundle["Signed .tar.zst + SBOM + SLSA"]
        Intel --> Bundle
    end

    subgraph Customer["Customer VPC or Air-Gap Enclave (Default: Zero Custody)"]
        Mirror["srx-mirror + Customer OCI 1.1 Registry"]
        Ctrl["srx-control (H1 CI / H2 HA serve)"]
        IdP["Customer IdP (OIDC / SCIM)"]
        Agent["Optional srx-fleet-agent (Outbound mTLS)"]
        Srxd["Apache-2.0 srxd (Zero Entitlement Code)"]
        Oracle["H3 srx-oracle-pool (Firecracker 2-Stage)"]
        Sink["Customer Datadog / Grafana / S3 Object-Lock"]
        Portal["H3 On-Demand Auditor Portal"]

        Mirror --> Ctrl
        IdP --> Ctrl
        Ctrl -->|"Signed 2-of-3 OrgMdm / 1-of-3 Freeze"| Agent
        Agent -->|"CMD_POLICY_RELOAD / CMD_EMERGENCY_FREEZE"| Srxd
        Srxd -->|"DSSE Audit + OTLP / FOCUS"| Sink
        Srxd -->|"Stage 1 Build / Stage 2 Verdict Only"| Oracle
        Sink --> Portal
    end

    subgraph Cloud["H4 Opt-In Only: Control-Plane-Only Dedicated Cloud"]
        Cell["Tenant Cell (Metadata Only, Customer CMK/EKM)"]
    end

    Bundle --> Mirror
    Ctrl -.->|"Optional H4 Metadata Sync (PrivateLink)"| Cell
```

### 2. Commercial Components (`SharbhDev/sharbh-enterprise`)

| Component | Horizon | Purpose | Key Contract |
| :--- | :---: | :--- | :--- |
| `srx-control` (CI mode) | `H1` | Stateless `cvc5` policy validation inside existing customer CI. | Emits unsigned validated artifacts; offline org key signs `OrgMdm`. |
| `srx-mirror` | `H1–H2` | Builds notarized air-gap `.tar.zst`, daily `srx-advisory.db`, and `srx-pricing.yaml`. | Stores executable blobs in customer OCI 1.1 registries; no custom Artifactory. |
| `srx-control serve` (HA) | `H2` | Customer-VPC Terraform/Helm control plane with `OIDC`/`SCIM` -> `Cedar`. | Enforces `2-of-3` policy quorum, `1-of-3` freeze, and soft-cap annual seat true-up. |
| `srx-fleet-agent` | `H2` | Optional outbound-only mTLS sidecar beside `Apache-2.0` `srxd`. | Keeps `srxd` offline; delivers `<5s` freeze and policy reloads over local IPC. |
| Inline FinOps Engine | `H2` | Millisecond spend and retry caps using signed `srx-pricing.yaml`. | Zero `BYOK` markup; reconciles read-only cloud billing exports; emits `OTLP`/`FOCUS`. |
| `srx-oracle-pool` | `H3` | Customer-VPC Firecracker/KVM blind-holdout runner pool. | `Stage 1` builds without holdouts; `Stage 2` returns secret verdict only. |
| Auditor Portal | `H3` | On-demand compliance query UI over customer S3/GCS Object-Lock. | Renders causal chains and exports `OSCAL`/`DSSE` for Vanta or Drata; zero storage COGS. |
| Switchboard IaC | `H4` | Automated provisioning for `DEP-CLOUD` single-tenant cells. | Metadata only, PrivateLink, customer `CMK`/`EKM` (`<= 60s` TTL), `Export-to-Self-Hosted`. |
| Act-2 Packagers | `H3–H5` | `Shulni` LTS/`DSSE` proof packs and `Prangri` `20`-gate/Layer-1 `A/B` UI OTA. | Post-`M4`/`G14` `Measured` pass only; `RAUC`/`Mender` `Interop` for OS OTA; `$0` royalties. |

### 3. Pre-`v1.0.0` `Apache-2.0` Runtime Seams (Zero Entitlement Code)

The public workspace stays frozen at `44` crates (attestation stays inside `srx-verify`, `srx-policy`, `srx-store`, and `srx-xtask`). Existing seams stay ungated:

* **CI zero-entitlement wall:** `check_zero_entitlement_boundary` in `crates/srx-xtask/src/validate.rs:783-890`, `shulni/crates/sn-xtask/src/gates.rs:64-174`, and `prangri/crates/pn-xtask/src/gates.rs:68-178`. Pre-`H2` hardening adds `Cargo.lock` registry checks and reproducible-build diffs proving notarized `srxd` matches the public `Apache-2.0` tag pre-signature.
* **IPC, audit, and policy seams:** `CMD_AUDIT_EXPORT` (`0x0076`), `CMD_DIAG_BUNDLE` (`0x0077`), `DaemonStatus` digests (`crates/srxd/src/lib.rs:212-235`), `AuditStore::export_verified` across `7` `STRICT` tables (`crates/srx-store/src/audit_db.rs:30-145`), `FsMdmPolicyLoader` (`crates/srx-kernel/src/mdm.rs:10-494`), and default `EgressTier::AirgapLocal = 0`.
* **Verification and transport primitives:** `srx-verify` (`cedar_smt`, `advisory`, `sbom`, `dsse`, `pqc`, `sarif`), `srx-policy` (`CedarPolicyEngine`, `hub`, `sigstore`, `gateway`), `srx-oracle` (`LocalOracleBarrier`), `srx-cluster`, `srx-remote`, `srx-relay`, and opt-in `srx-telemetry` (`enabled: false`).

Four minimal seams must land in `Apache-2.0` core **before `v1.0.0` freezes wire opcodes and `srx-audit.db` DDL**:

| Seam ID | Current Blocker | Required Pre-`v1.0.0` Change |
| :--- | :--- | :--- |
| `SEAM-01` | `probe_advisory_db_sha256` calls `std::fs::read` with a `16 MiB` cap (`crates/srxd/src/lib.rs:171-209`). | Replace with streaming `SHA-256` (or `advisory_meta`) cached by `(mtime, len, ino)`. |
| `SEAM-02` | `deny.toml:79-82` and `sbom.rs:30-33,72-80` ban FIPS providers; `BLAKE3` is non-FIPS. | Mandate `SHA-256` on all security boundaries (`BLAKE3` for local caches only); isolate FIPS builds (`deny-fips.toml`) inside `sharbh-enterprise`. |
| `SEAM-03` | `OrgMdm` uses single Ed25519 keys with no dead-man lease or live reload/freeze opcodes. | Reserve multi-sig `DSSE`/`TUF` threshold checks (`2-of-3` normal, `1-of-3` tighten-only freeze), monotonic `policy_epoch`, optional `policy_lease_expiry_ns` with monotonic clock check, and `CMD_POLICY_RELOAD` / `CMD_EMERGENCY_FREEZE`. |
| `SEAM-04` | Frozen `compute_receipts` needs FinOps and trace links without `ALTER TABLE` post-`v1.0.0`. | Reserve versioned `compute_receipts.ext_jcs` FinOps tags and W3C `traceparent` mapping to `EXT_TAG_TRACE_CTX` (`0x0001`). |

### 4. Inline FinOps, Observability, and Causal Forensics Flow

1. **Inline enforcement (upstream):** `srxd` checks token/cost/retry ceilings against signed `srx-pricing.yaml` rate cards before each `BYOK` or local call. Breaches trip the breaker in milliseconds and switch fallback calls to local open-weight models.
2. **Standards export (no vendor storage):** `srx-control` emits `OTLP`, `OCSF`, `FOCUS` Parquet/NDJSON, `OSCAL`, and `DSSE` records directly to customer Datadog, Grafana, Splunk, Vanta, Drata, and S3 Object-Lock buckets.
3. **Causal blast-radius chain (on-demand):** The Auditor Portal joins `Principal -> Policy Epoch -> MCP Digest -> Oracle Verdict -> Commit OID` directly over customer Object-Lock data. Analytics default to team, repo, model, and `MCP` aggregates (zero individual keystroke or token stack-ranking).

### 5. Deployment, Custody Matrix, and Origin Isolation

| Topology | Data Leaving Customer Infra | Encryption & Key Custody | Cloud SRE / Compliance Cost | Minimum Horizon |
| :--- | :--- | :--- | :--- | :---: |
| `DEP-VPC` (Default) | None (allowlist `CMD_DIAG_BUNDLE` only) | Customer VPC KMS and S3 Object-Lock | Rides customer GovCloud/IL5 ATO | `H1` |
| `DEP-AIRGAP` | None (physical offline `.srx-depot/` media) | Offline HSM + `TUF`/`DSSE` epoch checks | Rides customer SCIF accreditation | `H1` |
| `DEP-CLOUD` (Opt-in) | Control-plane metadata only (zero code, keys, or prompts) | Single-tenant account, PrivateLink, customer `CMK`/`EKM` (`<= 60s` TTL) + WAL circuit-breaker | `>= 12–15` SREs, `$250k+` ACV floor, DPA/BAA | `H4` |

**Origin isolation note:** Any `H4` host (for example, `enterprise.sharbh.dev` or `<tenant>.cloud.sharbh.dev`) sits **outside** the public Six-Origin matrix in [platforms.md](./platforms.md) §2 with disjoint DNS, disjoint WebAuthn `rpId`, zero shared cookies, and zero `ServiceWorker` overlap.

### 6. Orthogonal 3-Axis SKU Taxonomy and 2-Meter Order Form

Limit every enterprise order form to **at most two primary meters**:

1. **Governed Active Developers:** Unique human principals seen in `OIDC`/`SCIM` or `90`-day `DSSE` merge receipts. Enforced by soft-cap annual true-up inside `srx-control` (never halts `srxd`). Shared CI runners and local subagents consume zero developer seats.
2. **Isolated Security Enclaves / Concurrent Remote Oracle Runner Lanes:** Replaces ambiguous repo-count "Policy Domains." Scales revenue with autonomous verification throughput at `0%` token markup.

| Axis | Codes | Scope |
| :--- | :--- | :--- |
| **Axis A — Core Edition** | `SRX-OSS` \| `SRX-PILOT` \| `SRX-ENT` \| `SRX-SOV` | Free `Apache-2.0` \| `90`-day pilot (`100%` Yr-1 credit) \| Enterprise Suite (`$480–$900/dev/yr`, `$250k–$350k` target ACV) \| Sovereign Air-Gap (`$100k+` base). |
| **Axis B — Topology** | `DEP-VPC` \| `DEP-AIRGAP` \| `DEP-CLOUD` | Customer-VPC default \| Disconnected media \| `H4+` Control-Plane-Only Dedicated Cloud (`$250k+` ACV floor). |
| **Axis C — Modules** | `ADD-SEC` \| `ADD-VAULT` \| `ADD-ORACLE` \| `ADD-FIPS` \| `ADD-OPS` \| `SN-LTS` / `SN-QUAL` / `PN-SBC` / `PN-HMI` | Daily intel + OCI 1.1 mirror \| Crosswalks + Auditor Portal \| Blind-holdout lanes \| CMVP FIPS \| `+20%` `24x7` P1 (`>= $15M–$20M` ARR) & TAM \| Post-`M4`/`G14` Act-2 zero-royalty suites. |

`Sharbh Gateway` stays outside Enterprise SKUs per [platforms.md](./platforms.md).

### 7. Staged 5-Horizon (`H1–H5`) Gating Table

| Horizon | ARR & Revenue Mix | Org, Capital & Compliance Gate | Technical & Proof Gate | Unlocked Capabilities | Blocked / Deferred |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **H1: Zero-Infra Wedge** *(Regime 1)* | `$0 -> $1M` (`100%` Sharbh) | `1–3` eng; Entity, `$2M` E&O/Cyber COI, escrow; `OQ-E3` closed; max `3` pilots; `8x5` SLA. | `M0–M3`; Checkpoint `0C`; `0x0076`/`0x0077`, `OrgMdm`, `V-INV-21` live; `SEAM-01`, `SEAM-02`. | CI `srx-control` (`cvc5`); notarized `.tar.zst` + SBOM/SLSA; weekly `srx-advisory.db`; `SOC 2` CLI; automated `CMD_DIAG_BUNDLE`; `1` LTS (`6m`); PO-only (`#1–#25`). | `srx-control serve`, live freeze, FinOps, oracle pools, FIPS, `24x7` SLA, `DEP-CLOUD`, Act-2. |
| **H2: Self-Hosted Fleet Control** *(Regime 1)* | `$1M -> $20M` (`100%` Sharbh; `$75k–$180k` ACV) | `6–25` staff; `SOC 2 Type II` (`~$2M–$5M`); AWS (`$1M`) -> Azure (`$5M`) Private Offers; `12x5` SLA. | `v0.1.0` + `v0.2.0`; `>= 25` orgs; reproducible `srxd` diff; `SEAM-03`, `SEAM-04`. | HA `srx-control serve` (`DEP-VPC`); `OIDC`/`SCIM`; `2-of-3` quorum + `<5s` `srx-fleet-agent`; Inline FinOps v1 + `OTLP`/`FOCUS`/`OSCAL`/WORM; OCI 1.1 mirror; soft-cap true-up (`#26+`); `2` LTS (`12–18m`). | `DEP-CLOUD`, vendor FedRAMP, `24x7` SLA, oracle pools, ISO 26262, `Prangri` OTA. |
| **H3: Autonomous Scale** *(Regime 2 Gate)* | `$20M -> $100M` (`$95M–$100M` Sharbh; `$0–$5M` Act-2; `$200k–$350k` ACV) | `30–180` staff; Capital Gate; `ISO 27001`; `>= 9` follow-the-sun support eng; Certified SIs; GCP Private Offer. | `v0.4.0` + `v1.0.0` (`72h` soak, `10M` fuzz); funded FIPS anchor PO; `M4` (`G0`/`G2`/`G14`) `Measured` (`sn.rs` wired + `G14-HW-PI-ZERO`). | `srx-oracle-pool` (Firecracker 2-stage); Auditor Portal (`ISO 42001`/`EU AI Act`/`HIPAA`); FIPS 140-3 build; `SRX-SOV`; `+20%` `24x7` P1; TAMs (`1/$3–5M` ARR); Act-2 non-certified `Shulni`/`Prangri` (`3–5` yr LTS). | Multi-tenant SaaS, vendor oracle compute, `DEP-CLOUD`, TÜV SÜD cert, `DO-178C`. |
| **H4: Dedicated Control Plane** *(Regime 2)* | `$100M -> $150M` (`$140M–$145M` Sharbh; `$5M–$10M` Act-2) | `180–350` staff; `>= 12–15` Cloud SREs (3 regions); HIPAA BAA + FedRAMP prep; `4–6` eng QMS (only on `$1M+` co-funding). | `>= 5` `DEP-CLOUD` LOIs (`$250k+` each); Switchboard chaos + `Export-to-Self-Hosted` drills; `Shulni v1.0`; `Prangri` `1,000`-cycle power-cut (`>= 3` SBCs). | Opt-in `DEP-CLOUD` (metadata only, `CMK`/`EKM` `<= 60s` TTL); Global Multi-Enclave Grid + Cross-Enclave Forensics; `Prangri` Layer-1 `A/B` UI OTA (`RAUC`/`Mender` `Interop`); `99.95%` SLA. | Vendor source/sandbox compute, `DO-178C`, royalties, `BYOK` markups. |
| **H5: Critical Trinity** *(Regime 2)* | `$150M -> $200M+` (`$185M–$190M` Sharbh; `$10M–$15M` Act-2) | `400–600+` staff; FedRAMP Mod/High (if ROI proven); TÜV SÜD / UL assessor; EU/UK/JP/IN partners. | `Shulni` audit (`10k+` RTM-traced `sn-qual-suite`, 5-yr errata); `Prangri` `100k+` devices; `>= 50` `DEP-CLOUD` cells. | Accredited `Shulni` Safety Kit (`OQ-E2`, Site Qualification Report, 5-yr errata); `Prangri` canary UI waves + unified Trinity `DSSE` provenance; Sovereign `DEP-CLOUD`. | Permanent ban: `BYOK` markups, device royalties, OSS entitlement code. |

### 8. Strategic Frameworks and TRIZ Resolutions

#### SWOT Analysis

| Quadrant | Enterprise Architecture Assessment |
| :--- | :--- |
| **Strengths** | Zero-custody `DEP-VPC` default (`85%+` GM); zero `BYOK` markup; pure `Apache-2.0` runtime drives bottom-up adoption; existing `0x0076`/`0x0077`/`OrgMdm`/`DSSE` seams. |
| **Weaknesses** | `v0.0.1` pre-revenue; solo maintainer; `M4` runner blocked (`sn.rs:174`); `G14-HW-PI-ZERO` simulated only; `OQ-E3` legal blockers open. |
| **Opportunities** | `1,000+`-seat demand to govern parallel code agents, satisfy `ISO 42001` / `EU AI Act`, and draw down AWS/Azure/GCP committed spend via Private Offers. |
| **Threats** | Hyperscaler forks of `srxd`; OSS `Headscale`-style wrappers; Datadog/Grafana bundling agent dashboards; `12–18` month regulated procurement cycles; `Shulni` `G2` stop-loss. |

#### STRIDE Threat Model

| Category | Enterprise Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue fork or fake control-plane update impersonates Sharbh. | `TRADEMARKS.md`, distinct commercial names, pinned `TUF` + `DSSE` roots. |
| **Tampering** | Poisoned `srx-advisory.db` or forged `2-of-3` policy quorum. | Offline HSM signing, anti-rollback `policy_epoch`, `SHA-256` security boundaries (`SEAM-02`). |
| **Repudiation** | Disputed policy change or oracle pass claim. | Hardware-backed `2-of-3` approvals, immutable `7`-table `srx-audit.db`, customer S3 Object-Lock. |
| **Information Disclosure** | `DEP-CLOUD` or `CMD_DIAG_BUNDLE` exposes code, keys, or prompts. | Metadata-only `DEP-CLOUD`, customer `CMK`/`EKM`, strict allowlist `CMD_DIAG_BUNDLE`. |
| **Denial of Service** | Compromised responder triggers global freeze; `EKM` blip halts `DEP-CLOUD`. | `2-of-3` required for global kill; narrow selectors for `1-of-3`; `<= 60s` KMS cache + WAL breaker. |
| **Elevation of Privilege** | Seat-count bug or expired PO halts local `srxd` safety controls. | Soft-cap true-up inside `srx-control` only; zero entitlement code in `Apache-2.0` `srxd`. |

#### Competitive Positioning and TCO (`Target Model`)

| Platform | Pricing Shape | Custody / Air-Gap | Token Markup | Non-Seat Expansion | Exit Path |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Sharbh Enterprise** (`H2–H5`) | `$480–$900/dev/yr` + Enclaves/Lanes (`$250k–$350k` ACV) | `DEP-VPC` / `DEP-AIRGAP` default; `H4` metadata-only `DEP-CLOUD` | `0%` | Enclaves + Oracle Lanes + Modules | Keep `Apache-2.0` `srxd` + `Export-to-Self-Hosted` |
| **GitLab Ultimate / Dedicated** | `~$600–$1,188/user/yr` / custom Dedicated | Self-managed or single-tenant AWS | Credit add-ons | Credits + seats | Proprietary EE modules |
| **GitHub Enterprise + GHAS** | `$21/user/mo` + `$49/committer/mo` | Cloud-first; limited air-gap | Copilot fees | Active committers | Closed platform |
| **Grafana Enterprise** | `$25k+` Cloud / `$100k–$500k+` self-managed | Self-managed or SaaS | N/A | Telemetry ingest volume | `AGPLv3` core |
| **Ferrocene / Qt** | Custom toolchain / dual-license + royalties | Offline toolchains | N/A | Qualified targets / device units | Open `rustc` / `LGPL` audit |

#### Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Wedge | Switching Cost Reducer |
| :--- | :--- | :--- | :--- |
| **CISO (`H1–H4`)** | Enforce `<5s` freeze, `2-of-3` policy quorum, and FIPS compliance. | `srx-control serve` + daily `srx-advisory.db` | Wraps existing agents; zero source custody. |
| **VP Engineering (`H2–H3`)** | Scale parallel agent throughput with predictable `BYOK` spend. | Inline FinOps breaker + `srx-oracle-pool` | Emits to existing Datadog/Grafana; `0%` markup. |
| **Compliance Officer (`H2–H4`)** | Prove agent provenance for `SOC 2`, `ISO 42001`, `EU AI Act`. | Auditor Portal over customer WORM | `OSCAL`/`DSSE` export for Vanta or Drata. |
| **Embedded / Safety Lead (`H3–H5`)** | Certify firmware leaves and ship zero-royalty kiosks. | `Shulni` Site Qualification + `Prangri` `20`-gate packs | `3–5+` yr LTS; `RAUC`/`Mender` `Interop`. |

#### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection Gate | Recovery |
| :--- | :--- | :--- | :--- | :--- |
| `srxd` hits `16 MiB` `srx-advisory.db` cap | High | High | CI test with `>32 MiB` fixture | Ship `SEAM-01` streaming `SHA-256` before `v0.1.0`. |
| Premature `DEP-CLOUD` erodes margin/trust | Critical | Medium | `<$50M` ARR or `<12` SRE gate | Keep `DEP-VPC` default; enforce `$250k+` ACV floor. |
| `24x7` SLA or FDSE burns cash | High | High | `<$15M` ARR or services GM `<65%` | Automated `CMD_DIAG_BUNDLE` triage + Certified SIs. |
| Offline laptop false-positive lockout | High | Medium | Flight/air-gap soak test | Default dead-man lease to `DowngradeToReadOnly` / `AuditWarning`. |
| `Shulni` fails `G2` at `M4` | High | Medium | `M4` quarterly runner (`sn.rs`) | Archive `Shulni` cleanly (`OQ-E1` decides `Prangri`). |

#### Go-to-Market (GTM) Sequence and TRIZ Resolutions

GTM sequence mirrors `H1–H5`: direct PO (`H1`), AWS -> Azure Contract-Only Private Offers (`H2`), GCP Private Offer + Certified SIs (`H3`), global sovereign partners (`H4–H5`). Five TRIZ contradictions govern the design:

| # | Contradiction | TRIZ Pattern | Resolution |
| :--- | :--- | :--- | :--- |
| 1 | `Apache-2.0` purity vs. seat integrity & moat | Inversion + Asymmetry | Soft-cap true-up + `2-of-3` provenance in `srx-control`; living `srx-advisory.db` intel. |
| 2 | Zero `BYOK` markup & royalties vs. `>125%` NRR | Parameter Changes + Segmentation | Expand via Enclaves, Oracle Runner Lanes, `ADD-SEC`/`ADD-VAULT`, and `3–5+` yr Act-2 LTS. |
| 3 | `AirgapLocal` vs. `<5s` freeze & `DEP-CLOUD` | Separation in Space & Condition | Offline `srxd` + optional `srx-fleet-agent` sidecar; `DEP-VPC` first, metadata-only `DEP-CLOUD` at `H4`. |
| 4 | High-touch assurance vs. `75%–85%` GM | Preliminary Action + Self-Service | Automated `CMD_DIAG_BUNDLE` triage, `1`-to-`N` CI packs, `+20%` `24x7` uplift, Certified SIs. |
| 5 | Observability ACV vs. Datadog/Grafana | Inversion + Extraction | Export `OTLP`/`FOCUS`/`OSCAL`; monetize inline breakers, outcome ROI, and causal forensics. |

---

## Alternatives Considered

All seven alternatives below were rejected during the 7-lens Goldfish brainstorm and author adoption on `2026-12-24`.

### Alternative A: Ship a 20-Product Enterprise Suite Blueprint at `v0.0.1`

* **Pros:** Broad upfront feature catalog for enterprise sales conversations.
* **Cons:** Rebuilds seven commoditized categories (`APM`, `GRC`, FinOps `BI`, `WORM` storage, `OCI` registry, `IAM`, and OS `OTA`) and invites CISO tool-fatigue pushback.
* **Reason for Rejection:** Rejected by author: violates YAGNI and Phase-1 leanness while burning solo-maintainer capacity before `v0.1.0` GA.

### Alternative B: Weight Act-2 `Shulni` and `Prangri` at `$40M–$50M` ARR (`20%–25%` of `$200M`)

* **Pros:** Evens revenue concentration across all three Trinity repositories.
* **Cons:** Exceeds realistic TAM versus `Ferrocene` (`$3M–$10M`), `AdaCore` (`~$40M–$60M`), `IAR` (`~$45M–$50M`), and royalty-free `Qt` by `4x–8x`. Splits GTM across three buyer personas before `$100M` and ties `$50M` of the plan to `Shulni` `G2` pass risk.
* **Reason for Rejection:** Rejected by author: re-weighted to `$185M–$190M` Sharbh Enterprise plus `$10M–$15M` (`<= 8%`) gated Act-2 upside post-`M4`/`G14`.

### Alternative C: Sharbh-Operated Dedicated Cloud and Hosted Sandbox Pools in `H1–H3`

* **Pros:** Lower initial onboarding friction for teams without VPC ops staff.
* **Cons:** Breaks the Zero-Data-Access moat, adds `$3k–$8k/mo` raw cloud COGS per tenant (`20–30` point gross-margin drop below `$250k` ACV), triggers `DPA`/`BAA`/`FedRAMP` (`$1.5M–$6M+`), and adds microVM escape and abuse liability.
* **Reason for Rejection:** Rejected by author: replaced by Turnkey Customer-VPC Appliances (`DEP-VPC`) through `H3` and opt-in metadata-only `DEP-CLOUD` at `H4` (`$250k+` ACV floor).

### Alternative D: Standalone Observability, FinOps `BI`, Compliance Portal, and `WORM` Storage Backends

* **Pros:** Captures full telemetry ingest volume similar to `Grafana Enterprise`.
* **Cons:** Competes directly against Datadog, Grafana, Splunk, Vanta, Drata, and AWS S3 Object-Lock, where enterprises already hold multi-million-dollar commitments.
* **Reason for Rejection:** Rejected by author: Sharbh emits open `OTLP`/`OCSF`/`FOCUS`/`OSCAL`/`DSSE` streams to customer tools and monetizes inline FinOps breakers, outcome ROI, and on-demand causal forensics over customer Object-Lock buckets.

### Alternative E: In-House `FDSE` Consulting and Pre-`$15M` ARR `24x7` Priority Support

* **Pros:** Faster custom enterprise onboarding and immediate `24x7` badge on sales sheets.
* **Cons:** `FDSE` runs `20%–45%` gross margin, true `24x7x365` P1 requires `9–12` senior FTEs (`$1.8M–$3.0M/yr` fixed COGS), violates `design/business.md` non-goals, and creates unfulfillable `1`-hour air-gap resolution liability.
* **Reason for Rejection:** Rejected by author: replaced by automated `CMD_DIAG_BUNDLE` triage, `8x5`/`12x5` SLAs in `H1–H2`, `+20%` `24x7` uplift gated at `>= $15M–$20M` ARR, and Certified SI Partners.

### Alternative F: Permanently Cap Enterprise at Phase-1 Static Notarization and `VEX` (`$15M–$30M` Ceiling)

* **Pros:** Minimal infrastructure and permanent `1–18` staff ceiling.
* **Cons:** Fails `1,000+`-seat buyer needs for `<5s` revocation, `2-of-3` policy quorum, inline `BYOK` spend control, and isolated blind-holdout test pools; cannot reach `$200M` ARR.
* **Reason for Rejection:** Rejected by author: Regime 1 keeps Phase 1 lean (`$0` -> `$20M` ARR) while Regime 2 unlocks `H3–H5` scale-up behind explicit capital and proof gates.

### Alternative G: Usage-Metered Cloud Marketplace Billing (`MeterUsage` / `RegisterUsage`)

* **Pros:** Automated billing tied to live cloud consumption.
* **Cons:** Requires outbound VPC telemetry calls, breaks `AirgapLocal`, and fails `check_zero_entitlement_boundary` in [adr/0020-commercial.md](../adr/0020-commercial.md).
* **Reason for Rejection:** Rejected by author: use AWS, Azure, and GCP Contract-Only Private Offers with zero runtime metering calls.

---

## Non-Functional Requirements

* **Zero Entitlement Code (`Apache-2.0` Wall):** All `44` workspace crates, `12` excluded standalone crates, `SharbhDev/shulni`, `SharbhDev/prangri`, and `SharbhDev/hub` must pass `check_zero_entitlement_boundary` plus `Cargo.lock` registry audits and reproducible-build diffs for notarized `srxd`.
* **Zero Custody and Key Isolation:** `DEP-VPC` and `DEP-AIRGAP` transmit zero source code, bearer keys, prompts, or telemetry to Sharbh. `DEP-CLOUD` (`H4+`) accepts control-plane metadata only with PrivateLink, customer `CMK`/`EKM`, `<= 60s` KMS cache TTL, and crash-safe WAL circuit-breakers.
* **Performance and Resource Limits:** `srxd` stays under `50 MiB` idle RSS using streaming `SHA-256` (`SEAM-01`) for `srx-advisory.db` archives above `16 MiB`. Connected `srx-fleet-agent` sidecars apply signed `1-of-3` `EmergencyFreeze` updates in `<5s`. Inline FinOps circuit-breakers trip before upstream retry dispatch.
* **Cryptographic Continuity:** All security boundaries (`srx-audit.db`, `DSSE`, `TUF`, `OrgMdm`, `WeightManifest`) use `SHA-256` (FIPS 180-4) from `v0.1.0` so `H3` FIPS 140-3 builds never invalidate `H1–H2` chains (`SEAM-02`).
* **Diagnostic Safety and Privacy:** Default `CMD_DIAG_BUNDLE` (`0x0077`) exports emit numeric counters, enum codes, version flags, and `SHA-256` digests only (zero free-form text, paths, or source). Analytics default to team, repo, model, and `MCP` aggregates.
* **Graceful Rollback and No Lockouts:** Offline dead-man lease expiry defaults to `DowngradeToReadOnly` or `AuditWarning` and never halts audit writes. Expired POs never halt `srxd`. `DEP-CLOUD` maintains a tested `Export-to-Self-Hosted` migration drill back to `DEP-VPC`.
* **Availability and SLA Bounds:** `H1–H2` offer `8x5`/`12x5` response-only SLAs. `H3` unlocks `24x7` P1 (`+20%` uplift, `$50k` floor). `H4` `DEP-CLOUD` targets `99.95%` control-plane availability. Air-gap SLA clocks start only on valid `CMD_DIAG_BUNDLE` receipt and cover response plus patch cadence, never resolution time.

---

## Detailed Implementation Plan

All changes execute in dedicated Git worktrees under `~/Knowledge/worktrees/sharbh-<slug>` (never directly on `main`). Do not create `SharbhDev/sharbh-enterprise` until Pilot `#1` signs a Letter of Intent (`LOI`). No implementation code is included below.

### 1. Documentation and ADR Alignment (Phase A — Immediate Post-Review)

1. **`./enterprise.md` (Create — repo path `design/enterprise.md`)**
   * **Type / Scope:** Canonical `H1–H5` enterprise design specification (ASD-STE100 Issue 9).
   * **Proposed Changes:** Finalize this approved draft as the single source of truth for the Two-Regime ladder, 3-axis SKU taxonomy, 2-meter order form, `SEAM-01`–`SEAM-04`, custody matrix, and 6 strategic frameworks.
2. **`./README.md` (Modify — repo path `design/README.md`)**
   * **Type / Scope:** Technical design index.
   * **Proposed Changes:** Add an entry for `[enterprise.md](./enterprise.md)` describing the staged `H1–H5` enterprise architecture, custody matrix, and 3-axis SKU taxonomy.
3. **`./business.md` (Modify — repo path `design/business.md`)**
   * **Type / Scope:** Commercial boundary and Regime 1/2 unit economics.
   * **Proposed Changes:** Replace the hard `$1M–$20M` cap in Overview and Alternatives A and D with Regime 1 (`H1–H2`, bootstrapped) and Regime 2 (`H3–H5`, optional scale-up after capital gate). Add `Prangri`'s `M4` dependency alongside `G14` at line `302`. Replace duplicated SKU/post-pilot tables with links to `./enterprise.md`. Align excluded crate count (`12` in `Cargo.toml`, not `11`).
4. **`../adr/0020-commercial.md` (Modify)**
   * **Type / Scope:** Accepted commercial boundary ADR.
   * **Proposed Changes:** Amend decision scope to reference `design/enterprise.md` for staged `H1–H5` progression, the 2-meter order form, and distinct commercial naming while keeping `check_zero_entitlement_boundary` unchanged. Align excluded crate count (`12`).
5. **`../adr/0023-enterprise.md` (Create — Reserved until `H4` / `#26+` Gate)**
   * **Type / Scope:** Future ADR (skips reserved `0021-morph.md` and `0022-mesh.md`).
   * **Proposed Changes:** Lock `DEP-CLOUD` metadata-only invariants, customer `CMK`/`EKM` (`<= 60s` TTL + WAL breaker), `Export-to-Self-Hosted` exit criteria, and `#26+` offline attestation once revenue triggers arrive.
6. **`./platforms.md` (Modify — repo path `design/platforms.md`)**
   * **Type / Scope:** Dedicated platforms and Six-Origin isolation matrix.
   * **Proposed Changes:** Add a boundary note to §2 stating any `H4` `DEP-CLOUD` host (`enterprise.sharbh.dev` or `<tenant>.cloud.sharbh.dev`) sits outside the six public origins with disjoint DNS, WebAuthn `rpId`, and cookies. Break the circular Gateway pricing pointer (`platforms.md:196 -> gtm.md:77 -> business.md:31`).
7. **`./gtm.md` and `./roadmap.md` (Modify — repo paths `design/gtm.md`, `design/roadmap.md`)**
   * **Type / Scope:** Cross-doc drift cleanup.
   * **Proposed Changes:** Align `v0.2.0`/`v0.4.0` release references in `gtm.md` with `roadmap.md`. Align CLI binary count (`9` per `package/mod.rs` and `pilot.md`, not `8` at `roadmap.md:142`) and excluded crate count (`12`).
8. **`../adr/0019-licensing.md` and `../principles/language.md` (Modify)**
   * **Type / Scope:** Drift cleanup.
   * **Proposed Changes:** Update `ADR-0019` submodule count (`5` per `.gitmodules` and `validate.rs`, not `4`) and excluded crate count (`12`). Replace stale `MIT` wording in `principles/language.md` with `Apache-2.0` (`sn-base`: `+ LLVM-exception`).
9. **`https://github.com/SharbhDev/shulni/blob/main/design/business.md` (Modify — sibling repo `shulni/design/business.md`)**
   * **Type / Scope:** Act-2 commercial boundary doc.
   * **Proposed Changes:** Trim duplicated global SKU/horizon tables, link via HTTPS to `design/enterprise.md`, re-weight Act-2 upside (`<= 8%` shared with `Prangri`), note `3–5+` yr embedded LTS, and record `OQ-E2` (`ISO 26262` vs. `IEC 61508`).
10. **`https://github.com/SharbhDev/prangri/blob/main/design/business.md` (Modify — sibling repo `prangri/design/business.md`)**
    * **Type / Scope:** Act-2 commercial boundary doc.
    * **Proposed Changes:** Trim duplicated global SKU/horizon tables, link via HTTPS to `design/enterprise.md`, document Layer-1 `A/B` UI slot swap (`RAUC`/`Mender` `Interop` for OS OTA), note `3–5+` yr embedded LTS, and record `OQ-E1` (`G2` fallback question).

### 2. Pre-`v1.0.0` `Apache-2.0` Runtime Seam Reservations (Phase B — Before `v1.0.0` Freeze)

11. **`../crates/srxd/src/lib.rs` (Modify — `SEAM-01`)**
    * **Type / Scope:** Daemon advisory-digest probe (`probe_advisory_db_sha256`, lines `171–209`).
    * **Proposed Changes:** Replace `16 MiB` `std::fs::read` cap with streaming `SHA-256` (or `advisory_meta` lookup) cached by `(mtime, len, ino)` so large `H2+` advisory databases preserve `<50 MiB` idle RSS.
12. **`../crates/srx-verify/src/sbom.rs` and `../deny.toml` (Modify — `SEAM-02` Documentation / Boundary)**
    * **Type / Scope:** Hash boundary and license/FIPS policy.
    * **Proposed Changes:** Enforce `SHA-256` (FIPS 180-4) across all security boundaries (`srx-audit.db`, `DSSE`, `TUF`, `OrgMdm`, `WeightManifest`). Restrict `BLAKE3` strictly to non-cryptographic local cache keys. Keep `deny.toml:79-82` and `sbom.rs:30-33,72-80` bans intact in the public workspace; document isolated `deny-fips.toml` inside `sharbh-enterprise`.
13. **`../crates/srx-kernel/src/mdm.rs` and `../crates/srx-proto/src/daemon_rpc.rs` (Modify — `SEAM-03`)**
    * **Type / Scope:** `OrgMdm` verification and daemon IPC protocol.
    * **Proposed Changes:** Extend `OrgMdm` manifest schema to support multi-signature threshold checks (`2-of-3` normal updates, `1-of-3` tighten-only `EmergencyFreeze`), monotonic `policy_epoch`, and optional `policy_lease_expiry_ns` with default `DowngradeToReadOnly` / `AuditWarning` grace action. Reserve `CMD_POLICY_RELOAD` and `CMD_EMERGENCY_FREEZE` opcodes for optional `srx-fleet-agent`.
14. **`../crates/srx-store/src/audit_db.rs` (Modify — `SEAM-04`)**
    * **Type / Scope:** Frozen `7`-table `STRICT` audit schema (`srx-audit.db`).
    * **Proposed Changes:** Reserve versioned `compute_receipts.ext_jcs` FinOps correlation metadata, monotonic clock-rollback anchor for dead-man leases, and W3C `traceparent` <-> `EXT_TAG_TRACE_CTX` (`0x0001`) linkage before `v1.0.0` DDL freeze.
15. **`../crates/srx-xtask/src/validate.rs` (Modify — Zero-Entitlement Hardening)**
    * **Type / Scope:** CI boundary validator (`check_zero_entitlement_boundary`, lines `783–890`).
    * **Proposed Changes:** Add `Cargo.lock` registry source checks (public `crates.io` or allowlisted git only) and a reproducible-build comparison helper proving enterprise-notarized `srxd` matches the public `Apache-2.0` tag pre-signature.
16. **`../crates/srx-xtask/src/sn.rs` and `../prangri/.srx/gates.yaml` (Track — Act-2 Proof Gate Unblocks)**
    * **Type / Scope:** `M4` and `G14` proof runners (no commercial unlock until `Measured` pass).
    * **Proposed Changes:** Wire automated local model benchmarking inside `sn.rs` (`check_bench_model_prereq`, lines `174–184`) and execute physical `G14-HW-PI-ZERO` (`512 MiB` Pi Zero 2 W, `<= 32 MiB` idle `VmRSS`) before enabling any `SN-*` or `PN-*` SKU.

### 3. Private Commercial Repository (`SharbhDev/sharbh-enterprise`, Gated on Pilot `#1` LOI)

Do not create this repository inside `SharbhDev/sharbh`. Track its planned modules strictly one-way:

* **`H1`:** `srx-control` (stateless CI `cvc5` validator), `srx-mirror` (HSM `.tar.zst`, `srx-advisory.db`, SBOM/`SLSA`, `SOC 2` CLI), automated `CMD_DIAG_BUNDLE` triage analyzer, `deny-fips.toml` placeholder.
* **`H2`:** `srx-control serve` (Customer-VPC Terraform/Helm HA appliance, `OIDC`/`SCIM` -> `Cedar`, `2-of-3`/`1-of-3`, soft-cap true-up), `srx-fleet-agent`, Inline FinOps (`srx-pricing.yaml` + `OTLP`/`FOCUS`/`OSCAL`/WORM exporters), OCI 1.1 mirror adapter.
* **`H3`:** `srx-oracle-pool` (Customer-VPC Firecracker/KVM 2-stage runner), on-demand Auditor Portal (over customer S3/GCS Object-Lock), commercial FIPS 140-3 build profile, non-certified Act-2 packagers (post-`M4`/`G14`).
* **`H4`:** Switchboard IaC (metadata-only `DEP-CLOUD` cells, PrivateLink, `CMK`/`EKM` `<= 60s` TTL + WAL breaker, `Export-to-Self-Hosted`), Global Multi-Enclave Grid, `Prangri` Layer-1 `A/B` UI slot swap (`1,000`-cycle power-cut harness).
* **`H5`:** Accredited `Shulni` Safety Qualification Kit (`sn-qual-suite` RTM + Safety Manual + 5-yr errata SLA, `$1M+` co-funded).

### Verification Plan

* **Documentation and Sync Checks (Phase A):**
  * Run `cargo xtask docs sync` and `cargo xtask docs check` (ASD-STE100 headers, sync markers, zero broken links).
  * Run `cargo xtask research check` and `cargo xtask validate` (`check_zero_entitlement_boundary` passes with zero entitlement references).
  * Verify sibling repos with `cargo xtask gates check` inside `shulni` and `prangri`.
* **Pre-`v1.0.0` Seam Verification (Phase B):**
  * **Unit Tests:** `>32 MiB` synthetic `srx-advisory.db` test verifying `probe_advisory_db_sha256` streams under `<50 MiB` `srxd` RSS (`SEAM-01`); `OrgMdm` threshold tests for `2-of-3` policy update, `1-of-3` tighten-only freeze, rejection of `1-of-3` loosen attempt, and dead-man lease grace fallback (`SEAM-03`); `srx-audit.db` `ext_jcs` FinOps + `traceparent` round-trip and clock-rollback detection (`SEAM-04`).
  * **Static Analysis:** `cargo deny check` and `sbom.rs` audit pass on public workspace (`SEAM-02`); `SHA-256`-only check on security-boundary structs.
  * **E2E / Integration:** Extend `crates/srxd/tests/enterprise_e2e.rs` over live UDS covering `CMD_POLICY_RELOAD`, `CMD_EMERGENCY_FREEZE` (`<5s` latency target), `CMD_AUDIT_EXPORT` (`0x0076`), and allowlist-only `CMD_DIAG_BUNDLE` (`0x0077`).
* **Commercial Horizon Drills (Gated):**
  * `H4`: Automated chaos test for transient `EKM` loss (`<= 60s` TTL + WAL circuit-breaker) and full `Export-to-Self-Hosted` migration drill into `DEP-VPC`.
  * `H4` (`Prangri`): `1,000`-cycle physical power-cut test on `>= 3` SBC boards for Layer-1 `A/B` UI slot rollback.
  * `H5` (`Shulni`): External assessor sign-off against `10k+` RTM-traced `sn-qual-suite` tests.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Architecture |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar authorization underpins `2-of-3` quorum `OrgMdm` policy bundles and `cvc5` enterprise checks. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL capability isolation anchors Sharbh's zero-custody containment wedge for regulated teams. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` grounds `V-INV-21` `DSSE` proof bundles and reproducible air-gap release provenance. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults ground tighten-only `OrgMdm` precedence and zero-lockout safety. |

<!-- Provenance: Drafted with EGM from 7-lens Goldfish brainstorm synthesis (2026-12-24) -->
