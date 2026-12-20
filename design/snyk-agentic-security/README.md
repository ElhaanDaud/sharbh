# Snyk Agentic Security

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [snyk/cli](https://github.com/snyk/cli)
* **Access & License:** **Proprietary** commercial SaaS / CLI / IDE / MCP hooks (contributor + credit pricing)
* **Language / Stack:** Proprietary cloud + CLI/IDE/MCP policy interceptors
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Snyk Agentic Security** (Evo / Snyk Studio / Agent Fix)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `snyk/cli` | SPDX `NOASSERTION` | release `v1.1310.0` | stars `5,727` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Snyk Agentic Security targets enterprise governance over coding-agent toolchains:

* **MCP & skill supply-chain auditing:** Scans configured MCP servers and agent skill bundles for risky permissions, known CVEs, and prompt-injection surfaces.
* **Tool-loop policy hooks & Agent Fix:** Intercepts coding-agent tool invocations against enterprise policy rules and applies few-shot security remediation fixes inline.

---

## Architectural Trade-offs & Limitations

* **Closed-source SaaS & telemetry dependency:** Requires commercial Snyk accounts, cloud telemetry, and credit-metered licensing.
* **External policy drift:** Relying solely on an external proprietary hook creates competing authorization decisions alongside Sharbh's native `Cedar` engine.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses real enterprise risk: unaudited third-party MCP servers and malicious skill scripts entering developer machines.

### How Sharbh Outperforms or Uses It
* **Optional enterprise `Interop` hook only:** Organizations standardizing on Snyk can invoke user-installed Snyk CLI/MCP checks externally (emitted into `srx-audit.db` as SARIF).
* **Open native supply-chain auditing in Sharbh core:** Sharbh enforces MCP/skill security natively in `MIT` Rust via **CAS-pinned immutable skill FDs**, **Sigstore** bundle checks, **`cargo-deny` + non-Cargo SBOM gates** (Section 17.2), and a single monotonic deny-wins **`AgentPolicyGate`** (`cedar-policy`).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never gates basic MCP/skill supply-chain safety behind a proprietary SaaS account or cloud telemetry.
* Never introduces dual competing authorization layers that cause policy drift against `Cedar`.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 17.2, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
