# Buildkite

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** Hybrid — SaaS control plane **Proprietary** (Free/Pro/Enterprise tiers, usage-based pricing); `buildkite/agent` and `buildkite/buildkite-mcp-server` **MIT** *(experimental Preflight CLI and hosted platform licensing not independently verified)*
* **Language / Stack:** Proprietary cloud control plane + **Go** single binaries (`buildkite/agent`, `buildkite/buildkite-mcp-server`); hosted MCP endpoints (`https://mcp.buildkite.com/mcp`, `/readonly`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Buildkite**

---

## Core Concepts & Technical Mechanisms

Buildkite decouples a proprietary cloud CI orchestration plane from self-hosted execution runners and exposes an `MIT`-licensed Go MCP server for agentic CI debugging.

* **Token-Bounded MCP Failure Inspection:** `buildkite-mcp-server` exposes pipelines, builds, jobs, Test Engine data, and logs using context-bounded tools — `get_build_failure_summary`, `wait_for_build`, and bounded log tail/regex search — preventing multi-megabyte raw CI logs from exhausting agent context windows.
* **Self-Hosted Runner Architecture:** Organizations run `buildkite/agent` on private infrastructure while offloading scheduling and dashboards to Buildkite's control plane.
* **Dynamic Pipelines & Scoped Steps:** Supports dynamic pipeline generation, `$BUILDKITE_AGENT_ACCESS_TOKEN`-scoped LLM steps, and experimental Preflight local validation.

---

## Architectural Trade-offs & Limitations

* **Proprietary Cloud Control Plane:** Core orchestration is closed-source SaaS requiring internet access and a Buildkite account — unsuitable as a local-first CI or merge-queue foundation.
* **Go Binary & External Service Coupling:** `buildkite-mcp-server` runs out-of-process as a separate Go binary hitting external Buildkite APIs.
* **Unverified Preflight Terms:** Licensing and terms for Buildkite's experimental Preflight CLI and hosted agent platform components were not independently verified as of December 2026.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Practical `MIT`-licensed MCP server pattern (`get_build_failure_summary`, bounded log tail/regex search) keeping remote CI log inspection token-efficient.
* Decouples self-hosted execution agents cleanly from centralized CI scheduling.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** For teams already running Buildkite CI, Sharbh connects to the `MIT`-licensed `buildkite-mcp-server` binary (or `/readonly` endpoint) across explicit MCP boundaries to inspect remote build failures and trigger policy-approved retries — zero Go code or Buildkite SDK enters `ade-daemon`.
* **Token-bounded diagnostics adopted locally:** Sharbh applies the same bounded-summary and regex-tail discipline natively inside its local Refinery (`cargo-nextest` JUnit XML + structured `rustc` JSON diagnostics) so offline agents diagnose failures without waiting on cloud CI.
* **Credential isolation:** Buildkite API tokens remain strictly inside Sharbh's host credential-injecting egress proxy, defaulting to `/readonly` scope unless `Cedar` policies explicitly permit build triggers or retries.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary SaaS control planes as a prerequisite for local build, test, or merge-queue verification.
* Dumping unbounded raw CI logs into LLM context windows.
* Granting autonomous agents unrestricted remote CI mutation tokens inside worker sandboxes.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
