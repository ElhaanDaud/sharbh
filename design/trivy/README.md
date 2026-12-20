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

## Cross-References

* [ADE Landscape Matrix](../landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
