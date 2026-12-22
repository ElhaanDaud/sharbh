# Claude Flow (`ruvnet/ruflo`, formerly `ruvnet/claude-flow`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [ruvnet/ruflo](https://github.com/ruvnet/ruflo)
* **Access & License:** Open-source, **`MIT`** (renamed from `ruvnet/claude-flow` to `ruvnet/ruflo`)
* **Language / Stack:** **TypeScript / Node.js** meta-orchestrator (`AgentDB` / `RuVector`, `SONA`, WASM `Agent Booster`, MCP tools, hooks)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Claude Flow (`ruflo`)** (`ruvnet/ruflo`)
* **Rename Alias:** `ruvnet/ruflo` (formerly `ruvnet/claude-flow`)

> **Rename notice:** Upstream renamed `ruvnet/claude-flow` to `ruvnet/ruflo`. Both names refer to the same repository.
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ruvnet/ruflo` | SPDX `MIT` | release `v3.88.0` | stars `84,856` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Node.js CLI (`npx ruflo@latest init`, legacy `npx claude-flow`). |
| **TUI** | Partial | Terminal status output and interactive session hooks over host CLIs. |
| **Desktop GUI** | None | Relies on external IDE/terminal hosts. |
| **IDE** | Partial | Integrates into `Claude Code`, `Codex`, and `MCP`-capable editors. |
| **Web** | None | No standalone hosted cloud IDE workspace. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Entrypoints:** `npx ruflo@latest init` replaces legacy `npx claude-flow`; `CLAUDE.md` and `CLAUDE.local.md` govern typed hook rules.
* **Memory backends:** Optional PostgreSQL/`RuVector` configuration enables persistent `HNSW` vector recall across sessions.
* **Community wrappers:** Ships as an installable plugin across `Claude Code` and `Codex` ecosystems with extensive custom hook packs.

---

## Core Concepts & Technical Mechanisms

Ruflo (formerly `claude-flow`) is a `Node.js` multi-agent meta-harness wrapping external CLI agents such as `Claude Code` and `Codex` with hierarchical swarm topologies, vector memory, lifecycle hooks, and hundreds of `MCP` tools.

* **Hive Mind & swarm topologies:** Orchestrates `54+` to `100+` specialized agent personas (architects, coders, reviewers, testers, docs leads) in hierarchical, mesh, or pipeline swarms.
* **Supervising `Queen` router:** Coordinates task decomposition, consensus passes, and `stream-JSON` data chaining across peer agents.
* **Dense `MCP` tool surface:** Exposes hundreds of native `MCP` tools, endpoints, and plugins bridging local files, databases, search, and external services.
* **Typed policy hooks (`CLAUDE.md`):** Interprets `CLAUDE.md` and `CLAUDE.local.md` as execution policies enforced through lifecycle hooks and `Context Autopilot` compaction guards.
* **`AgentDB` / `RuVector` memory:** Pairs `HNSW` vector indices (with `PostgreSQL` backends) to retrieve project decisions and session context across runs.
* **`SONA` adaptive routing:** Tracks execution outcomes to adjust agent selection heuristics dynamically over time.
* **`WASM` `Agent Booster` modules:** Offloads lightweight local transformations and preprocessing from LLM calls to reduce token spend.
* **Tiered model delegation:** Routes simple subtasks to cheaper local/small models while reserving frontier models for architecture and synthesis.
* **CLI bootstrap (`npx ruflo@latest init`):** Initializes project configs, hooks, and `MCP` servers over `Node.js` (alongside legacy `npx claude-flow`).
* **Frequent rebrand & `v3` churn:** Evolved rapidly from `claude-flow` to `ruflo` (`v3.88.0`), carrying heavy marketing claims and rapid breaking API turnover.

```mermaid
flowchart LR
    User["Developer Prompt"] --> CLI["ruflo Node.js Meta-Harness (v3.88.0)"]
    CLI --> Hooks["Lifecycle Hooks (CLAUDE.md Policy)"]
    CLI --> Queen["Queen Coordinator (Mesh / Hierarchy Swarm)"]
    Queen --> Agents["54+ Specialized Agent Personas"]
    Queen --> MCP["Hundreds of Native MCP Tools"]
    Queen --> Mem["AgentDB / RuVector (HNSW / Postgres) + SONA"]
