# Serena

* **Category:** Section 16. Collaboration, Native VCS/Git 3.0, Indexing, Protocols & CNCF/Kubernetes
* **Source / Distribution:** `https://github.com/oraios/serena` (`uv tool install serena-agent`; MCP server)
* **Access & License:** **Open Source** (`MIT`)
* **Language / Stack:** **Python** (`SolidLSP` wrapper over 40+ language servers; optional JetBrains plugin)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `oraios/serena` | SPDX `NOASSERTION` | release `v2.1.0` | stars `32,419` | pushed `2026-12-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `serena init` and `serena start-mcp-server` manage projects and language servers. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | Partial | Integrates through MCP into Claude Code, Cursor, Windsurf, Cline, and optional JetBrains plugin. |
| **Web** | None | No standalone web IDE client. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No wallboard view. |

### Hidden Flags, Environment Variables, and Wrappers

* **MCP server flags:** `serena start-mcp-server --context <claude-code|ide|desktop-app|codex> --project <path> --project-from-cwd --transport <stdio|streamable-http|sse>` scopes tools and target workspace.
* **Global config file:** `~/.serena/serena_config.yml` controls `gui_log_window`, `web_dashboard_listen_address`, default language backends, and logging preferences.
* **Context profiles:** `--context` filters exposed MCP tool schemas to match host editor or CLI capabilities.

---

## Core Concepts and Technical Mechanisms

* **Symbol-level MCP toolkit:** `oraios/serena` replaces regex grep and whole-file reads with typed `MCP` tools over classes, functions, methods, and variables.
* **Precision symbol lookup:** `find_symbol` resolves definitions by symbol name and AST hierarchy to shrink token usage on large repositories.
* **Cross-file reference map:** `find_referencing_symbols` traces callers and dependents across files so agents measure refactor blast radius before edits.
* **Atomic structural edits:** `insert_after_symbol`, symbol body replacement, and global rename mutate target definitions cleanly without fragile line-number offsets.
* **Polyglot `SolidLSP` layer:** The Python `SolidLSP` abstraction manages `LSP` child processes across `40+` programming languages and optional `JetBrains` index bridges.
* **Project initialization CLI:** `serena init` prepares workspace metadata while `uv tool install serena-agent` distributes the `v2.1.0` Python package.
* **Server entrypoint flags:** `serena start-mcp-server` launches the stateful daemon with `--project <path>` or `--project-from-cwd` workspace targeting.
* **Host context profiles:** The `--context` flag filters exposed `MCP` schemas for `claude-code`, `ide`, `desktop-app`, or `codex` clients.
* **Multi-transport modes:** The `--transport` option switches between local `stdio` subprocesses, `streamable-http`, and `sse` endpoints.
* **Global YAML configuration:** `~/.serena/serena_config.yml` stores default language backends, `gui_log_window` toggles, and `web_dashboard_listen_address` bindings.
* **IDE client ecosystem:** Hosts such as `Claude Code`, `Cursor`, `Windsurf`, and `Cline` attach to `serena` through standard `MCP` JSON settings.

```mermaid
flowchart LR
    Client["MCP Client (IDE / CLI Agent)"] --> Server["serena start-mcp-server (Python, v2.1.0)"]
    Server --> Backend["SolidLSP Backend (40+ Languages / JetBrains)"]
    Backend --> Tools["find_symbol / find_referencing_symbols / insert_after_symbol"]
