# Trivy

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [aquasecurity/trivy](https://github.com/aquasecurity/trivy)
* **Access & License:** **Aqua Security** (`aquasecurity/trivy`): **`Apache-2.0`**; separate vulnerability database terms apply to `trivy-db`, `trivy-java-db`, and `trivy-checks`
* **Language / Stack:** **Go** CLI binary, plugin ecosystem, and `trivy-mcp` server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`trivy` (`aquasecurity/trivy`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aquasecurity/trivy` | SPDX `Apache-2.0` | release `v0.77.0` | stars `41,254` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Aqua Security develops Trivy as an all-in-one security scanner for containers, filesystems, Git repositories, and infrastructure code. Sharbh treats Trivy as an optional external `VerifyLane 2` target.

* **Multi-target scans:** Trivy scans container images, root filesystems, Git history, Kubernetes manifests, Terraform plans, and Helm charts.
* **Security domains:** One CLI detects CVEs, exposed secrets, license violations, and IaC misconfigurations, and exports SBOM documents.
* **Standard outputs:** Trivy outputs JSON, CycloneDX, SPDX, and **`SARIF 2.1.0`** reports for CI and code-scan dashboards.
* **MCP server and plugins:** Aqua publishes `trivy-mcp` and CLI plugins. `trivy-mcp` exposes scan commands over stdio, streamable HTTP, and SSE transports.
* **External databases:** Trivy relies on separate artifacts (`trivy-db`, `trivy-java-db`, and `trivy-checks`) published to container registries on a regular schedule.
* **Subcommand matrix:** Covers `trivy image`, `trivy fs`, `trivy repo`, `trivy config`, `trivy sbom`, and `trivy plugin` from one binary.
* **SBOM export formats:** Supports `--format sarif`, `--format json`, `--format cyclonedx`, and `--format spdx-json` for downstream pipelines.
* **Offline deterministic flags:** Accepts `--offline-scan` and `--skip-db-update` to stop HTTPS pulls inside `AirgapLocal` workspaces.
* **Transport surface:** Runs `trivy-mcp` over `stdio`, streamable HTTP, and SSE; Sharbh blocks non-loopback HTTP/SSE listeners.
* **Sandboxed `VerifyLane 2` execution:** Launches user-installed `trivy` inside `srx-sandbox` and merges `SARIF 2.1.0` findings into `VerificationEnvelope`.

```mermaid
flowchart LR
    Doctor["srx doctor"] -->|"Discovers binary"| Bin["User-installed trivy"]
    Bin --> Sandbox["srx-sandbox VerifyLane 2"]
    Sandbox -->|"--format sarif"| Sarif["SARIF 2.1.0 ingest"]
    Sarif --> Verify["srx-verify envelope"]
```

---

## Surface Audit

| Surface | Upstream Status | Sharbh Replacement or Notes |
| --- | --- | --- |
| `CLI` | `trivy` Go CLI (`image`, `fs`, `repo`, `config`, `sbom`, `plugin`) plus hidden debug flags. | `srx doctor` detects `trivy`. `srx-verify` runs it out-of-process in `VerifyLane 2`. |
| `TUI` | None. Upstream emits ANSI tables, progress bars, or JSON. | Sharbh ingests `SARIF 2.1.0` results into its native verification pane. |
| `Desktop GUI` | None in OSS CLI. Commercial Aqua UI is proprietary. | Sharbh displays imported Trivy findings inside its desktop verification view. |
| `IDE` | Official VS Code extension and JetBrains plugin, plus `trivy-mcp` server. | Sharbh maps `SARIF 2.1.0` locations to inline diagnostics in `srx-editor`. |
| `Web` | None in OSS CLI. Commercial Aqua platform is separate. | Sharbh renders read-only `SARIF 2.1.0` summaries in its local web view. |
| `Mobile` | None. | Sharbh shows finding counts and severity totals on mobile companion views. |
| `Tablet` | None. | Sharbh displays grouped container and IaC findings in the tablet layout. |
| `TV` | None. | Sharbh shows `VerifyLane 2` pass or fail status on TV dashboards. |

### Hidden Flags, Environment Variables, and Wrappers

* **Primary scan targets:** `trivy image`, `fs`, `repo`, `config`, `sbom`, and `plugin` cover containers, trees, IaC, and SBOMs.
* **Airgap and output flags:** `--format sarif|json|cyclonedx|spdx-json`, `--skip-db-update`, and `--offline-scan` keep CI deterministic offline.
* **MCP server modes:** `trivy-mcp` exposes scan commands over `stdio`, streamable HTTP, and SSE transports.

---

## Release Notes and Feature Evolution

* **`v0.77.0` (`pushed 2026-12-18`, `41,225` stars, `Apache-2.0` binary plus separate DB terms):** Active Go security scanner pairing multi-target CVE/IaC/secret checks, `SARIF 2.1.0` reports, and `trivy-mcp` with external `trivy-db`, `trivy-java-db`, and `trivy-checks` registries.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Flag / Artifact | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Scan subcommands** | `trivy image\|fs\|repo\|config\|sbom` | Scans containers, filesystems, Git, and IaC | Out-of-process `VerifyLane 2` |
| **Report format** | `--format sarif\|json\|cyclonedx\|spdx-json` | Emits `SARIF 2.1.0` or SBOM output | Unified `VerificationEnvelope` |
| **Offline control** | `--offline-scan`, `--skip-db-update` | Blocks HTTPS `trivy-db` pulls | Enforced inside `AirgapLocal` |
| **MCP transports** | `trivy-mcp` (`stdio`, HTTP, SSE) | Exposes scan actions over MCP | Non-loopback HTTP/SSE blocked |
| **External DB feeds** | `trivy-db`, `trivy-java-db`, `trivy-checks` | Separate distribution terms | Never bundled in Sharbh archives |

---

## Developer Workflow Analysis

1. **Discover binary:** `srx doctor` finds a user-installed `trivy` binary on `PATH`.
2. **Run sandboxed scan:** `VerifyLane 2` invokes `trivy fs --format sarif --offline-scan` inside `srx-sandbox`.
3. **Ingest findings:** Sharbh parses `SARIF 2.1.0` into `VerificationEnvelope` alongside native `Lane 0` RustSec checks.
4. **Surface diagnostics:** `srx-editor` maps line findings cleanly inside the buffer and diff drawer.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `41,225` GitHub stars (`aquasecurity/trivy`, release `v0.77.0`, pushed `2026-12-18`).
* **Artifact footprint:** Go binary plus local DB caches consume hundreds of megabytes outside Sharbh's core archive.
* **Scan latency:** Exact `VerifyLane 2` scan duration on monorepos remains `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Database license split:** Separate distribution terms govern `trivy-db`, `trivy-java-db`, and `trivy-checks`.
* **Silent egress risk:** Default runs pull HTTPS database updates unless `--skip-db-update` or `--offline-scan` is set.
* **MCP listener exposure:** Unconfined `trivy-mcp` HTTP or SSE modes widen local attack surfaces.

---

## Architectural Trade-offs & Limitations

* **Separate database terms:** The scanner binary uses `Apache-2.0`. Vulnerability database feeds and check bundles carry separate distribution terms that Sharbh must not redistribute.
* **Large runtime footprint:** Go binaries, OCI image layers, and local DB caches add hundreds of megabytes to archive size.
* **Network cache refreshes:** Default Trivy runs pull `trivy-db` updates over HTTPS unless callers configure `--skip-db-update` or `--offline-scan`.
* **MCP attack surface:** HTTP or SSE modes on `trivy-mcp` widen local exposure if bound beyond loopback or run unsandboxed.
* **Coarse IaC scope:** All-in-one scanners overlap with Sharbh native `Lane 0` Rust checks and belong in async `VerifyLane 2` only.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-source `Apache-2.0` Go CLI (`v0.77.0`, `41,225` stars) scanning containers, filesystems, Git, IaC, CVEs, secrets, licenses, and SBOMs with `SARIF 2.1.0` output. |
| **Weaknesses** | Separate distribution terms for `trivy-db`, `trivy-java-db`, and `trivy-checks`; hundreds of MB runtime/DB footprint; silent HTTPS updates by default. |
| **Opportunities** | Run user-installed `trivy` out-of-process in `VerifyLane 2` inside `srx-sandbox`, ingesting `SARIF 2.1.0` beside native `Lane 0` RustSec and OSV checks. |
| **Threats** | Unconfined `trivy-mcp` HTTP/SSE modes widen attack surfaces; default database pulls break `AirgapLocal` isolation if flags are omitted. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Trivy`** | `Apache-2.0` CLI + separate DB terms (`$0` OSS CLI) | All-in-one container, OS package, IaC, CVE, and SBOM scanner. | Large DB caches and HTTPS refresh rules; `Unmeasured` monorepo scan time in CI. |
| **`osv-scanner` / RustSec** | Permissive OSS (`$0` software) | Fast native dependency vulnerability checks inside `VerifyLane 0`. | Does not cover container image OS layers or full IaC configs alone. |
| **`Gitleaks`** | `MIT` core CLI (`$0` software) | Focused linear-time `RE2` secret scanning for Git, dir, and stdin. | Single domain (secrets only), no container or IaC CVE scanning. |
| **Commercial Aqua Platform** | Proprietary (`Undisclosed` pricing) | Enterprise GUI dashboards and centralized compliance workflows. | Closed SaaS/platform outside Sharbh's local `MIT` core. |

* **Artifact and runtime TCO:** Software binary is free (`Apache-2.0`), while local DB caches and OCI layers consume hundreds of megabytes outside Sharbh's release archive. Exact `VerifyLane 2` monorepo latency remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Cloud-Native DevOps Engineer:** Scans container images, Kubernetes manifests, Terraform plans, and Helm charts with one CLI command.
* **Compliance / Release Engineer:** Exports CycloneDX and SPDX SBOMs plus `SARIF 2.1.0` reports for release audits.
* **Sharbh Maintainer (`VerifyLane 2`):** Imports `SARIF 2.1.0` diagnostics into `srx-editor` without bundling Go binaries or restricted DB feeds.
* **Switching costs:** Low for `SARIF 2.1.0`, CycloneDX, and SPDX consumers; moderate for custom `trivy-checks` plugins and CI cache pipelines.

---

## STRIDE Threat Model

| Threat | Mechanism in `Trivy` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue registry serves substituted `trivy-db` or `trivy-checks` artifacts. | Disable auto-pulls inside `AirgapLocal` and leave DB trust updates to explicit user workflows. |
| **Tampering** | Untrusted `trivy plugin` code or modified local DB alters scan findings. | Execute `trivy` inside `srx-sandbox` and label external `VerifyLane 2` results with provenance. |
| **Repudiation** | Stale or undated `trivy-db` caches hide which vulnerability snapshot produced a pass. | Record binary version and offline/DB flags inside `VerificationEnvelope`. |
| **Information Disclosure** | Unconfined `trivy-mcp` HTTP or SSE listener exposes filesystem scan results locally or over LAN. | Block unapproved `trivy-mcp` HTTP and SSE listeners via default policy rules. |
| **Denial of Service** | Massive OCI image pulls or monorepo scans stall developer edit loops. | Restrict Trivy strictly to async `VerifyLane 2` rather than `VerifyLane 0` edit loops. |
| **Elevation of Privilege** | Compromised CLI plugin executes arbitrary commands with user host privileges. | Isolate `trivy` execution inside `srx-sandbox` with least-privilege filesystem mounts. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Silent HTTPS egress in `AirgapLocal` workspace** | High | Medium | Sandbox network deny log | Force `--offline-scan` and `--skip-db-update` on every managed `VerifyLane 2` invocation. |
| **Redistribution violation from bundling DB feeds** | High | Low | Archive license audit | Classify Trivy as `Interop`; never bundle `trivy`, `trivy-db`, `trivy-java-db`, or `trivy-checks`. |
| **Missing local `trivy-db` causes offline scan failure** | Medium | Medium | Non-zero exit code from `trivy` | Report missing local DB clearly and keep native `Lane 0` RustSec/OSV checks green. |
| **Slow monorepo or container scan blocks feedback** | Medium | High | `VerifyLane 2` timeout threshold | Run Trivy asynchronously outside inner edit loops. |
| **Unapproved `trivy-mcp` HTTP/SSE socket opens** | High | Low | Default policy check | Block non-loopback HTTP and SSE MCP transports. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevSecOps, platform, and compliance engineers who scan containers, Kubernetes manifests, Terraform plans, Git repos, and SBOM pipelines. |
| **Positioning & Messaging** | All-in-one `Apache-2.0` security scanner that unifies CVE, IaC, secret, license, and SBOM checks under one `trivy` binary. |
| **Distribution & Acquisition Channels** | High-velocity GitHub repo (`aquasecurity/trivy`, `41,254` stars, `v0.77.0`), `trivy.dev` docs, CI plugins, IDE extensions, and `trivy-mcp`. |
| **Pricing, Packaging & Monetization** | Open-core funnel: `$0` `Apache-2.0` CLI plus separately licensed DB feeds (`trivy-db`, `trivy-java-db`, `trivy-checks`) and commercial Aqua Platform (`Undisclosed` prices). |
| **Sales Motion & Adoption Loop** | Self-serve CLI and CI use (`trivy image`, `trivy fs`, `SARIF 2.1.0`) converts teams into centralized Aqua Security enterprise dashboards. |
| **Ecosystem, Partnerships & Moats** | Broad OS and container vulnerability feeds, CycloneDX/SPDX/SARIF support, and an active community plugin ecosystem. |
| **Retention, Expansion & Risks** | Strong CI pipeline stickiness. Hundreds of MB in local DB caches, separate DB license terms, and default HTTPS pulls hurt air-gapped hosts. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat user-installed `trivy` as an optional `Interop` scanner. `srx doctor` finds it on `PATH`, and `srx-verify` runs it inside `srx-sandbox` during async `VerifyLane 2`.
* **Zero-lock-in land-and-expand path:** Ingest `SARIF 2.1.0` results into `VerificationEnvelope` and `srx-editor` beside fast native `Lane 0` RustSec and OSV checks. Teams stay independent of Go binaries and commercial Aqua SaaS.
* **Boundary messaging:** Keep `trivy`, `trivy-db`, `trivy-java-db`, and `trivy-checks` external and unbundled. Force `--offline-scan` and `--skip-db-update` under `AirgapLocal`, and block non-loopback `trivy-mcp` HTTP or SSE listeners.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* One command covers container images, OS packages, filesystems, Git repositories, IaC configs, SBOMs, and secret patterns.
* `SARIF 2.1.0` output integrates into verification pipelines and editor diagnostics.
* The `Apache-2.0` binary and plugin ecosystem support broad cloud-native environments.

### How Sharbh Outperforms or Uses It

* Sharbh classifies Trivy as **`Interop`** and never bundles the binary or its databases.
* `srx doctor` discovers a user-installed `trivy` binary on `PATH`.
* `srx-verify` invokes `trivy` out-of-process in **`VerifyLane 2`** inside `srx-sandbox` and passes `--offline-scan` inside `AirgapLocal` workspaces.
* Sharbh ingests `SARIF 2.1.0` output into the unified verification envelope beside native `Lane 0` RustSec and OSV results.
* Sharbh applies default policy rules to block unapproved `trivy-mcp` HTTP or SSE listeners.

### Structural Weaknesses Sharbh Refuses to Inherit

* Sharbh refuses to bundle `trivy` binaries or redistribute `trivy-db`, `trivy-java-db`, and `trivy-checks` archives.
* Sharbh refuses silent HTTPS database downloads inside `AirgapLocal` workspaces.
* Sharbh refuses to run container or IaC scans inside `VerifyLane 0` edit loops.

---

## Primary Sources

* [aquasecurity/trivy GitHub Repository](https://github.com/aquasecurity/trivy)
* [Trivy Releases (`v0.77.0`)](https://github.com/aquasecurity/trivy/releases)
* [Trivy Official Documentation](https://trivy.dev/docs/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
