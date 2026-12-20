# Trivy

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [aquasecurity/trivy](https://github.com/aquasecurity/trivy)
* **Access & License:** **Aqua Security** (`aquasecurity/trivy`): **`Apache-2.0`**; separate vulnerability database terms apply to `trivy-db`, `trivy-java-db`, and `trivy-checks`
* **Language / Stack:** **Go** CLI binary, plugin ecosystem, and `trivy-mcp` server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`trivy` (`aquasecurity/trivy`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aquasecurity/trivy` | SPDX `Apache-2.0` | release `v0.77.0` | stars `41,225` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Aqua Security develops Trivy as an all-in-one security scanner for containers, filesystems, Git repositories, and infrastructure code. Sharbh treats Trivy as an optional external `VerifyLane 2` target.

* **Multi-target scans:** Trivy scans container images, root filesystems, Git history, Kubernetes manifests, Terraform plans, and Helm charts.
* **Security domains:** One CLI detects CVEs, exposed secrets, license violations, and IaC misconfigurations, and exports SBOM documents.
* **Standard outputs:** Trivy outputs JSON, CycloneDX, SPDX, and **`SARIF 2.1.0`** reports for CI and code-scan dashboards.
* **MCP server and plugins:** Aqua publishes `trivy-mcp` and CLI plugins. `trivy-mcp` exposes scan commands over stdio, streamable HTTP, and SSE transports.
* **External databases:** Trivy relies on separate artifacts (`trivy-db`, `trivy-java-db`, and `trivy-checks`) published to container registries on a regular schedule.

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
