# dagger/container-use

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dagger/container-use](https://github.com/dagger/container-use)
* **Access & License:** Open-source, **Apache-2.0** *(archived read-only upstream on December 3, 2026; active container API moved into `dagger/dagger`)*
* **Language / Stack:** Go CLI (`cu`) and `MCP` `stdio` server wrapping `Dagger Engine` containers and `Git` worktrees
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`dagger/container-use`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dagger/container-use` | SPDX `Apache-2.0` | release `v0.4.2` | stars `4,122` | pushed `2026-12-07` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Deprecated | Archived `cu` CLI (`stdio`, `list`, `log`, `checkout`, `terminal`, `merge`, `delete`) in `v0.4.2`. |
| **TUI** | None | Terminal text tables and log streaming only; no interactive multiplexer TUI. |
| **Desktop GUI** | None | No desktop GUI application. |
| **IDE** | Partial | Integrates indirectly through `MCP` configs in `Cursor`, `Zed`, `VS Code`, and similar hosts. |
| **Web** | None | No built-in web dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Entrypoint command:** Agents launch the server via `container-use stdio` in their `MCP` client configuration; `cu` provides human inspection commands against the same local state.
* **Engine dependency:** Requires a running Docker-compatible runtime and `Dagger Engine` (`BuildKit`) daemon on macOS or Linux hosts.
* **Archived repo notice:** Issues and pull requests are frozen; community alternatives include `worktree-mcp` and managed sandbox providers (`E2B`, `Modal`).
* **Migration target:** Teams already standardized on Dagger should move directly to `dagger/dagger` (`dag.LLM().WithEnv(...)`) instead of pinning archived `v0.4.2`.

---

## Core Concepts & Technical Mechanisms

`dagger/container-use` (`v0.4.2`) was an open-source `Go` CLI and `MCP` server built by Dagger to give concurrent coding agents isolated containers backed by dedicated `Git` worktrees and branches. Upstream archived the repository read-only on December 3, 2026, shifting native agent sandboxing into `dagger/dagger` (`dag.LLM().WithEnv(...)`).

* **`Git` worktree per agent:** Creates an isolated `Git` branch and worktree for each task so parallel coding agents never corrupt one shared working directory.
* **`Dagger` container sandbox:** Runs each agent's builds, dependency installs, and tests inside a disposable `Dagger`/`BuildKit` container to avoid host pollution.
* **Agent-driven provisioning:** Exposes `MCP` `stdio` tools (`container-use stdio`) so the coding agent bootstraps and manages its own isolated environment on demand.
* **Companion CLI (`cu`):** Provides `list`, `log`, `checkout`, `terminal`, `merge`, and `delete` commands to inspect active task containers.
* **Human intervention loop:** Lets developers drop straight into an agent's container shell to debug failing builds or inspect artifacts before resuming the agent.
* **Standard `Git` review flow:** Leaves verified edits on standard `Git` branches that humans merge normally or discard instantly on failure.
* **Broad client setup helpers:** Shipped install/config guides for roughly `20` coding agents including `Claude Code`, `Cursor`, `Zed`, `Goose`, `Copilot`, and `Gemini CLI`.
* **State visibility logs:** Captured command transcripts per environment to audit what packages or scripts ran inside the container.
* **Archived release boundary:** Final release stopped at `v0.4.2` (`2026-12-07`, `ARCHIVED`) with zero ongoing security patches, dependency bumps, or compatibility updates.
* **Upstream successor path:** Environment isolation concepts moved directly into `dagger/dagger` APIs (`dag.LLM().WithEnv(...)`) rather than a standalone `container-use` wrapper.

```mermaid
flowchart LR
  Agent["Coding Agent (Claude Code / Cursor / Zed)"] --> MCP["container-use stdio (Go MCP Server)"]
  CLI["Human CLI (cu)"] --> MCP
  MCP --> WT["Dedicated Git Worktree and Branch"]
  MCP --> Dag["Dagger Engine / BuildKit Container"]
  WT --> Dag
  Dag --> Logs["Command Logs and Diff Review"]
```

---

## Release Notes and Feature Evolution

* **`v0.4.2` (`4,121` stars, pushed `2026-12-07`):** Final release shipping `container-use stdio`, `cu` CLI, `Dagger`/`BuildKit` isolation, and setup guides for ~20 agents.
* **December 3, 2026 archival:** Repository archived read-only; container-based agent sandboxing folded directly into `dagger/dagger` (`dag.LLM().WithEnv(...)`).
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` due to archival status and redundant `Docker`/`Go` overhead.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `container-use stdio` | `MCP` server | Agent-driven container/worktree tools | Native `srx-vcs` + `srx-sandbox` |
| `cu list` / `cu log` | Inspection | Active env list & command transcripts | `srx-ui` + `srx-audit.db` |
| `cu checkout` / `cu terminal` | Debug | Drop into isolated env shell | `srx-pty` attached to CoW worktree |
| `cu merge` / `cu delete` | Lifecycle | Merge or discard task branch | `Refinery` merge queue + cleanup |
| `Dagger Engine` (`BuildKit`) | Runtime | Requires `Docker`-compatible daemon | Native OS sandbox (`Landlock`/`Seatbelt`) |

---

## Developer Workflow Analysis

1. **Provision:** Agent calls `container-use stdio` to spin up a dedicated `Git` worktree paired with a `Dagger`/`BuildKit` container.
2. **Inspect:** Human uses `cu list`, `cu log`, or `cu terminal` to debug failing builds inside the container.
3. **Merge or discard:** Human runs `cu merge` or `cu delete` to land or drop the task branch.
4. **Sharbh approach:** Creates APFS `clonefile` / Linux `FICLONE` CoW worktrees (`srx-vcs`) with native OS isolation (`Landlock`, `seccomp`, `Seatbelt`, microVMs) inside `srx-kernel`—zero `Docker` or `Go` wrapper required.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `4,121` GitHub stars, final release `v0.4.2`, pushed `2026-12-07`, status `ARCHIVED`, license `Apache-2.0`.
* **Operational overhead:** Wrapping every local coding task in a `BuildKit`/Docker VM adds container startup latency and memory footprint on developer laptops compared to native OS sandboxes and CoW worktrees.
* **Benchmark note:** Sharbh contains no local startup-time benchmark comparing archived `container-use` against `srx-vcs` APFS/`FICLONE` worktrees (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Archived read-only status:** No further upstream CVE fixes, `MCP` SDK updates, or `Git` compatibility patches arrive after December 3, 2026.
* **Mandatory `Docker`/VM overhead (pain point):** Requiring `Docker` and `Dagger Engine` for every routine agent edit adds heavy disk, RAM, and cold-start cost on macOS and Linux laptops.
* **Extra `Go` wrapper process (pain point):** Duplicates worktree creation, logging, and lifecycle state that belongs natively inside the ADE's VCS and kernel layers.
* **Host-engine trust boundary:** Misconfigured `Dagger` mounts or shared caches can expose host credentials or leak artifacts across concurrent task containers.
* **No unified policy or holdout verification:** Lacks built-in `Cedar` tool authorization, `TrustRank` taint tracking, or blind holdout verification (`srx-oracle`).
* **CVEs and advisories:** Frozen read-only since December 2026; zero future upstream patches for `Go`/`MCP` dependencies.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Validated worktree-plus-sandbox isolation per agent (`4,121` stars, `v0.4.2`); clean `cu` inspection UX; broad ~20-agent `MCP` compatibility. |
| **Weaknesses** | Archived read-only (`2026-12-03`); mandatory `Docker`/`BuildKit` VM overhead for local edits; extra `Go` wrapper process; no `Cedar` or `srx-oracle`. |
| **Opportunities** | Delivering instant native CoW worktrees (`clonefile`/`FICLONE`) + OS sandboxes (`Landlock`/`Seatbelt`/microVM) in `srx-vcs` + `srx-kernel` with zero Docker tax. |
| **Threats** | Unpatched `Go`/`MCP` CVEs on archived `v0.4.2` and host-cache/credential leakage via misconfigured container mounts. |

### Strategic Takeaways

* **SO:** Pair instant APFS/`FICLONE` CoW worktrees (`srx-vcs`) with OS-native isolation (`srx-kernel` / `srx-sandbox`) for zero-Docker local tasks (`FF-VCS-002`).
* **WO:** Route container-based CI DAG needs strictly to maintained `dagger/dagger` (`Interop`).
* **ST:** Exclude archived `dagger/container-use` strictly from Sharbh's Cargo graph and defaults (`ADR-0001`, `ADR-0006`).
* **WT:** Back isolated task execution with `Cedar` authorization, `TrustRank` taint tracking, and blind `srx-oracle` checks.

---

## Competitive Positioning and TCO

| Dimension | `container-use` (Archived) | `dagger/dagger` (`Interop`) | `Sharbh` (`srx-vcs` + `srx-sandbox`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (archived) | Active OSS (`Interop`) | `MIT` core (`$0`) | Pure Rust |
| **Idle Footprint** | `Docker` + `BuildKit` + `Go` | `Dagger Engine` VM | `<50 MB` local `srxd` | Zero VM tax |
| **Offline / Air-Gap** | Cached images only | Cached images | Full `AirgapLocal` default | Instant local |
| **Worktree Cold Start** | Container VM boot | Container boot | APFS `clonefile` / `FICLONE` | Sub-second |
| **Sharbh Status** | **Disqualified** (archived) | Optional `Interop` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Parallel Agent Dev** | Isolate concurrent edits cleanly. | Heavy `Docker` VM + archived CLI. | Low; keep standard `Git` branches. | Native `srx-vcs` CoW worktrees. |
| **Laptop Engineer** | Run sandboxed tests fast offline. | `BuildKit` burns RAM/disk/battery. | Zero; native OS sandboxing. | `Landlock`/`Seatbelt` + `srxd`. |
| **CI Pipeline Eng** | Build reproducible container DAGs. | `container-use` archived Dec 2026. | Low moving to `dagger/dagger`. | Optional `dagger/dagger` `Interop`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue container cache poisons sibling task. | Separate task worktrees. | Strict per-job isolated cache roots. |
| **Tampering** | Misconfigured bind mount edits host files. | Disposable container FS. | Fail-closed `srx-sandbox` path rules. |
| **Repudiation** | Disputed script run inside task container. | Per-env command logs. | Signed `srx-audit.db` + `ChangeId`. |
| **Information Disclosure** | Host creds leak into container env/mounts. | Manual config hygiene. | Host credential-injecting egress proxy. |
| **Denial of Service** | Parallel `BuildKit` VMs exhaust laptop disk. | Manual `cu delete`. | CoW worktrees + Broker lease caps. |
| **Elevation of Privilege** | Unpatched CVE in archived `Go` `MCP` server. | Read-only archive notice. | Exclude archived `v0.4.2` completely. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unpatched CVE in archived `v0.4.2`** | Critical | High | Host/container breach | Advisory scan | Migrate to `srx-vcs` or `dagger/dagger`. |
| **Host credential leak via shared mount** | Critical | Medium | Compromised API keys | Mount audit | Egress proxy + strict path confinement. |
| **Laptop RAM/disk exhaustion from VMs** | Medium | High | Slow or failed local builds | Disk/RSS alert | Native CoW worktrees + OS sandbox. |
| **Orphaned task branches/containers** | Low | High | Cluttered disk state | `cu list` | Automated `Refinery` lifecycle cleanup. |
| **Slow cold start per agent subtask** | Medium | High | Laggy parallel fan-out | Timing log | Sub-second `clonefile` / `FICLONE`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Early multi-agent adopters running `Claude Code`, `Cursor`, `Zed`, or `Goose` who needed isolated containers and `Git` worktrees per task. |
| **Positioning & Messaging** | Positioned `container-use` (`v0.4.2`, `4,122` stars) as an instant `MCP` `stdio` sandbox (`cu` CLI) pairing `Dagger Engine` containers with dedicated branches. |
| **Distribution & Acquisition Channels** | Distributed via `dagger/container-use` (`Apache-2.0`) and setup guides for roughly `20` coding agents until read-only archival on December 3, 2026. |
| **Pricing, Packaging & Monetization** | Shipped free under `Apache-2.0` (`$0`) as an open-source adoption funnel into the `dagger/dagger` ecosystem (`Undisclosed` downstream cloud revenue). |
| **Sales Motion & Adoption Loop** | Self-serve `container-use stdio` registration in `.mcp.json` pulled developers into `Dagger`/`BuildKit` workflows before upstream folded features into `dagger/dagger`. |
| **Ecosystem, Partnerships & Moats** | Built early multi-agent goodwill across ~20 clients, yet lost standalone moat once `dagger/dagger` (`dag.LLM().WithEnv()`) absorbed the pattern. |
| **Retention, Expansion & Risks** | Frozen at `v0.4.2` (`ARCHIVED`): users face unpatched `Go`/`MCP` vulnerabilities, heavy `Docker`/`BuildKit` laptop overhead, and zero future maintenance. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Lead with eliminating unpatched CVE exposure and `Docker`/`BuildKit` laptop tax from the archived `v0.4.2` repository (`2026-12-03` read-only freeze).
* **Migration to `MIT` Sharbh crates:** Replace `container-use stdio` and `cu` with zero-Docker APFS `clonefile` / Linux `FICLONE` CoW worktrees in `srx-vcs` (`FF-VCS-002`), `srx-pty`, `Refinery`, and native `srx-sandbox` (`ADR-0001`–`ADR-0008`), routing CI container DAGs to maintained `dagger/dagger` (`Interop`).
* **Auditability & governance messaging:** Never build agent concurrency on an archived Go `MCP` wrapper when `MIT` pure-Rust `srx-kernel` tracks every task in `srx-audit.db` under `Cedar` and blind `srx-oracle` gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Validated a clean two-part concurrency pattern: binding each coding agent to its own `Git` branch/worktree plus an isolated execution environment behind `MCP`.
* Made concurrent agent runs auditable with per-environment command logs and instant discard semantics.
* Offered simple integration across roughly 20 popular coding agent clients.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Archived upstream on December 3, 2026, making it unsuitable as a maintained dependency or recommended runtime (`ADR-0001`, `ADR-0006`).
* **Zero bundling or linkage:** Excluded from Sharbh's Cargo graph, release archives, and default workflows. Teams needing container-based CI DAGs can pair with active `dagger/dagger` (`Interop`) (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).
* **Native pure-Rust replacement:** Implements per-agent CoW worktrees inside `srx-vcs` (APFS `clonefile` and Linux `FICLONE`) and OS-level isolation inside `srx-kernel` (`Landlock`, `seccomp`, Seatbelt, microVMs) with zero Docker or Go wrapper required (`ADR-0002`, `ADR-0004`, `FF-VCS-002`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No archived, unpatched upstream dependencies with growing CVE and compatibility rot.
* No mandatory Docker/`BuildKit` VM overhead for everyday local edits.
* No separate Go MCP wrapper duplicating native `srx-vcs` worktree state.

---

## Primary Sources

* [dagger/container-use archived GitHub repository](https://github.com/dagger/container-use)
* [Container Use official documentation](https://container-use.com/)
* [dagger/dagger active successor repository](https://github.com/dagger/dagger)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