```

---

## Release Notes and Feature Evolution

* **Rebrand (`claude-flow` -> `ruflo`):** Renamed upstream repository from `ruvnet/claude-flow` to `ruvnet/ruflo` while keeping legacy `npx claude-flow` alias references.
* **`v3.88.0` (`84,782` stars, pushed `2026-12-20`):** Daily-active `MIT` `Node.js` release bundling `AgentDB`/`RuVector`, `SONA`, `WASM` `Agent Booster`, typed `CLAUDE.md` hooks, and hundreds of `MCP` tools.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` to avoid stacking a redundant `Node.js` swarm meta-orchestrator atop Sharbh's pure-Rust ADE.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / File | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `npx ruflo@latest init` | Bootstrap | Initializes hooks, configs, `MCP` servers | Built-in `srx` zero-config init |
| `CLAUDE.md` / `CLAUDE.local.md` | Hooks | Typed policy hooks + compaction guards | Canonical `.agents/` + `Cedar` policy |
| `AgentDB` / `RuVector` | Memory | `HNSW` + optional `PostgreSQL` recall | Embedded `srx-kernel.db` (`SQLite`) |
| `Agent Booster` (`WASM`) | Offload | Local transforms saving LLM calls | Pure-Rust AST tools (`srx-index`) |
| `SONA` | Routing | Outcome-adaptive agent selection | Deterministic DAG + `srx-llm` tiers |

---

## Developer Workflow Analysis

1. **Bootstrap:** Developer executes `npx ruflo@latest init` to wire `CLAUDE.md` hooks, swarm topologies, and `MCP` servers onto `Claude Code` or `Codex`.
2. **Dispatch swarm:** `Queen` router decomposes tasks across `54+`–`100+` personas calling hundreds of `MCP` tools.
3. **Recall memory:** `AgentDB`/`RuVector` queries `HNSW`/`PostgreSQL` memory while `SONA` adapts routing heuristics.
4. **Sharbh approach:** Runs lean fresh-context micro-workers over transactional `srx-kernel.db` leases, `5` hard circuit breakers, CoW worktrees (`srx-vcs`), and `50`–`100` token progressive `srx-mcp` stubs.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** `v3.88.0` holds `84,782` GitHub stars with daily-active commits pushed `2026-12-20`.
* **Claimed token reduction:** Upstream claims `75%`–`80%` token savings via `Agent Booster` WASM transforms and tiered routing; no independent reproducible SWE-bench harness verifies those claims (`Unmeasured` net savings vs. swarm prompt overhead).
* **Swarm sprawl:** Advertises `54+`–`100+` agent types and hundreds of `MCP` tools, creating substantial prompt-schema overhead when loaded broadly.

---

## Security Posture, CVEs, and User Pain Points

