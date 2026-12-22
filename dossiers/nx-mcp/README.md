# Nx + nx-mcp

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [nrwl/nx](https://github.com/nrwl/nx)
* **Access & License:** Core framework and `nx-mcp` **MIT** (optional Nx Cloud distributed cache, Nx Agents, and self-healing CI are commercial SaaS)
* **Language / Stack:** TypeScript CLI and plugin ecosystem paired with a Rust core daemon for task scheduling, file hashing, and computation caching
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Nx + `nx-mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nrwl/nx` | SPDX `MIT` | release `24.1.1` | stars `29,507` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `nx` CLI (`run`, `run-many`, `affected`, `graph`, `configure-ai-agents`) and `nx-mcp` binary. |
| **TUI** | Partial | Interactive task-runner terminal UI displaying parallel task status and logs. |
| **Desktop GUI** | None | No standalone desktop app; relies on IDE extensions and browser views. |
| **IDE** | Full | Official Nx Console extensions for VS Code and JetBrains IDEs with graph explorer. |
| **Web** | Partial | Interactive local `nx graph` web viewer plus commercial Nx Cloud SaaS dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Minimal mode toggle:** `--no-minimal` turns on extra legacy `nx-mcp` tool definitions beyond the compact default toolset.
* **SSE server mode:** `--sse --port <n>` serves `nx-mcp` over HTTP SSE instead of local `stdio`.
* **Daemon disable switch:** `NX_DAEMON=false` skips the persistent background daemon in constrained CI containers.
* **Cloud opt-out:** `NX_NO_CLOUD=true` disables commercial Nx Cloud calls for offline or air-gapped builds.
* **AI agent setup:** `npx nx configure-ai-agents` writes static convention files and `MCP` wiring for coding agents.

---

## Core Concepts and Technical Mechanisms

Nx (`24.1.1`, `MIT`) is a polyglot monorepo build and task orchestrator pairing a `TypeScript` plugin layer with a `Rust` daemon and the `MIT` `nx-mcp` server.

* **In-memory project graph:** Tracks workspace dependencies and module-boundary lint rules in a daemon for `nx affected` runs.
* **Computation cache:** Hashes inputs, flags, and outputs locally or remotely to skip redundant build, lint, and test tasks.
* **Lean `nx-mcp` minimal mode:** Ships dynamic tools (`nx_docs`, `nx_available_plugins`, graph queries, CI logs) while keeping static rules out of `MCP`.
* **Portable agent skills split:** `npx nx configure-ai-agents` writes static guidance into skill files instead of bloated `MCP` tool schemas.
* **Transport flexibility:** Runs `nx-mcp` over `stdio` by default and adds `--sse --port` HTTP transport for remote clients.
* **Affected graph gating:** Restricts verify queues to packages touched by a Git diff instead of full monorepo rebuilds.
* **`Rust` core acceleration:** Moves filesystem hashing, graph calculation, and daemon IPC off `Node.js` into native `Rust` code.
* **Cloud opt-out switch:** Sets `NX_NO_CLOUD=true` to stop commercial `Nx Cloud` calls inside `AirgapLocal` workspaces.
* **Daemon bypass switch:** Uses `NX_DAEMON=false` inside ephemeral CI containers to prevent stale background processes.
* **Commercial CI boundary:** Reserves distributed execution, remote caches, and self-healing CI loops for paid `Nx Cloud` plans.

```mermaid
flowchart LR
  Agent["srx-agent"] --> Gate["AgentPolicyGate + Cedar Policy"]
  Gate --> MCP["nx-mcp (stdio / minimal mode)"]
  Gate --> CLI["nx affected / nx run-many"]
  MCP --> Daemon["Nx Rust Daemon + Project Graph"]
  CLI --> Daemon
  Daemon --> Cache["Local Cache (Offline) / Optional Nx Cloud"]
```

---

## Release Notes and Feature Evolution

* **`Rust` core + lean `nx-mcp` split:** Moved hashing and graph calculation into `Rust` and trimmed default `nx-mcp` schemas with `--no-minimal`.
* **`24.1.1` (`29,503` stars, pushed `2026-12-19`):** Active `MIT` release supporting `nx affected`, `configure-ai-agents`, and `NX_NO_CLOUD=true`.
* **Sharbh intake status (verified `2026-12-20`):** Out-of-process `CLI` and `stdio` `MCP` **`Interop`**; mirrors lean-MCP design inside `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `NX_NO_CLOUD=true` | Env var | Blocks commercial `Nx Cloud` traffic | Default in `AirgapLocal` |
| `NX_DAEMON=false` | Env var | Skips persistent background daemon | Optional in ephemeral CI |
| `--no-minimal` | `nx-mcp` flag | Restores legacy verbose tool list | Keep minimal default ON |
| `--sse --port <n>` | `nx-mcp` flag | Exposes HTTP SSE transport | Use `stdio` locally |
| `nx reset` | CLI cmd | Clears stale daemon/cache state | Recovery for drift |

---

## Developer Workflow Analysis

1. **Attach existing `Nx` repo:** Hybrid `JS`/`TS` repos call `nx` and `nx-mcp` over `stdio` outside `srxd`.
2. **Default offline:** Set `NX_NO_CLOUD=true` so affected graphs and local caches work with zero cloud egress.
3. **Keep tool schemas lean:** Run `nx-mcp` in minimal mode while placing static conventions inside skill stubs.
4. **Gate optional cloud calls:** Route `Nx Cloud` tokens strictly through Sharbh's host egress proxy and `Cedar` rules.
5. **Run native Cargo direct:** Pure-Rust crates stay on `Cargo` + `sccache` + `cargo-nextest` without `Node.js`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `29,503` GitHub stars, release `24.1.1`, pushed `2026-12-19`, SPDX license `MIT` (`nrwl/nx`).
* **Runtime footprint:** Stacks `Node.js` beside the `Rust` daemon, adding RAM overhead on pure-Rust repos compared with native `Cargo`.
* **Benchmark note:** Sharbh holds no measured task-cache latency comparison between `nx affected` and `Cargo` workspace target caching (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`Node.js` dependency weight:** Plugin execution still depends heavily on `Node.js` and `npx` despite the `Rust` core daemon.
* **SaaS coupling for AI CI:** Self-healing CI, distributed task execution, and managed remote caches require paid `Nx Cloud`.
* **Secondary `Rust` ergonomics:** Pure-Rust `Cargo` workspaces rely on community plugins rather than native scheduling parity.
* **Persistent daemon drift:** Stale caches occasionally require `nx reset` after branch switches or tool upgrades.
* **Remote cache egress risk:** Misconfigured cloud tokens can push build logs externally unless `NX_NO_CLOUD=true` and egress rules apply.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `24.1.1` as of `2026-12-20`; accidental cloud egress and `npm` plugin risk dominate.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Large `MIT` ecosystem (`29,503` stars, `24.1.1`); `Rust` daemon hashing; lean `nx-mcp` minimal mode; clean static-skill split. |
| **Weaknesses** | Heavy `Node.js`/`npx` runtime; paid `Nx Cloud` upsell for AI CI; stale daemon resets; secondary `Rust` ergonomics. |
| **Opportunities** | Reuse lean-`MCP` + static-skill split natively inside `srxd` while supporting `JS`/`TS` repos via `Interop` (`FF-BLD-003`). |
| **Threats** | Misconfigured `Nx Cloud` tokens leaking build artifacts and bloated `MCP` schemas wasting LLM context. |

### Strategic Takeaways

* **SO:** Invoke `nx` and `nx-mcp` out-of-process over `stdio` for existing `JS`/`TS` monorepos (`FF-BLD-003`).
* **WO:** Keep pure-Rust repos on native `Cargo`, `sccache`, and `cargo-nextest` with zero `Node.js` (`ADR-0001`, `ADR-0002`).
* **ST:** Default `NX_NO_CLOUD=true` offline and route optional cloud calls via the host egress proxy and `Cedar` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never bundle `Node.js` plugins inside `srxd` or dump static docs into dynamic `MCP` tool schemas (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Nx` + `nx-mcp` (`MIT` `Interop`) | `Turborepo` (`MIT` `Interop`) | Native `Cargo` + `sccache` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`Nx Cloud` SaaS paid) | `MIT` (`Vercel` SaaS optional) | Built-in / `Apache-2.0` (`$0`) | Zero SaaS lock |
| **Idle Footprint** | `Node.js` + `Rust` daemon | Native `Rust` CLI only | Small `sccache` daemon | Low idle RSS |
| **Offline / Air-Gap** | `NX_NO_CLOUD=true` offline | `--cache=local:` offline | Full offline default | Local-first |
| **Agent `MCP` UX** | Minimal `nx-mcp` + skill split | CLI + `AGENTS.md` docs | `srx-mcp` lean schema | Token-lean |
| **Sharbh Status** | Optional `stdio` `Interop` | Companion `JS`/`TS` `Interop` | Built-in Rust path | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **JS/TS Monorepo Eng** | Run affected-only CI checks. | Cloud upsells + bloated `MCP` lists. | Zero; invoke existing `nx`. | `nx-mcp` minimal `Interop`. |
| **Pure-Rust Engineer** | Keep builds fast with zero Node. | Community plugins lag `Cargo`. | Zero; use `Cargo` + `sccache`. | Zero `Node.js` required. |
| **Security Engineer** | Stop unintended artifact uploads. | Cloud token defaults risk egress. | Low; set `NX_NO_CLOUD=true`. | Host proxy + `Cedar` gate. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `npx` package spoofs `nx-mcp`. | Lockfile / local `node_modules`. | Run pinned workspace binary only. |
| **Tampering** | Poisoned remote cache alters build. | Signed/private cloud cache. | Enforce `NX_NO_CLOUD=true` offline. |
| **Repudiation** | Disputed affected-task skip. | Task hash / graph logs. | Record graph result in envelope. |
| **Information Disclosure** | Build logs upload to `Nx Cloud`. | `NX_NO_CLOUD=true` switch. | Block cloud domains in `AirgapLocal`. |
| **Denial of Service** | Stale daemon stalls or bloats RAM. | `NX_DAEMON=false` / `nx reset`. | Bound daemon RAM in worker env. |
| **Elevation of Privilege** | Malicious plugin runs in `Node.js`. | `srx-sandbox` confinement. | Keep `nx` out-of-process from `srxd`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Accidental `Nx Cloud` egress** | High | Medium | Private log/cache upload | Egress policy block | Set `NX_NO_CLOUD=true` by default. |
| **Stale background daemon drift** | Low | High | Wrong cached task result | Graph mismatch error | Run `nx reset` or `NX_DAEMON=false`. |
| **Bloated `--no-minimal` `MCP` list** | Low | Medium | Wasted LLM prompt tokens | Tool-schema size check | Enforce minimal mode default. |
| **`Node.js` plugin supply-chain bug** | Critical | Low | Workspace code execution | Lockfile audit + sandbox | Run `nx` inside `srx-sandbox`. |
| **Pure-Rust workspace slowdown** | Low | Medium | Extra RAM / Node startup | Build timing check | Route Rust crates to native `Cargo`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Polyglot `JS`/`TS` monorepo platform engineers, enterprise frontend teams, and coding-agent users that run `nx affected` build graphs; engineering leaders fund `Nx Cloud`. |
| **Positioning & Messaging** | Markets `Nx` as a `Rust`-daemon-accelerated monorepo orchestrator paired with token-lean `nx-mcp` queries and portable `npx nx configure-ai-agents` skill files. |
| **Distribution & Acquisition Channels** | Acquires developers via `npm`/`npx`, `nrwl/nx` GitHub (`29,507` stars, `24.1.1`), VS Code and JetBrains `Nx Console` extensions, `nx.dev`, and `stdio` or `--sse` `nx-mcp` wiring. |
| **Pricing, Packaging & Monetization** | Core framework, `Rust` daemon, and `nx-mcp` ship as `MIT` at `$0`; monetization targets paid `Nx Cloud` SaaS for distributed caches, `Nx Agents`, and CI repair (exact enterprise pricing `Undisclosed`). |
| **Sales Motion & Adoption Loop** | Self-serve local `nx affected` and `nx graph` views hook teams first, then CI wait times convert accounts into `Nx Cloud` SaaS; `NX_NO_CLOUD=true` preserves offline builds. |
| **Ecosystem, Partnerships & Moats** | Deep `JS`/`TS` plugin catalogs, `Nx Console` IDE extensions, and the lean `nx-mcp` minimal-mode plus static-skill split anchor monorepo workflow lock-in. |
| **Retention, Expansion & Risks** | Plugin depth sustains retention. Yet `Node.js` RAM weight, stale `nx reset` daemons, secondary `Cargo` support, and accidental `Nx Cloud` egress push pure-Rust teams elsewhere. |

