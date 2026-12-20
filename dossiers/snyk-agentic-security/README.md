# Snyk Agentic Security (`snyk/cli` / Evo / Snyk Studio)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [snyk/cli](https://github.com/snyk/cli) | [Snyk Evo Agentic AppSec](https://snyk.io)
* **Access & License:** **Proprietary** commercial SaaS, CLI, IDE plugins, and MCP hooks (contributor + credit pricing; `snyk/cli` GitHub SPDX reports `NOASSERTION`)
* **Language / Stack:** Proprietary cloud analysis engines, Go/TypeScript CLI (`snyk`), IDE plugins, and MCP governance interceptors (AI-BOM, tool-call policy)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Snyk Agentic Security** (Evo / Snyk Studio / Agent Fix)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `snyk/cli` | SPDX `NOASSERTION` | release `v1.1310.0` | stars `5,727` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `snyk test`, `snyk code test`, `snyk container`, and `snyk iac` emit JSON and `SARIF 2.1.0` reports. |
| **TUI** | None | Linear terminal output only. |
| **Desktop GUI** | None | No standalone desktop app ships outside IDE extensions. |
| **IDE** | Full | Snyk Studio plugins integrate into VS Code, JetBrains, Cursor, and Windsurf with Agent Fix hints. |
| **Web** | Full | Enterprise SaaS portal tracks AI-BOMs, MCP governance policies, reachability, and compliance. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Snyk Evo Agentic AppSec:** Targets AI-generated code and multi-agent software factories with MCP server inventory, AI-BOM tracking, and runtime tool-call policy guardrails.
* **Snyk Studio / Agent Fix:** Feeds structured remediation prompts back to IDE coding agents inside editors when SAST or SCA checks fail.
* **Standard `SARIF 2.1.0` output:** `snyk code test --sarif` emits portable finding bundles compatible with `srx-verify` local triage.
* **License hygiene (`NOASSERTION`):** Do not treat `snyk/cli` as permissive open source despite public GitHub hosting.

---

## Core Concepts and Technical Mechanisms

* **Multi-layer AST + SCA + IaC scanning:** Correlates proprietary vulnerability databases with code reachability, container layers, and Terraform/Kubernetes misconfigs.
* **MCP server supply-chain governance:** Tracks installed MCP servers and skill packs to catch shadow AI tools, excessive permissions, and malicious endpoints.
* **Automated remediation loops:** Connects scanner alerts directly into agentic fix generation and re-verification cycles.

```mermaid
flowchart LR
    Repo["Repo + Lockfiles + MCP Config"] --> Cli["snyk CLI (Proprietary, v1.1310.0)"]
    Cli --> Cloud["Snyk Cloud / Evo Engine"]
    Cloud --> AiBom["AI-BOM + MCP Governance Policy"]
    Cloud --> Sarif["SARIF 2.1.0 Findings"]
    Sarif --> Triage["srx-verify Local Triage (UntrustedExternal)"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and release cadence:** `5,727` GitHub stars (`snyk/cli`, release `v1.1310.0`, pushed `2026-12-18`).
* **Offline vs. cloud latency:** Cloud SAST/SCA round-trips take seconds to minutes versus `<200 ms` local `osv-scanner` / `rustsec` / `ast-grep-core` inner-loop checks (`Unmeasured`).
* **Commercial pricing:** Contributor-seat and credit-based enterprise pricing (`snyk.io/plans`).

---

## Security Posture, CVEs, and User Pain Points

* **Mandatory cloud source upload:** Snyk Code and Evo transmit repository archives or AST graphs to vendor servers for analysis.
* **Closed `NOASSERTION` licensing:** Cannot bundle, embed, or fork `snyk/cli` inside Sharbh's `MIT` core.
* **Seat/credit rate limits:** Free and lower commercial tiers cap monthly scan counts aggressively on active CI pipelines.
* **External alert prompt-injection risk:** Imported SARIF messages and dependency advisories must stay tagged `TrustRank::UntrustedExternal` before reaching coding agents.

---

## Architectural Trade-offs and Limitations

* **Closed cloud dependency:** Fails inside `Airgap-Local` or strictly offline solo workflows.
* **SaaS vendor lock-in:** Reachability graphs, AI-BOMs, and suppression rules live inside proprietary cloud APIs.
* **Duplicate local OSS overlap:** Basic Rust/OSV/SBOM scanning already runs free locally via `rustsec-cargo-audit` and `osv-scanner`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Strong enterprise MCP governance vision (AI-BOMs, shadow-tool detection, runtime policy visibility) paired with mature `SARIF 2.1.0` interchange.
* Established enterprise SCA database and IDE fix loops.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` via `SARIF 2.1.0` only:** Teams with active Snyk contracts ingest external Snyk `SARIF` reports into `srx-verify` (`TrustRank::UntrustedExternal`) without bundling `snyk/cli` in core (`ADR-0001`, `ADR-0004`, `FF-VRF-003`).
* **Zero-egress pure-local OSS baseline:** Runs `rustsec-cargo-audit`, `osv-scanner` (`Apache-2.0`), `sigstore`, and `ast-grep-core` locally offline at zero seat cost (`ADR-0002`, `ADR-0005`, `ADR-0006`).
* **Native MCP/SBOM governance:** Tracks installed MCP servers, SPDX licenses, and `Cedar` tool-call policies inside `srxd` with no cloud account required (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never upload private source code to a proprietary SaaS scanner by default.
* Never gate local dependency or MCP policy checks behind commercial credits.
* Never bundle `NOASSERTION` CLI binaries inside Sharbh's `MIT` installer.

---

## Primary Sources

* [snyk/cli Repository (`NOASSERTION`)](https://github.com/snyk/cli)
* [Snyk Official Site & Evo Agentic AppSec](https://snyk.io)
* [OSV-Scanner Dossier](../osv-scanner/README.md)
* [RustSec Cargo Audit Dossier](../rustsec-cargo-audit/README.md)

---

## Cross-References

* [OSV-Scanner Dossier](../osv-scanner/README.md)
* [RustSec Cargo Audit Dossier](../rustsec-cargo-audit/README.md)
* [Enterprise AppSec CNAPP Dossier](../enterprise-appsec-cnapp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