* **Redundant meta-orchestration layer (pain point):** Rebuilds worktrees, memory, hooks, `MCP` routing, and task planning inside `Node.js`—duplicating capabilities Sharbh implements natively in pure Rust.
* **Swarm token burn & latency (pain point):** Hierarchical `Queen` + peer-to-peer chat swarms multiply round-trip calls, latency, and debugging complexity without deterministic completion proofs.
* **Rebrand and churn risk:** Rapid rebranding (`claude-flow` -> `ruflo`) and high release velocity (`v3.88.0`) create fragile automation contracts.
* **Heavy external DB/Node tax:** Optional `PostgreSQL` + `HNSW` vector stacks and Node runtime dependencies undermine local zero-daemon simplicity.
* **`MCP` tool-schema bloat:** Exposing hundreds of `MCP` tools saturates context windows and increases wrong-tool selection rates.
* **CVEs and advisories:** No specific NVD CVE assignments verified for `ruvnet/ruflo` `v3.88.0` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Huge adoption (`84,782` stars, `v3.88.0`, `MIT`); lifecycle hooks enforcing `CLAUDE.md` policy; local `WASM` offload concept (`Agent Booster`). |
| **Weaknesses** | Redundant `Node.js` meta-layer; `54+`–`100+` persona swarm token burn; hundreds of `MCP` tools bloat context; rapid churn/rebrand (`claude-flow` -> `ruflo`); optional `Postgres` tax. |
| **Opportunities** | Delivering progressive `50`–`100` token `srx-mcp` stubs, fresh-context micro-workers, and pure-Rust AST offloads inside `srx-kernel`. |
| **Threats** | Runaway multi-persona API costs, wrong-tool selection from bloated `MCP` schemas, and breaking churn across `v3.x` releases. |

### Strategic Takeaways

* **SO:** Run deterministic wave DAGs with fresh-context micro-workers over `srx-kernel.db` leases and CoW worktrees (`FF-ORC-001`).
* **WO:** Expose `50`–`100` token progressive tool stubs per role in `srx-mcp` rather than loading hundreds of schemas at once.
* **ST:** Keep `ruvnet/ruflo` excluded strictly from Sharbh's pure-Rust workspace (`ADR-0001`, `ADR-0006`).
* **WT:** Replace unverified marketing token-saving claims with reproducible blind `srx-oracle` benchmarks.

---

## Competitive Positioning and TCO