```

---

## Release Notes and Feature Evolution

* **`v2.1.0` (`pushed 2026-12-14`, `32,387` stars, `MIT`):** Python `SolidLSP` MCP server supporting `40+` languages, `--context` client filtering, `streamable-http` and `sse` transports, and optional JetBrains index reuse.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / File / Tool | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **MCP startup** | `serena init`, `serena start-mcp-server` | Stateful single-project MCP daemon | Shared `srxd` `srx-index` daemon |
| **Client profile** | `--context <claude-code\|ide\|desktop-app\|codex>` | Filters exposed tools per host client | Role-scoped `srx-mcp` catalogs |
| **Project targeting** | `--project <path>`, `--project-from-cwd` | Selects workspace root to index | Pooled multi-worktree `srx-index` |
| **Transport** | `--transport <stdio\|streamable-http\|sse>` | Defaults to local `stdio` subprocess | Pure-Rust `MCP` / `ACP v2` UDS |
| **Global config** | `~/.serena/serena_config.yml` | `gui_log_window`, `web_dashboard_listen_address` | Loopback-only `.srx/config.toml` |
| **Semantic tools** | `find_symbol`, `find_referencing_symbols`, `insert_after_symbol` | AST-scoped reads and atomic symbol edits | Zero-copy `ropey` + `Cedar` + `ChangeId` |

---

## Developer Workflow Analysis

1. **Register MCP server:** Developer configures `serena start-mcp-server --context ide --project-from-cwd` in client MCP JSON.
2. **Locate definitions:** Agent calls `find_symbol` instead of full-file reads to fetch compact symbol spans.
3. **Trace blast radius:** Agent calls `find_referencing_symbols` across `40+` LSP backends before editing shared APIs.
4. **Apply symbol edits:** Agent executes `insert_after_symbol` or global rename in one atomic call.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `32,387` GitHub stars (`oraios/serena`, release `v2.1.0`, pushed `2026-12-14`).
* **Language breadth:** Covers `40+` programming languages through `SolidLSP` and optional JetBrains bridges.
* **Memory footprint:** Python plus per-worktree LSP RAM versus pooled `srx-index` remains `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Unsandboxed edits:** Semantic mutation tools write files directly without `Cedar` checks or pre-write intent leases.
* **Per-worktree LSP RAM bloat (pain point):** Spawning fresh language servers per worktree strains laptop memory.
* **Cold index delay (pain point):** First-turn symbol lookups stall while new `SolidLSP` processes warm up.
* **Dashboard bind risk:** Misconfiguring `web_dashboard_listen_address` beyond loopback exposes local trace views.

---

## Architectural Trade-offs and Limitations

* **Python and multi-LSP RAM bloat:** A Python MCP daemon plus separate language server processes consume large idle memory per worktree.
* **Cold index latency:** Fresh LSP backends for each parallel agent worktree stall first-turn symbol lookups.
* **No sandboxed edit guard:** Symbol tools mutate files directly without `Cedar` capability checks, CoW worktrees, or pre-write intent leases.
* **External MCP coupling:** Serena operates as an add-on server separate from the editor buffer, VCS graph, and test oracle.
* **No human UI surface:** Teams cannot inspect Serena symbol graphs or review edits inside a native visual viewer.

---

## SWOT Analysis

* **Strengths:** Semantic `find_symbol` and `find_referencing_symbols` MCP tools, atomic symbol edits, `40+` languages via `SolidLSP`, JetBrains index reuse, and `32,387` stars (`v2.1.0`).
* **Weaknesses:** **SPDX `NOASSERTION` watch-item** (manual license verification needed); Python daemon + per-worktree LSP RAM bloat; cold index startup delay; unsandboxed writes.
* **Opportunities:** Pooled incremental `srx-index` (`tree-sitter` + `SCIP` + LRU `LSP`) eliminates duplicated Python/LSP overhead ([ADR-0003](../../adr/0003-search.md), [ADR-0007](../../adr/0007-sandbox.md)).
* **Threats:** Misconfiguring `web_dashboard_listen_address` beyond loopback exposes local workspace trace views to LAN peers.

---

## Competitive Positioning and TCO

| Dimension | Serena (`v2.1.0`) | Sharbh `srx-index` Target |
| --- | --- | --- |
| Primary license | `MIT` (SPDX `NOASSERTION`) | Clean-room `MIT` core |
| Idle footprint | Python MCP + LSP per worktree | Pooled `srx-index` (`<30 MB` idle) |
| Edit safety | Direct unsandboxed file writes | `Cedar` + intent leases (`ADR-0007`) |
| Rollback link | Outside VCS / buffer graph | Zero-copy `ropey` + `ChangeId` |
| Transport | `stdio` / `streamable-http` / `sse` | Pure-Rust `MCP` / `ACP v2` UDS |
| Human UI | None (MCP server only) | Integrated call-graph + diff UI |

* **Operational TCO:** Pooling one `srx-index` across parallel worktrees cuts laptop RAM usage and removes cold-start LSP stalls.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Large-repo engineer:** Wants AST symbol definitions and callers without burning tokens on full-file regex scans.
* **Multi-worktree team:** Wants shared symbol indexes that stay warm across parallel agent branches.
* **Security engineer:** Wants `Cedar`-gated symbol edits and loopback-only local trace bindings.
* **Switching costs:** Low; Serena's MCP config removes cleanly with zero repository lock-in when switching to built-in `srx-index` tools.

---

## STRIDE Threat Model

