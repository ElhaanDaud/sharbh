# Moltis

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [moltis-org/moltis](https://github.com/moltis-org/moltis) | [moltis.org](https://moltis.org)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (`1.91+`, about `270K` LoC across `59` Cargo crates, single binary, SQLite + FTS + vector memory, WASM tools, container sandbox)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Moltis** (`moltis-org/moltis`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `moltis-org/moltis` | SPDX `MIT` | release `20261023.01` | stars `3,029` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships the `moltis` single binary (`4.7K` LoC) for server startup and local control. |
| **TUI** | Partial | Terminal commands administer the persistent agent daemon and configuration. |
| **Desktop GUI** | None | Runs as a server daemon rather than a native GPU code editor. |
| **IDE** | None | No built-in editor buffer, AST tree, or language server surface. |
| **Web** | Partial | Exposes local server endpoints for persistent personal agent sessions. |
| **Mobile** | None | No native mobile companion app is documented in the root README. |
| **Tablet** | None | No tablet workspace app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Distribution channels:** Ships Homebrew `Formula`, `Dockerfile`, and Cargo source builds across a `59`-crate Rust workspace.
* **Tracked workspace config:** Repository root includes `.beads`, `.superset`, `.claude`, and `biome.json` alongside `Cargo.toml` and `clippy.toml`.
* **Local key boundary:** Design notes state that provider API keys stay local on the operator machine.

---

## Core Concepts and Technical Mechanisms

* **Single-binary Rust daemon:** Combines tool execution, configuration validation, MCP bridging, memory, voice, and browser control in one binary.
* **Container-sandboxed commands:** Executes shell and tool commands inside a sandboxed container instead of directly on the host.
* **WASM tool packs:** Compiles helper tools (`moltis-wasm-calc`, `moltis-wasm-web-fetch`, `moltis-wasm-web-search`) via `moltis-wasm-precompile` (`1.4K` LoC).
* **Integrated MCP and plugin plane:** Pairs `moltis-mcp`, `moltis-mcp-agent-bridge`, `moltis-skills`, and `moltis-plugins` (`11.5K` LoC) over `stdio` and `HTTP/SSE`.
* **Hybrid local memory:** Bundles `moltis-memory`, `moltis-qmd`, `moltis-code-index`, and `moltis-projects` (`11.7K` LoC) on SQLite + FTS + vector storage.
* **Voice and browser crates:** Isolates optional multimodal adapters in `moltis-voice` and `moltis-browser` (`9.2K` LoC).

```mermaid
flowchart LR
    Cli["moltis Binary (4.7K LoC)"] --> Cfg["moltis-config (10.3K LoC)"]
    Cli --> Tools["moltis-tools (37.0K LoC)"]
    Tools --> Container["Sandboxed Container Runtime"]
    Tools --> Wasm["WASM Tools (calc / fetch / search)"]
    Cli --> Mcp["moltis-mcp + Bridge + Skills (11.5K LoC)"]
    Cli --> Mem["SQLite + FTS + Vector Memory (11.7K LoC)"]
    Cli --> Mm["moltis-voice + moltis-browser (9.2K LoC)"]
```

---

## Release Notes and Feature Evolution

* **`20261023.01` (`2026-10-23`, pushed `2026-12-21`, `3,029` stars, `376` forks, `MIT`):** Active `59`-crate Rust workspace (`~270K` LoC, Rust `1.91+`) with prior semver tags `v0.10.18` and `v0.10.17`. Added CodSpeed benchmark tracking, container-per-command isolation, precompiled WASM tools, `stdio` plus `HTTP/SSE` MCP integration, and SQLite hybrid memory.

---

## Application Settings, Keybindings, and Configuration Schema

* **Dedicated config crate:** Centralizes schema parsing and validation inside `moltis-config` (`10.3K` LoC).
* **Credential boundary:** Stores API keys locally on the host and prevents direct transmission to untrusted tool containers.
* **Extensibility layout:** Separates MCP servers, plugins, skills, and project registries into dedicated crates and data directories.
* **Container policy:** Requires a container runtime for command execution to enforce host isolation.

---

## Developer Workflow Analysis

1. **Install single binary:** Operator builds the `59`-crate workspace or installs through Homebrew or Docker.
2. **Validate local config:** `moltis-config` checks provider credentials, MCP endpoints, and sandbox rules on startup.
3. **Run sandboxed tools:** Agent invokes shell tools inside containers and lightweight utilities inside WASM sandboxes.
4. **Recall project context:** `moltis-memory` and `moltis-code-index` query SQLite FTS and vector indexes across sessions.
5. **Attach external tools:** Operator mounts MCP servers over `stdio` or `HTTP/SSE` through `moltis-mcp-agent-bridge`.

---

## Empirical Metrics and Benchmarks

* **Codebase scale:** About `270K` LoC across `59` Cargo crates (`moltis-tools` `37.0K`, `moltis-config` `10.3K`, `moltis-memory` group `11.7K`, `moltis-mcp` group `11.5K`, `moltis-voice`/`browser` `9.2K`, `moltis` CLI `4.7K`, WASM tools `1.4K`).
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (tracks performance externally via CodSpeed).
* **GitHub traction:** `3,029` stars and `376` forks on `moltis-org/moltis` (`MIT`), release `20261023.01`.

---

## Security Posture, CVEs, and User Pain Points

* **Container dependency:** Enforces container sandboxing for commands, which adds Docker or container-daemon overhead on developer laptops.
* **Broad personal-agent scope:** Combines voice, browser, web fetch, web search, and code index in one daemon, which enlarges the audit surface (`270K` LoC).
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Large `59`-crate compile times and container-runtime setup friction hurt quick CLI adoption.

---

## Architectural Trade-offs and Limitations

* **Personal-agent focus vs ADE control plane:** Targets persistent personal assistants rather than multi-agent CoW worktrees, `Refinery` merge queues, and GPU code editors.
* **No first-class worktree DAG:** Lacks native Git worktree scheduling, deterministic CI gate promotion, and blind oracle verification.
* **Monolithic crate count:** `270K` LoC across `59` crates increases maintenance cost compared to a compact core daemon (`srxd`).

---

## SWOT Analysis

* **Strengths:** Pure-Rust `MIT` single binary, local-only key posture, container-sandboxed tools, WASM utility sandboxes, `stdio` plus `HTTP/SSE` MCP, and SQLite hybrid memory.
* **Weaknesses:** Heavy `59`-crate (`~270K` LoC) codebase, container-runtime requirement, and no native code editor or CoW worktree DAG.
* **Opportunities:** Validates Sharbh's pure-Rust daemon split (`srxd`, `srx-sandbox`, `srx-mcp`, `srx-memory`) and precompiled WASM helper tools (`ADR-0001`, `ADR-0007`).
* **Threats:** Rapid feature growth across voice, browser, and agent memory risks scope creep and slower security audits.

---

## Competitive Positioning and TCO

| Dimension | Moltis (`20261023.01`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Implementation scale | `~270K` LoC (`59` Rust crates) | Lean `30`-crate `v0.1.0` core |
| Command sandbox | Container-only isolation | `Landlock` / `Seatbelt` / `Cedar` + optional microVM |
| Extension sandbox | Precompiled WASM tools | `WASI 0.3` Component Model plugins |
| Memory engine | SQLite + FTS + vector | SQLite FTS5 + local vector + `RRF` (`srx-memory`) |
| Multi-agent VCS | No CoW worktree merge queue | CoW worktrees + `Refinery` (`ADR-0005`) |

* **Operational TCO:** Native OS sandboxing (`Landlock`/`Seatbelt`) avoids mandatory Docker daemon memory and startup tax on laptops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security-conscious operator:** Wants a single Rust binary where keys stay local and commands run outside the host root.
* **Self-hosted agent builder:** Wants SQLite FTS plus vector memory and MCP bridging without hosted cloud databases.
* **Multi-agent ADE team:** Needs CoW worktree isolation, merge queues, and native diff review beyond a personal server.
* **Switching costs:** Low for MCP servers and SQLite data; Sharbh preserves `stdio` and `HTTP/SSE` MCP compatibility.

---

## STRIDE Threat Model

| Category | Risk in Moltis (`20261023.01`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Misconfigured HTTP/SSE MCP endpoint | Signed MCP identities + allowlisted endpoints |
| **Tampering** | Compromised WASM or plugin crate | `Cedar` capability policies + signed `WASI` components |
| **Repudiation** | Missing tamper-evident tool trail | Append-only `srx-audit.db` receipts |
| **Information Disclosure** | Host secret leaks via bridge tools | `ByoProxyInjected` host-side keyring vault |
| **Denial of Service** | Unbounded container or browser spawn | Per-agent cgroup/budget limits inside `srxd` |
| **Elevation of Privilege** | Broad container bind mounts | Default-deny OS sandbox + explicit path scopes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Container daemon unavailable | Commands cannot execute | High | Startup health probe | Provide zero-daemon `Landlock`/`Seatbelt` tier |
| Unbounded vector/FTS growth | Disk and query latency spike | Medium | DB size metrics in `doctor` | Cap retention and run incremental compaction |
| Large workspace build failure | Slow upgrades and CI churn | Medium | Cargo build duration drift | Keep core `srx` crate graph compact |
| Overbroad MCP bridge permissions | Unintended side effects | High | `Cedar` policy denial log | Fail-closed per-tool approval defaults |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-minded solo operators and self-hosted AI builders who run persistent personal agent daemons with local API keys. |
| **Positioning & Messaging** | Markets a single-binary `MIT` Rust daemon (`270K` LoC, `59` crates) that keeps provider keys local and isolates commands inside containers. |
| **Distribution & Acquisition Channels** | Distributes open-source builds on GitHub (`moltis-org/moltis`, `3,029` stars, `376` forks), `moltis.org`, Homebrew `Formula`, `Dockerfile`, and Cargo. |
| **Pricing, Packaging & Monetization** | Ships `MIT` open-source software at zero license cost with BYO provider keys; commercial tiers or revenue stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses developer self-serve adoption: install the binary, validate keys in `moltis-config`, attach `MCP` bridges, and index repos in SQLite. |
| **Ecosystem, Partnerships & Moats** | Builds stickiness via precompiled `WASM` helper tools (`moltis-wasm-precompile`), `stdio`/`HTTP`/`SSE` `MCP` adapters, and SQLite FTS plus vector memory. |
| **Retention, Expansion & Risks** | Retains users through persistent `moltis-memory` state; `59`-crate compile sprawl and mandatory container runtime friction slow team expansion. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target teams frustrated by mandatory Docker container overhead for local commands and `59`-crate (`270K` LoC) workspace compile friction.
* **Migration & proof-of-value motion:** Migrate `stdio`/`HTTP`/`SSE` `MCP` endpoints and SQLite context into `srxd`, `srx-mcp`, `srx-memory`, and `srx-sandbox` (`ADR-0001`, `ADR-0007`). Add native `Landlock`/`Seatbelt` confinement and CoW `Refinery` queues (`ADR-0005`).
* **Counter-messaging:** Personal agent daemons expand scope into voice and browsers without an ADE core. Sharbh delivers a focused `MIT` Rust control plane with zero daemon sprawl.

---

## How Sharbh Surpasses or Uses This

### What Makes Moltis Effective Today

* Proves a pure-Rust `MIT` single binary can unify tool execution, WASM helpers, MCP bridging, SQLite hybrid memory, voice, and browser adapters.
* Demonstrates clear security intent with local-only provider keys and mandatory command sandboxing.

### How Sharbh Outperforms or Uses It

* **Zero-daemon OS sandboxing:** Adds native `Landlock` and `Seatbelt` confinement with `Cedar` policy checks inside `srx-sandbox`, avoiding mandatory container-daemon overhead (`ADR-0007`).
* **Full ADE control plane:** Extends the persistent Rust daemon model with CoW Git worktrees, deterministic `Refinery` merge queues, blind oracle review, and a native GPU editor (`ADR-0001`, `ADR-0005`).
* **Lean crate topology:** Preserves modular boundaries under Sharbh's `Apache-2.0` core without absorbing `270K` LoC of personal-assistant scope.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a container daemon for routine local command sandboxing.
* Bundling broad personal-assistant features without CoW worktree or code-review architecture.
* `59`-crate workspace sprawl before core ADE workflows stabilize.

---

## Primary Sources

* [moltis-org/moltis Repository (MIT)](https://github.com/moltis-org/moltis)
* [Moltis Documentation Site](https://moltis.org)
* [moltis-org/moltis Releases](https://github.com/moltis-org/moltis/releases)

---

## Cross-References

* [Claw Code Dossier](../claw-code/README.md)
* [Hermes Agent Dossier](../hermes-agent/README.md)
* [NanoClaw Dossier](../nanoclaw/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