| Dimension | `Ruflo` / `claude-flow` | `Claude Code` Direct | `Sharbh` (`srx-kernel`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (excluded meta-layer) | Subscription / API | `MIT` core (`$0`) | Low token burn |
| **Idle Footprint** | `Node.js` + opt `Postgres` | CLI process | `<50 MB` local `srxd` | Zero DB server |
| **Offline / Air-Gap** | Needs local endpoints | `0%` cloud-centric | Full `AirgapLocal` default | Local-first |
| **MCP Schema Tax** | Hundreds of tools loaded | User-configured | `50`–`100` token stubs | Progressive |
| **Sharbh Status** | **Disqualified** | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Multi-Agent Dev** | Run parallel workers reliably. | Chat swarms burn tokens & drift. | Low; keep standard `AGENTS.md`. | `srx-kernel` DAG + `srx-oracle`. |
| **Context-Budget Eng** | Keep tool schemas lean per turn. | Hundreds of `MCP` tools bloat prompts. | Zero; built-in progressive mode. | `50`–`100` token `srx-mcp` stubs. |
| **Solo Local Operator** | Persist memory without extra DBs. | Optional `Postgres`/`HNSW` ops tax. | Low; single local `SQLite` DB. | Embedded `srx-kernel.db`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue persona impersonates verifier pass. | `Queen` coordination pass. | Blind out-of-band `srx-oracle`. |
| **Tampering** | Wrong `MCP` tool mutates unintended files. | Typed `CLAUDE.md` hooks. | `Cedar` + CoW worktree `srx-sandbox`. |
| **Repudiation** | Disputed action inside `100+` agent swarm. | `stream-JSON` logs. | Signed `srx-audit.db` + `ChangeId`. |
| **Information Disclosure** | Swarm broadcasts secrets across personas. | Manual hygiene. | `srx-redact` + per-task scope bounds. |
| **Denial of Service** | Peer-to-peer swarm exhausts API budget. | Tiered model routing. | `5` persistent SQLite circuit breakers. |
| **Elevation of Privilege** | Broad `MCP` catalog exposes dangerous shell. | Lifecycle hook scripts. | Role-scoped `srx-mcp` + fail-closed `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Swarm chat-loop token explosion** | High | High | Rapid API spend drain | Budget alert | Fresh-context DAG + circuit breakers. |
| **Wrong-tool call from bloated `MCP` list** | High | High | Unintended edit/command | Policy block | Progressive `50`–`100` token stubs. |
| **Breaking churn across `v3.x` rebrand** | Medium | High | Broken scripts/hooks | CI error | Stable first-party Rust interfaces. |
| **Heavy `Postgres`/`HNSW` ops failure** | Medium | Medium | Memory layer offline | Connection error | Embedded `SQLite` `srx-kernel.db`. |
| **Unverified `75%`–`80%` savings claim** | Low | Medium | Misleading capacity plan | Eval check | Measure locally inside `srx-oracle`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Power CLI developers and prompt hobbyists who orchestrate multi-persona `Claude Code` and `Codex` swarms from `Node.js`. |
| **Positioning & Messaging** | Hive Mind `Queen` coordination, `54+` personas, `AgentDB` memory, and `WASM` `Agent Booster` modules promise `75%`–`80%` token savings. |
| **Distribution & Acquisition Channels** | Viral `MIT` GitHub repository (`84,856` stars, `v3.88.0`), `npx ruflo@latest init`, and `Claude Code` plugin groups. |
| **Pricing, Packaging & Monetization** | Free `MIT` npm package (`$0` software price); users pay model API fees and optional `PostgreSQL` ops (`Undisclosed` revenue). |
| **Sales Motion & Adoption Loop** | Developers bootstrap `CLAUDE.md` hooks with `npx ruflo@latest init`, test swarm topologies, and connect `RuVector` persistence. |
| **Ecosystem, Partnerships & Moats** | Large `84K+` star community, `54+` prebuilt personas, and hundreds of `MCP` tools drive strong viral curiosity. |
| **Retention, Expansion & Risks** | Daily `v3.88.0` commits sustain buzz; `claude-flow` to `ruflo` rebrand churn, `MCP` schema bloat, and swarm token burn erode trust. |

### Sharbh Counter-GTM Playbook

* Remove redundant `Node.js` meta-orchestration, optional `PostgreSQL` server tax, and unstable `v3.x` rebrand churn from engineering stacks (`ADR-0001`, `ADR-0006`).
* Migrate `CLAUDE.md` rules into `.agents/` with `Cedar`, `srx-kernel` wave DAGs (`FF-ORC-001`), `srx-vcs` worktrees, and `50`–`100` token `srx-mcp` stubs (`ADR-0002`, `ADR-0004`).
* Replace unverified `75%`–`80%` savings claims and chat swarms with `srx-oracle` blind verification and `5` SQLite circuit breakers under pure `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Popularized lifecycle hooks turning `CLAUDE.md` policy rules into runtime checkpoints and explored local WASM transforms to trim redundant LLM edits.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh rejects `ruvnet/ruflo` to avoid stacking a heavy Node.js swarm meta-orchestrator atop its `MIT` pure-Rust ADE (`ADR-0001`, `ADR-0006`).
* **Deterministic wave DAGs:** `srx-kernel` runs lean, fresh-context micro-workers over transactional SQLite leases (`srx-kernel.db`) with `5` hard circuit breakers and CoW worktrees (`srx-vcs`) (`ADR-0002`, `ADR-0004`, `FF-ORC-001`).
* **Progressive MCP disclosure:** `srx-mcp` surfaces minimal `50`–`100` token tool stubs per role rather than dumping hundreds of tool schemas into context (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Wrapping a pure-Rust daemon inside a Node.js swarm meta-orchestrator.
* Running unverified multi-persona chat swarms that burn tokens without oracle-gated progress.
* Loading hundreds of MCP tool schemas simultaneously or requiring Postgres for solo local memory.

---

## Primary Sources

* [ruvnet/ruflo GitHub repository (formerly claude-flow)](https://github.com/ruvnet/ruflo)
* [Ruflo / Claude Flow documentation and releases](https://github.com/ruvnet/ruflo/releases)
* [Model Context Protocol specification](https://modelcontextprotocol.io)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* Upstream rename alias: `ruvnet/ruflo` (formerly `ruvnet/claude-flow`)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
