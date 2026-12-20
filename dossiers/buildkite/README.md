# Buildkite

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [Buildkite](https://buildkite.com) | [buildkite/agent](https://github.com/buildkite/agent) | [buildkite/buildkite-mcp-server](https://github.com/buildkite/buildkite-mcp-server)
* **Access & License:** Hybrid — SaaS control plane **Proprietary** (Free / Pro / Enterprise usage-based tiers); `buildkite/agent` and `buildkite/buildkite-mcp-server` **MIT** (experimental Preflight CLI terms unverified as of December 2026)
* **Language / Stack:** Proprietary cloud orchestration plane plus **Go** single binaries (`buildkite/agent`, `buildkite/buildkite-mcp-server`) and hosted MCP endpoints (`https://mcp.buildkite.com/mcp`, `/readonly`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Buildkite**
<!-- srx:research:start -->
* **Verified Snapshot:** repos `buildkite/agent` + `buildkite/buildkite-mcp-server` (`MIT`) | SaaS control plane `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `buildkite-agent` runs pipelines on private infrastructure; Preflight CLI runs experimental local checks. |
| **TUI** | None | No full-screen terminal UI ships. |
| **Desktop GUI** | None | Web dashboard and CLI/MCP surfaces only. |
| **IDE** | Indirect | Coding agents (Claude Code, Codex, Cursor) attach via `buildkite-mcp-server`. |
| **Web** | Full | Hosted pipeline graphs, job logs, Test Engine analytics, and audit trails. |
| **Mobile** | None | Mobile web access and alert webhooks only. |
| **Tablet** | Partial | Responsive web dashboard viewing. |
| **TV** | Indirect | Wallboard status views commonly rendered in browsers. |

### Hidden Flags, Environment Variables, and Wrappers

* **Token-bounded MCP tools (`buildkite-mcp-server`):** Ships `get_build_failure_summary`, `wait_for_build`, and bounded log tail/regex search tools so multi-megabyte raw CI logs never flood agent context windows.
* **Read-only hosted endpoint (`/readonly`):** Exposes `https://mcp.buildkite.com/mcp/readonly` to separate safe failure inspection from build retry/mutation scopes.
* **Scoped step tokens:** Uses `$BUILDKITE_AGENT_ACCESS_TOKEN` to bound permissions per dynamic pipeline step and agentic CI job.
* **Self-hosted runner decoupling:** Organizations run `buildkite/agent` on private bare-metal, cloud VMs, or Kubernetes while Buildkite SaaS handles scheduling and dashboards.

---

## Core Concepts and Technical Mechanisms

* **Hybrid control-plane / private-runner split:** Keeps proprietary source builds, signing keys, and large caches on customer infrastructure while centralizing orchestration, Test Engine analytics, and audit logs.
* **Context-bounded agentic CI debugging:** Summarizes failing steps, exit codes, and regex-matched stack traces over MCP instead of dumping raw megabyte logs.
* **Dynamic pipeline generation:** Emits YAML pipeline graphs dynamically at runtime from repository diffs and monorepo dependency tools.
* **Automated build remediation:** Enables authorized agents to diagnose broken PR builds, push targeted fixes, and verify green retries under immutable audit logs.

```mermaid
flowchart LR
    Agent["srx-agent"] --> Proxy["srx-sandbox Proxy (/readonly default)"]
    Proxy --> Mcp["buildkite-mcp-server (Go, MIT)"]
    Mcp --> Api["Buildkite SaaS Control Plane (Proprietary)"]
    Api --> Runner["Self-Hosted buildkite/agent (Go, MIT)"]
    Mcp --> Sum["get_build_failure_summary + Regex Tail"]
    Sum --> Agent
```

---

## Empirical Metrics and Benchmarks

* **Token savings on CI logs:** Bounded summaries and regex tails prevent multi-megabyte raw log blowouts (`Unmeasured` exact compression ratio inside Sharbh CI).
* **Control-plane latency:** Round-trip inspection adds cloud API latency versus local `cargo-nextest` JUnit XML diagnostics (`Unmeasured`).
* **Pricing scaling:** SaaS usage fees scale by active users and job/test volumes (`buildkite.com/pricing` carries live tables).

---

## Security Posture, CVEs, and User Pain Points

* **Cloud control-plane dependency:** Core scheduling requires internet connectivity and a Buildkite account — unusable as an offline local-first CI foundation.
* **API token blast radius:** Granting write-scoped Buildkite MCP tokens lets prompt-injected agents trigger arbitrary builds or access sensitive job artifacts unless restricted to `/readonly`.
* **External Go binary coupling:** Running `buildkite-mcp-server` adds a separate Go binary outside Sharbh's pure-Rust workspace.
* **Unverified Preflight terms:** Licensing and retention details for experimental Preflight CLI and hosted agent runners remain unverified as of December 2026.

---

## Architectural Trade-offs and Limitations

* **Closed orchestration SaaS:** Cannot self-host the Buildkite control plane inside `Airgap-Local` networks.
* **CI-layer latency:** Remote pipeline round-trips are slower than local worktree checks during active development.
* **No local ADE provenance:** Audit logs track CI jobs rather than local `ChangeId` edit-to-prompt history.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `MIT`-licensed MCP server pattern (`get_build_failure_summary`, bounded log tail/regex search) protecting agent context budgets.
* Decouples private self-hosted execution runners cleanly from centralized CI scheduling.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** For teams already on Buildkite, Sharbh connects to `MIT` `buildkite-mcp-server` (defaulting to `/readonly` scope) behind explicit MCP boundaries — zero Go code enters `srxd` (`ADR-0001`, `ADR-0006`, `FF-CI-001`).
* **Token-bounded local diagnostics (Refinery):** Applies the exact bounded-summary and regex-tail discipline locally over `cargo-nextest` JUnit XML and structured `rustc` JSON output for offline debugging (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Credential isolation + `Cedar` gating:** Seals Buildkite tokens in the `srx-sandbox` host egress proxy, requiring explicit `Cedar` approval for build triggers or retries (`ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never depend on a proprietary cloud CI SaaS control plane for offline local verification.
* Never expose write-scoped CI API tokens directly to sandboxed agent processes.
* Never dump unbounded multi-megabyte raw CI logs directly into LLM context windows.

---

## Primary Sources

* [Buildkite Official Site](https://buildkite.com)
* [buildkite/agent Repository (`MIT`)](https://github.com/buildkite/agent)
* [buildkite/buildkite-mcp-server Repository (`MIT`)](https://github.com/buildkite/buildkite-mcp-server)
* [Buildkite Agentic CI Documentation](https://buildkite.com/docs)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
