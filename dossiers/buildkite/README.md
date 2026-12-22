# Buildkite

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [Buildkite](https://buildkite.com) | [buildkite/agent](https://github.com/buildkite/agent) | [buildkite/buildkite-mcp-server](https://github.com/buildkite/buildkite-mcp-server)
* **Access & License:** Hybrid — SaaS control plane **Proprietary** (Free / Pro / Enterprise usage-based tiers); `buildkite/agent` and `buildkite/buildkite-mcp-server` **MIT** (experimental Preflight CLI terms unverified as of December 2026)
* **Language / Stack:** Proprietary cloud orchestration plane plus **Go** single binaries (`buildkite/agent`, `buildkite/buildkite-mcp-server`) and hosted MCP endpoints (`https://mcp.buildkite.com/mcp`, `/readonly`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Buildkite**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `buildkite/agent` | SPDX `MIT` | release `v4.23.0` | stars `1,126` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `buildkite-agent` runs pipelines on private infrastructure; Preflight CLI runs experimental local checks. |
| **TUI** | None | No full-screen terminal UI ships. |
| **Desktop GUI** | None | Web dashboard and CLI/MCP surfaces only. |
| **IDE** | Indirect | Coding agents (`Claude Code`, `Codex`, `Cursor`) attach through `buildkite-mcp-server`. |
| **Web** | Full | Hosted pipeline graphs, job logs, Test Engine analytics, and audit trails. |
| **Mobile** | None | Mobile web access and alert webhooks only. |
| **Tablet** | Partial | Responsive web dashboard view. |
| **TV** | Indirect | Wallboard status views rendered in browsers. |

### Hidden Flags, Environment Variables, and Wrappers

* **Token-bounded MCP tools (`buildkite-mcp-server`):** Ships `get_build_failure_summary`, `wait_for_build`, and bounded log tail/regex search tools so multi-megabyte raw CI logs never flood agent context windows.
* **Read-only hosted endpoint (`/readonly`):** Exposes `https://mcp.buildkite.com/mcp/readonly` to separate safe failure inspection from build retry or mutation scopes.
* **Scoped step tokens:** Reads `$BUILDKITE_AGENT_ACCESS_TOKEN` to bound permissions per dynamic pipeline step and agentic CI job.
* **Self-hosted runner decoupling:** Teams run `buildkite/agent` on private bare-metal, cloud VMs, or Kubernetes while Buildkite SaaS handles scheduling and dashboards.

---

## Core Concepts and Technical Mechanisms

Buildkite splits private build execution (`MIT` Go `buildkite/agent`) from a proprietary SaaS orchestration plane and adds an `MIT` `buildkite-mcp-server` for context-bounded agentic CI debugging.

* **Hybrid control-plane split:** Keeps source builds, signing keys, and large caches on customer runners while `SaaS` handles scheduling, dashboards, and `Test Engine` analytics.
* **Bounded failure summaries:** `get_build_failure_summary` returns failed steps, exit codes, and key excerpts instead of raw multi-megabyte logs.
* **Regex log search tools:** `buildkite-mcp-server` filters `CI` logs by regex and bounded tail windows to protect `LLM` context budgets.
* **Read-only endpoint (`/readonly`):** Separates safe read inspection at `/mcp/readonly` from write scopes that trigger or retry builds.
* **Dynamic pipeline uploads:** Emits `YAML` pipeline graphs at runtime from repository diffs and monorepo dependency tools.
* **Scoped step tokens:** Bounds each job with `$BUILDKITE_AGENT_ACCESS_TOKEN` to limit `API` reach per step.
* **Wait-and-poll tool (`wait_for_build`):** Lets coding agents monitor active pipeline states without shell sleep loops.
* **Go single-binary footprint:** Ships both `buildkite/agent` and `buildkite-mcp-server` as standalone `MIT` `Go` executables.
* **Self-hosted runner privacy:** Keeps private source trees inside customer `VPC`s, bare-metal, or `Kubernetes` nodes.
* **Immutable audit logs:** Records build triggers, agent identities, and retry actions inside `SaaS` compliance trails.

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

## Release Notes and Feature Evolution

* **Self-hosted runner architecture (`MIT`):** Maintained open `buildkite/agent` runners decoupled from proprietary cloud orchestration.
* **Agentic CI MCP wave (`MIT`):** Published `buildkite/buildkite-mcp-server` with `get_build_failure_summary`, `wait_for_build`, and `/readonly` hosted endpoint.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process `MCP` **`Interop`** target defaulting to `/readonly`; local diagnostics use `Refinery` + `cargo-nextest`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `/mcp/readonly` endpoint | MCP URL | Read-only CI inspection scope | Default in `srx-mcp` |
| `BUILDKITE_AGENT_ACCESS_TOKEN` | Env var | Per-step scoped API access | Sealed in `srx-sandbox` proxy |
| `get_build_failure_summary` | MCP tool | Bounded failure excerpt output | Pattern mirrored in `Refinery` |
| `wait_for_build` | MCP tool | Event wait for job completion | Used only for external CI jobs |
| Dynamic pipeline `YAML` | Repo | Runtime-generated CI step graph | External CI artifact only |

---

## Developer Workflow Analysis

1. **Attach `/readonly` MCP:** Team connects `buildkite-mcp-server` out-of-process with `/readonly` scope as default.
2. **Debug local first:** `Refinery` runs `cargo-nextest` JUnit XML and `rustc` JSON diagnostics offline with bounded summaries.
3. **Inspect failed remote CI:** Agent calls `get_build_failure_summary` and regex tail search rather than raw log dumps.
4. **Gate write actions:** Build triggers or retries require explicit `Cedar` approval through the host egress proxy.
5. **Verify green retry:** Agent monitors authorized retries via `wait_for_build` and attaches results to review evidence.

---

## Empirical Metrics and Benchmarks

* **Token savings on CI logs:** Bounded summaries and regex tails prevent multi-megabyte raw log blowouts (`Unmeasured` exact ratio inside Sharbh CI).
* **Control-plane latency:** Remote inspection adds cloud API round-trips compared to local `cargo-nextest` JUnit XML checks (`Unmeasured`).
* **Pricing scaling:** SaaS usage fees scale by active users and job/test volumes (`buildkite.com/pricing` carries live tables).

---

## Security Posture, CVEs, and User Pain Points

* **Cloud control-plane dependency:** Core scheduling needs internet access and a Buildkite account, which blocks offline local-first CI use.
* **API token blast radius:** Write-scoped MCP tokens let prompt-injected agents trigger builds or read artifacts unless locked to `/readonly`.
* **External Go binary coupling:** `buildkite-mcp-server` adds a separate Go binary outside Sharbh's pure-Rust workspace.
* **Unverified Preflight terms:** Licensing and retention terms for experimental Preflight CLI and hosted runners stay unverified as of December 2026.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `buildkite-mcp-server` as of `2026-12-20`; write-token scope remains the primary exposure.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Private `MIT` Go runners; clean `MIT` `buildkite-mcp-server`; bounded failure summaries; `/readonly` scope split; strong enterprise audit logs. |
| **Weaknesses** | Proprietary cloud SaaS control plane; unusable offline/`AirgapLocal`; external Go binary; unverified Preflight CLI terms. |
| **Opportunities** | Mirror `get_build_failure_summary` bounded-log design locally over `cargo-nextest` XML and `rustc` JSON (`FF-CI-001`). |
| **Threats** | Prompt-injected CI logs abusing write-scoped Buildkite API tokens to trigger unauthorized builds or leak artifacts. |

### Strategic Takeaways

* **SO:** Connect existing Buildkite teams through `MIT` `buildkite-mcp-server` with `/readonly` default (`FF-CI-001`).
* **WO:** Apply bounded-summary and regex-tail discipline locally inside `Refinery` over `cargo-nextest` JUnit XML (`ADR-0002`, `ADR-0003`).
* **ST:** Seal Buildkite tokens in the `srx-sandbox` host egress proxy and gate retries with `Cedar` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never embed Go CI binaries or depend on proprietary SaaS control planes inside Sharbh's `MIT` offline core.

---

## Competitive Positioning and TCO

| Dimension | `Buildkite` (`MIT` + `Proprietary` `Interop`) | Local `Refinery` (`MIT` Core) | Self-Hosted `GitLab`/`Jenkins` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | SaaS usage-based (`$0` agent `MIT`) | `MIT` core (`$0`) | Infra + OSS/enterprise mix | Zero core SaaS |
| **Idle Footprint** | Go agent + cloud SaaS | Zero extra CI daemon | Heavy JVM/Rails servers | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Blocked (SaaS control plane) | Full `AirgapLocal` default | Self-hosted LAN possible | Local-first |
| **Agent Log UX** | Bounded `MCP` summaries | Bounded `nextest` / `rustc` | Often raw megabyte logs | Token-bounded |
| **Sharbh Status** | Optional `MCP` `Interop` | Built-in local verifier | Separate dossiers | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Release Engineer** | Debug failed PR builds quickly. | Raw CI logs blow token budgets. | Zero; attach `/readonly` MCP. | Bounded summary inspection. |
| **Security Engineer** | Restrict agent CI permissions. | Broad write tokens invite abuse. | Low; enforce `Cedar` + proxy. | Host-sealed tokens + `/readonly`. |
| **Solo Developer** | Verify commits offline fast. | SaaS CI requires cloud account. | Zero; run `Refinery` locally. | Instant local `nextest` loop. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue MCP server mimics Buildkite. | TLS hosted endpoint / pinned binary. | Pin endpoint inside `srx-mcp`. |
| **Tampering** | Prompt injection triggers bad retry. | `/readonly` default scope. | Require explicit `Cedar` write grant. |
| **Repudiation** | Disputed build retry or cancel. | SaaS immutable audit logs. | Log action in `VerificationEnvelope`. |
| **Information Disclosure** | Job log leaks secret or token. | Secret redaction + scoped tokens. | Seal tokens in `srx-sandbox` proxy. |
| **Denial of Service** | Agent polls or triggers build loop. | `wait_for_build` + rate limits. | Cap retry count per change. |
| **Elevation of Privilege** | Guest agent reads CI write token. | `$BUILDKITE_AGENT_ACCESS_TOKEN` scoping. | Keep zero tokens inside guest RAM. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Write-scoped token prompt injection** | Critical | Medium | Unauthorized builds/secrets | `Cedar` / proxy block | Lock default to `/readonly` endpoint. |
| **SaaS outage blocks verification** | High | Low | Stalled remote CI | HTTP health alert | Run local `Refinery` verification. |
| **Raw CI log exhausts agent context** | Medium | High | Broken reasoning / token cost | Context size alert | Use `get_build_failure_summary` + regex. |
| **Preflight CLI license drift** | Medium | Medium | Compliance uncertainty | Dependency audit | Exclude unverified Preflight CLI. |
| **Go MCP binary version skew** | Low | Medium | Broken tool schema | MCP capability probe | Pin tested release digest. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise release engineers, monorepo platform leads, and security-conscious organizations running self-hosted CI runners on private VPCs, bare metal, or Kubernetes. |
| **Positioning & Messaging** | Hybrid CI/CD platform splitting private source execution (`MIT` Go `buildkite/agent`, `v4.23.0`) from centralized SaaS scheduling, `Test Engine` analytics, and context-bounded agentic MCP tools. |
| **Distribution & Acquisition Channels** | Commercial `buildkite.com` SaaS tiers paired with open-source `MIT` GitHub packages (`buildkite/agent`, `1,126` stars; `buildkite/buildkite-mcp-server`) and hosted endpoints (`https://mcp.buildkite.com/mcp`, `/readonly`). |
| **Pricing, Packaging & Monetization** | Hybrid model: free `MIT` Go agent and MCP server (`$0`) paired with proprietary usage-based Free, Pro, and Enterprise SaaS plans (`buildkite.com/pricing`; experimental Preflight CLI terms unverified). |
| **Sales Motion & Adoption Loop** | Teams deploy self-hosted `buildkite-agent` runners to keep source code and signing keys inside private infrastructure, then expand into `Test Engine` and paid Buildkite user/job volume tiers. |
| **Ecosystem, Partnerships & Moats** | Clean hybrid control/data-plane trust split, dynamic pipeline `YAML` generation, scoped `$BUILDKITE_AGENT_ACCESS_TOKEN` steps, and `get_build_failure_summary` + `/readonly` MCP tooling. |
| **Retention, Expansion & Risks** | Proprietary SaaS control plane blocks `AirgapLocal` offline CI, and write-scoped MCP tokens risk prompt-injected retries. Go binaries sit outside pure-Rust stacks, and Preflight CLI licensing remains unverified. |

### Sharbh Counter-GTM Playbook

* Position `buildkite-mcp-server` as an optional out-of-process `Interop` connector for Buildkite orgs. Default strictly to `/readonly` scope inside `srx-mcp` (`ADR-0001`, `ADR-0006`, `FF-CI-001`).
* Mirror `get_build_failure_summary` and regex log tails offline inside `Refinery` over `cargo-nextest` JUnit XML and `rustc` JSON. Seal Buildkite tokens in `srx-sandbox` proxy + `Cedar` + `VerificationEnvelope` (`ADR-0002`–`ADR-0008`).
* Maintain strict boundaries: keep Go CI binaries out of `<50 MB` `MIT` `srxd`. Exclude unverified Preflight CLI terms, and never require cloud CI SaaS for local commit verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `MIT`-licensed MCP server pattern (`get_build_failure_summary`, bounded log tail/regex search) that protects agent context budgets.
* Decouples private self-hosted execution runners cleanly from centralized CI scheduling.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** For teams already on Buildkite, Sharbh connects to `MIT` `buildkite-mcp-server` (default `/readonly` scope) behind explicit MCP boundaries with zero Go code in `srxd` (`ADR-0001`, `ADR-0006`, `FF-CI-001`).
* **Token-bounded local diagnostics (`Refinery`):** Applies bounded-summary and regex-tail discipline locally over `cargo-nextest` JUnit XML and structured `rustc` JSON output for offline debugging (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Credential isolation and `Cedar` gating:** Seals Buildkite tokens in the `srx-sandbox` host egress proxy and requires explicit `Cedar` approval for build triggers or retries (`ADR-0004`, `ADR-0007`, `ADR-0008`).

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
