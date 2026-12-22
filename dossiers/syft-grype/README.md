# Syft / Grype

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [anchore/syft](https://github.com/anchore/syft)
* **Access & License:** **Anchore** (`anchore/syft`, `anchore/grype`): **`Apache-2.0`**; separate vulnerability database feed terms apply to Grype DB packs
* **Language / Stack:** **Go** CLI binaries and libraries
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`syft` / `grype` (`anchore/syft`, `anchore/grype`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anchore/syft` | SPDX `Apache-2.0` | release `v1.58.0` | stars `10,104` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Paired Go CLIs (`syft`, `grype`) emitting `-o cyclonedx-json`, `-o spdx-json`, `-o sarif`, and `db` offline management subcommands. |
| **TUI** | None | Prints static progress bars and summary tables; Sharbh renders matches inside its verification pane. |
| **Desktop GUI** | None | OSS CLIs ship no GUI; Anchore Enterprise console is proprietary commercial. |
| **IDE** | None | Community wrappers run CLIs in terminals; Sharbh maps `SARIF 2.1.0` inline inside `srx-editor`. |
| **Web** | None | No OSS web dashboard; Sharbh shows read-only SBOM summaries in `srx-web`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No native TV dashboard. |

### Hidden Flags, Environment Variables, and Wrappers

* **Decoupled SBOM pipeline (`syft -o cyclonedx-json` -> `grype sbom:...`):** Generates immutable inventories once and re-scans later against updated vulnerability feeds without touching the image.
* **VEX integration (`--vex`):** Applies **OpenVEX** and **CycloneDX VEX** exploitability documents to classify findings (`not_affected`, `fixed`, `under_investigation`).
* **Offline DB controls (`GRYPE_DB_AUTO_UPDATE=false`):** Prevents outbound vulnerability feed downloads inside air-gapped CI and `AirgapLocal` workspaces.
* **Schema & database checksum tracking:** `grype db status` reports local database schema version and checksum for reproducible build receipts.

---

## Core Concepts & Technical Mechanisms

Anchore builds `Syft` and `Grype` as a decoupled `Apache-2.0` SBOM generation and vulnerability matching pair for container images, archives, and polyglot source trees.

* **Syft deep cataloging:** Inspects container image layers, OS packages (`apk`, `deb`, `rpm`), archives, and language lockfiles down to file-level digests.
* **Standard SBOM outputs:** Exports **SPDX** (JSON, tag-value), **CycloneDX** (JSON, XML), and **Syft JSON** inventories.
* **Grype separated matching:** Consumes container images, filesystems, or immutable `Syft` SBOMs to match components against local vulnerability databases without re-scanning source layers.
* **Vunnel database compiler:** Builds Grype DB packs from NVD, GHSA, and OS security feeds—carrying separate upstream feed terms distinct from `Apache-2.0` binaries.
* **VEX exploitability filtering:** Pairs **OpenVEX** and **CycloneDX VEX** statements with scan results to suppress unreachable or non-affected CVEs with auditable rationale.
* **`SARIF 2.1.0` output:** Integrates directly into Git host security tabs and Sharbh `VerifyLane 2` diagnostics.
* **Offline re-scanning:** Allows storing signed SBOM artifacts at release time and evaluating newly disclosed CVEs offline weeks later.
* **Feed-license separation:** Prohibits redistributing bundled Grype DB packs inside Sharbh releases even though the Go CLIs use `Apache-2.0`.
* **Native Rust Gate 2 primary:** Sharbh relies on `cargo-about` + CycloneDX `1.6` as the primary Rust Gate 2 pipeline (`NOTICE` generation included) and reserves `syft`/`grype` for containers and polyglot targets.
* **No default network calls:** Disables automatic Grype DB updates under `AirgapLocal` and records local DB checksums inside scan envelopes.

```mermaid
flowchart LR
    Target["Container Image / Archive"] --> Syft["User-Installed syft (Apache-2.0)"]
    Syft --> SBOM["Immutable CycloneDX / SPDX SBOM"]
    SBOM --> Grype["User-Installed grype (GRYPE_DB_AUTO_UPDATE=false)"]
    VEX["OpenVEX / CycloneDX VEX"] --> Grype
    Grype -->|"SARIF 2.1.0"| Verify["srx-verify VerifyLane 2"]
    Gate2["Native cargo-about + CycloneDX 1.6"] --> Verify
```

---

## Release Notes and Feature Evolution

* **`v1.58.0` (verified `2026-12-20`, `10,095` stars):** Continues high-cadence `anchore/syft` cataloger expansion under `Apache-2.0`.
* **Paired `Grype` DB & VEX evolution:** Refined `Vunnel`-built database packs and OpenVEX/CycloneDX VEX filtering workflows.
* **Ecosystem standard alignment:** Tracks ongoing SPDX and CycloneDX specification revisions, requiring pinned schemas for reproducible Gate 2 checks.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `-o cyclonedx-json` / `-o spdx-json` | `syft` flag | Selects output SBOM format | Matches Sharbh Gate 2 CycloneDX `1.6` archival |
| `-o sarif` | `grype` flag | Emits `SARIF 2.1.0` | Ingested beside RustSec/OSV in `srx-verify` |
| `--vex <file>` | `grype` flag | Applies OpenVEX / CycloneDX VEX | Audited as explicit exploitability rationale |
| `GRYPE_DB_AUTO_UPDATE=false` | Env var | Blocks automatic DB download | Mandatory under `AirgapLocal` |
| `grype db status` | CLI subcommand | Prints DB checksum and build date | Logged in Sharbh scan receipt envelope |
| `--by-cve` | `grype` flag | Groups matches by CVE ID | Normalized inside `srx-verify` triage |

---

## Developer Workflow Analysis

1. **Primary Rust Gate 2:** Sharbh builds Rust dependency SBOMs and `NOTICE` bundles natively with `cargo-about` + CycloneDX `1.6`.
2. **Optional container/polyglot detection:** `srx doctor` detects host-installed `syft` and `grype` binaries without bundling Go tools or DB packs.
3. **Offline two-stage scan:** `srx-verify` invokes `syft` inside `srx-sandbox` to emit an immutable SBOM, then runs `grype` with `GRYPE_DB_AUTO_UPDATE=false` (and optional VEX).
4. **Checksummed receipt:** Local DB checksum, SBOM hash, and `SARIF 2.1.0` output are stored beside RustSec and `osv-scanner` results.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `10,095` GitHub stars on `anchore/syft`, release `v1.58.0`, pushed `2026-12-18`, SPDX `Apache-2.0`.
* **Runtime footprint:** Exact cold-start time, memory usage, and container-layer scan speed compared against native Rust `cargo-about` / `osv-scanner` remain `Unmeasured`.
* **Artifact size:** Full Grype vulnerability DB packs consume hundreds of megabytes on disk locally (excluded from Sharbh releases).

---

## Security Posture, CVEs, and User Pain Points

* **Feed licensing boundary:** Go binaries carry `Apache-2.0`, but aggregated NVD/GHSA/OS feed packs carry separate terms that forbid redistribution inside Sharbh bundles.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `anchore/syft` `v1.58.0` as of `2026-12-20`; monitor Go archive/parser CVEs when scanning untrusted container tarballs.
* **Auto-update network clash (pain point):** Default `grype` invocations hit external endpoints for DB updates unless explicitly disabled.
* **Go duplication for Rust repos (pain point):** Duplicates pure-Rust `cargo-about` + CycloneDX `1.6` checks when only Cargo lockfiles are involved.
* **False-positive noise without VEX (pain point):** Flat CVE matching flags unreachable OS packages unless paired with OpenVEX/CycloneDX VEX or call-graph reachability.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Industry-standard `Apache-2.0` Go CLIs; clean Syft/Grype decoupling enabling immutable SBOM re-scans; broad container/OS coverage; OpenVEX and CycloneDX VEX support; `SARIF 2.1.0`. |
| **Weaknesses** | Separate vulnerability DB feed terms bar redistribution; default online DB auto-update clashes with `AirgapLocal`; redundant for pure-Rust `Cargo.lock` builds; no built-in call-graph reachability. |
| **Opportunities** | Complements Sharbh's native `cargo-about` + CycloneDX `1.6` Gate 2 cleanly for OCI images and polyglot release bundles. |
| **Threats** | Upstream schema drift outpacing pinned CycloneDX `1.6` validators; large DB pack downloads slowing air-gapped CI setups. |

### Strategic Takeaways

* **SO:** Keep `cargo-about` + CycloneDX `1.6` primary for Rust and invoke user-installed `syft`/`grype` optionally in `VerifyLane 2` for containers.
* **WO:** Always set `GRYPE_DB_AUTO_UPDATE=false` under `AirgapLocal` and record the local DB checksum in every scan envelope.
* **ST:** Pair Grype findings with OpenVEX/CycloneDX VEX and `srx-index` reachability verdicts to cut unreachable CVE noise.
* **WT:** Never bundle Anchore Go binaries or redistribute Grype vulnerability DB packs.

---

## Competitive Positioning and TCO

| Dimension | `Syft` / `Grype` (`v1.58.0`) | `osv-scanner` | Native `cargo-about` + CDX `1.6` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` CLIs + feed terms | `Apache-2.0` (`$0`) | Permissive Rust (`$0`) | `MIT` core + optional `Interop` |
| **Idle Footprint** | On-demand Go + large local DB | On-demand Go | Fast Rust CLI in Gate 2 | Zero bundled DB packs |
| **Offline / Air-Gap** | Manual DB sync + env flag | Local DB mode | Fully offline | `AirgapLocal` + checksum receipt |
| **Extensibility** | SPDX / CycloneDX / VEX / SARIF | OSV ecosystem | Rust `Cargo.lock` + `NOTICE` | Unified Gate 2 + Lane 2 |
| **Governance / Risk** | Separate DB feed terms | Open OSV schema | Direct workspace control | Clear feed boundary |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Release Engineer** | Archive immutable SBOMs for shipped container images. | Re-scanning images directly loses historical context. | Low; standard SPDX/CycloneDX artifacts. | Optional `VerifyLane 2` `syft` + `grype` pipeline inside `srx-sandbox`. |
| **Rust Maintainer** | Generate `Cargo.lock` SBOMs and `NOTICE` bundles fast. | Heavy Go container tools duplicate Rust tooling. | Zero; native `cargo-about` stays default. | Pure-Rust Gate 2 default with zero DB downloads. |
| **Security Auditor** | Verify offline scans used a known vulnerability DB version. | Auto-updating DBs make builds non-reproducible. | Low; log `grype db status` checksum. | Mandatory DB checksum inside Sharbh scan envelopes. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Tampered Grype DB archive hides known CVEs. | DB checksum verification and `grype db status`. | Air-gapped mirrors must verify upstream signatures. |
| **Tampering** | Malicious VEX document marks active CVE `not_affected`. | Explicit VEX file input recorded in logs. | Require `TrustRank` review on repo-supplied VEX files. |
| **Repudiation** | Scan omits DB build date or schema version. | Envelope logs DB checksum in Sharbh. | Unwrapped CLI runs lack append-only audit receipts. |
| **Information Disclosure** | Auto-update pings reveal internal scan schedule/IP. | `GRYPE_DB_AUTO_UPDATE=false` disables calls. | Default CLI checks online if env var omitted. |
| **Denial of Service** | Zip-bomb or huge container layer exhausts scanner RAM. | Streaming catalogers in `syft`. | Enforce memory/timeout caps in `srx-sandbox`. |
| **Elevation of Privilege** | Archive parser exploit on untrusted container image. | Memory-safe Go binaries reduce C bugs. | Always run out-of-process inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Online DB fetch inside `AirgapLocal`** | High | Medium | Policy violation / failed offline run | Egress proxy deny / CLI error | Force `GRYPE_DB_AUTO_UPDATE=false` and cached DB. |
| **Stale local Grype DB misses new CVE** | High | High | False-negative security report | DB age check in `grype db status` | Alert on stale DB age; sync offline mirror. |
| **Redistributing DB pack inadvertently** | Critical | Low | External feed license breach | Release artifact audit | Never commit or bundle DB packs in releases. |
| **Schema mismatch vs CycloneDX `1.6`** | Low | Medium | Downstream Gate 2 parser warning | Validator CI check | Pin `-o cyclonedx-json` schema version. |
| **Missing host `syft`/`grype` binary** | Low | High | Skips optional container scan | `srx doctor` probe | Continue with native `cargo-about` + RustSec. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets DevSecOps, release engineers, and platform security teams scanning OCI container images, OS packages, and polyglot archives for CVEs and SBOM compliance. |
| **Positioning & Messaging** | Positions as an `Apache-2.0` decoupled SBOM (`Syft` `v1.58.0`) and vulnerability matching (`Grype`) CLI pair supporting `SPDX`, `CycloneDX`, `OpenVEX`, and `SARIF 2.1.0`. |
| **Distribution & Acquisition Channels** | Distributes via `anchore/syft` (`10,104` stars) and `anchore/grype` on `GitHub`, container registries, CI actions, and `oss.anchore.com` documentation. |
| **Pricing, Packaging & Monetization** | Offers `Apache-2.0` OSS CLIs at `$0` as a top-of-funnel wedge into the proprietary commercial `Anchore Enterprise` console (`Undisclosed` enterprise seat pricing). |
| **Sales Motion & Adoption Loop** | Engineers run `syft` to archive immutable SBOMs, re-scan offline with `grype` and `--vex`, and upgrade to `Anchore Enterprise` for fleet governance. |
| **Ecosystem, Partnerships & Moats** | Built on `Vunnel` multi-feed vulnerability compilation across `apk`, `deb`, `rpm`, and lockfiles, plus standard `OpenVEX` and `CycloneDX VEX` workflows. |
| **Retention, Expansion & Risks** | Expands via CI `SARIF` gates; risks include separate DB feed terms barring redistribution, default online DB checks under air-gap, and noise without reachability. |

### Sharbh Counter-GTM Playbook

* **Optional container-lane bridge:** Discover host-installed `syft` and `grype` via `srx doctor` as optional `VerifyLane 2` `Interop` for OCI containers. Keep native `cargo-about` plus CycloneDX `1.6` primary for Rust Gate 2.
* **Zero-lock-in air-gapped integration:** Execute `syft` and `grype` out-of-process inside `srx-sandbox` with `GRYPE_DB_AUTO_UPDATE=false`, log `grype db status` checksums in scan receipts, and pair `SARIF 2.1.0` with `srx-index` reachability verdicts.
* **Strict boundary against bundling:** Exclude Anchore Go binaries and Grype DB packs from Sharbh `MIT` releases, keeping external vulnerability feed licensing completely decoupled.

---

## How Sharbh Surpasses or Uses This

### What Makes Syft / Grype Effective Today

* Clean separation between `Syft` SBOM generation and `Grype` vulnerability matching lets teams archive immutable inventories and re-scan offline with **OpenVEX** and **CycloneDX VEX**.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` only:** `srx doctor` discovers host-installed `syft` and `grype` binaries without bundling Go tools or vulnerability DB packs.
* **Native Rust Gate 2 stays primary:** Keeps `cargo-about` + CycloneDX `1.6` as the primary pipeline for Rust crates and `NOTICE` bundles.
* **Air-gapped `VerifyLane 2` execution:** Runs `syft`/`grype` inside `srx-sandbox` with `GRYPE_DB_AUTO_UPDATE=false`, logs local DB checksums inside scan envelopes, and ingests `SARIF 2.1.0` beside RustSec and OSV results.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never replaces native Rust `cargo-about` and CycloneDX `1.6` Gate 2 checks with Go binaries.
* Never bundles Anchore binaries or redistributes Grype vulnerability database feeds.
* Never permits automatic online DB downloads inside `AirgapLocal` workspaces.

---

## Primary Sources

* [anchore/syft GitHub repository](https://github.com/anchore/syft)
* [anchore/grype GitHub repository](https://github.com/anchore/grype)
* [Anchore Open Source Docs — Syft, Grype, and VEX](https://oss.anchore.com/)
* [Syft Releases (`v1.58.0`)](https://github.com/anchore/syft/releases)

---

## Cross-References

* [OSV-Scanner Dossier](../osv-scanner/README.md)
* [Endor Labs Dossier](../endor-labs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