### Sharbh Counter-GTM Playbook

* **Lean `stdio` bridge for `JS`/`TS` repos:** Position `nx` and `nx-mcp` as optional out-of-process `Interop` targets (`FF-BLD-003`) over `stdio` inside `srxd`. Keep `NX_NO_CLOUD=true` active by default in `AirgapLocal`.
* **Zero-lock-in path to native workflows:** Gate optional `Nx Cloud` calls via Sharbh's host egress proxy and `Cedar` rules (`ADR-0004`, `ADR-0005`, `ADR-0007`). Pure-Rust crates run directly on `Cargo`, `sccache`, and `cargo-nextest` (`ADR-0001`, `ADR-0002`).
* **Clear boundary messaging:** Keep `Node.js` plugins and paid `Nx Cloud` outside the `MIT` `srxd` core (`ADR-0006`, `ADR-0008`). Hybrid teams keep `nx-mcp` minimal mode without bloated `--no-minimal` schemas.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `MIT` core and `nx-mcp` server offering accurate affected-only dependency queries for `JS`/`TS` and polyglot monorepos.
* Disciplined separation between compact dynamic `MCP` tools and static portable agent skill files (`configure-ai-agents`).

### How Sharbh Outperforms or Uses It

* **Out-of-process CLI and `MCP` `Interop`:** For `JS`/`TS` or hybrid repos on Nx, Sharbh runs `nx` and `nx-mcp` over `stdio` without pulling `Node.js` into `srxd` (`ADR-0001`, `ADR-0006`, `FF-BLD-003`).
* **Policy-gated cloud egress:** Routes optional `Nx Cloud` calls through Sharbh's credential-injecting egress proxy and `Cedar` rules while preserving offline local cache runs (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Design lesson adopted natively:** Mirrors Nx's lean-`MCP` plus static-skill split inside `srxd` to keep dynamic tool lists compact and token-lean (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `Node.js` or `TypeScript` plugin runtime linked or bundled inside pure-Rust `Cargo` workflows.
* No commercial SaaS dependency for affected-task runs or local verification queues.
* No bloated `MCP` tool schemas carrying static docs that belong in skill stubs.

---

## Primary Sources

* [nrwl/nx GitHub repository](https://github.com/nrwl/nx)
* [Nx official documentation](https://nx.dev/docs)
* [Nx MCP and AI agents guide](https://nx.dev/features/enhance-ai)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