| Category | Risk in Serena (`v2.1.0`) | Mitigation in Sharbh (`srx-index` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Non-loopback `web_dashboard_listen_address` | Loopback-only / partitioned UDS + cap token |
| **Tampering** | Unsandboxed symbol edit modifies sensitive code | `Cedar` policy + pre-write intent leases |
| **Repudiation** | Semantic writes lack `ChangeId` provenance | Record symbol edits in `srx-audit.db` |
| **Information Disclosure** | Exposed trace dashboard leaks source snippets | Zero LAN dashboard by default |
| **Denial of Service** | Per-worktree LSP copies exhaust RAM | Shared pooled `srx-index` + LRU eviction |
| **Elevation of Privilege** | Direct MCP writes bypass permission checks | Single `AgentPolicyGate` (`ADR-0007`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Per-worktree LSP RAM spike | Laptop OOM under swarms | High | High RSS monitor alert | Pool shared `srx-index` (`ADR-0003`) |
| Cold LSP warm-up delay | First-turn lookup stalls | Low | Slow RPC telemetry | Incremental `tree-sitter` + `SCIP` cache |
| Exposed trace bind address | Local LAN info leak | Medium | Bind host check | Lock to UDS / `127.0.0.1` |
| Unchecked refactor mutation | Unintended cross-file break | Medium | Pre-write lease check | `Cedar` gate + `ChangeId` rollback |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Developers using `Claude Code`, `Cursor`, `Windsurf`, `Cline`, or JetBrains who want symbol-level `MCP` tools across large repos (`32,419` stars). |
| **Positioning & Messaging** | Semantic `MCP` toolkit (`find_symbol`, `find_referencing_symbols`, `insert_after_symbol`) cutting token waste across `40+` languages via `SolidLSP`. |
| **Distribution & Acquisition Channels** | Viral `GitHub` repo (`oraios/serena`, `v2.1.0`), `uv tool install serena-agent`, optional JetBrains plugin, and `MCP` server registry guides. |
| **Pricing, Packaging & Monetization** | Declared `MIT` in documentation (`SPDX` `NOASSERTION` on GitHub API, `$0` local runtime); commercial plans, ARR, and customer counts are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer-led `MCP` JSON registration (`serena start-mcp-server --context`) delivers immediate token savings over full-file regex reads. |
| **Ecosystem, Partnerships & Moats** | Broad `40+` language `SolidLSP` coverage plus JetBrains index reuse across `stdio`, `streamable-http`, and `sse` `MCP` clients. |
| **Retention, Expansion & Risks** | Per-worktree Python plus `LSP` RAM bloat, cold-start index delays, unsandboxed file writes, and `web_dashboard_listen_address` bind risks limit swarm scale. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Target multi-worktree teams hit by per-worktree `SolidLSP` memory exhaustion, cold index stalls, and unsandboxed `MCP` symbol mutations.
* **Migration and proof-of-value motion:** Drop external `serena` JSON configs for `srxd`'s pooled `MIT` `srx-index` (`<30 MB` idle, `tree-sitter` + `SCIP` + pooled `LSP`, `ADR-0003`), `ropey` `ChangeId` edits, and `Cedar` intent leases (`ADR-0007`).
* **Counter-messaging:** Shared pure-Rust semantic indexing with loopback UDS `MCP`/`ACP v2` transport and built-in call-graph UI eliminates Python daemon bloat.

---

## How Sharbh Surpasses or Uses This

### What Makes Serena Effective Today

* Proves symbol-level retrieval and atomic edits cut wasted tokens and reduce patch failures.
* Supports more than 40 languages through a unified `LSP` and optional JetBrains backend.
* Fits standard MCP clients with minimal JSON setup.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Shared Rust index daemon:** `srx-index` shares incremental `tree-sitter`, `SCIP`, and pooled `LSP` indexes across all parallel worktrees inside `srxd` ([ADR-0003](../../adr/0003-search.md)).
* **Zero-copy `ropey` edits:** Atomic symbol transforms mutate `srx-editor` buffers directly with `ChangeId` rollback checkpoints.
* **Policy-gated symbol writes:** Every refactor checks `Cedar` permissions and pre-write intent leases before disk changes occur ([ADR-0007](../../adr/0007-sandbox.md)).
* **No Python daemon overhead:** Pure-Rust MCP and `ACP v2` endpoints eliminate Python startup latency and reduce idle RSS sharply.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python MCP wrappers that duplicate heavy language-server instances for each agent worktree.
* Unsandboxed symbol mutation tools detached from `ChangeId` diffs and intent leases.
* Disconnected CLI servers with no shared `ropey` buffer or interactive call-graph UI.

---

## Primary Sources

* [oraios/serena GitHub Repository](https://github.com/oraios/serena)
* [Serena Releases (`v2.1.0`)](https://github.com/oraios/serena/releases)
* [Serena README](https://github.com/oraios/serena/blob/main/README.md)
* [oraios/serena Issues](https://github.com/oraios/serena/issues)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
