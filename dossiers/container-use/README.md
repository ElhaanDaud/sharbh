# dagger/container-use

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dagger/container-use](https://github.com/dagger/container-use)
* **Access & License:** Open-source, **Apache-2.0** *(archived read-only upstream on December 3, 2026; active container API moved into `dagger/dagger`)*
* **Language / Stack:** Go CLI (`cu`) and `MCP` `stdio` server wrapping `Dagger Engine` containers and `Git` worktrees
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`dagger/container-use`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dagger/container-use` | SPDX `Apache-2.0` | release `v0.4.2` | stars `4,121` | pushed `2026-12-07` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`dagger/container-use` (`v0.4.2`) was an open-source Go CLI and `MCP` server built by Dagger to give concurrent coding agents isolated containers backed by dedicated `Git` worktrees and branches. Upstream archived the repository read-only on December 3, 2026, shifting native agent sandboxing into `dagger/dagger` (`dag.LLM().WithEnv(...)`).

* **`Git` worktree per agent:** Creates an isolated `Git` branch and worktree for each task so parallel coding agents never corrupt one shared working directory.
* **`Dagger` container sandbox:** Runs each agent's builds, dependency installs, and tests inside a disposable `Dagger`/`BuildKit` container to avoid host pollution.
* **Agent-driven provisioning:** Exposes `MCP` `stdio` tools (`container-use stdio`) so the coding agent bootstraps and manages its own isolated environment on demand.
* **Companion CLI (`cu`):** Lists active agent environments, streams command histories and logs, and opens interactive shells inside running task containers.
* **Human intervention loop:** Lets developers drop straight into an agent's container shell to debug failing builds or inspect artifacts before resuming the agent.
* **Standard `Git` review flow:** Leaves verified edits on standard `Git` branches that humans merge normally or discard instantly on failure.
* **Broad client setup helpers:** Shipped install/config guides for roughly 20 coding agents including `Claude Code`, `Cursor`, `Zed`, `Goose`, `Copilot`, and `Gemini CLI`.
* **State visibility logs:** Captured command transcripts per environment to audit what packages or scripts ran inside the container.
* **Archived release boundary:** Final release stopped around `v0.4.2` with zero ongoing security patches, dependency bumps, or compatibility updates.
* **Upstream successor path:** Environment isolation concepts moved directly into `dagger/dagger` APIs rather than a standalone `container-use` wrapper.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `cu` CLI (`stdio`, `list`, `log`, `checkout`, `terminal`, `merge`, `delete`) in archived `v0.4.2`. |
| TUI | None | Terminal text tables and log streaming only; no interactive multiplexer TUI. |
| Desktop GUI | None | No desktop GUI application. |
| IDE | Partial | Integrates indirectly through `MCP` configs in `Cursor`, `Zed`, `VS Code`, and similar hosts. |
| Web | None | No built-in web dashboard. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Entrypoint command:** Agents launch the server via `container-use stdio` in their `MCP` client configuration; `cu` provides human inspection commands against the same local state.
* **Engine dependency:** Requires a running Docker-compatible runtime and `Dagger Engine` (`BuildKit`) daemon on macOS or Linux hosts.
* **Archived repo notice:** Issues and pull requests are frozen; community alternatives include `worktree-mcp` and managed sandbox providers (`E2B`, `Modal`).
* **Migration target:** Teams already standardized on Dagger should move directly to `dagger/dagger` (`dag.LLM().WithEnv(...)`) instead of pinning archived `v0.4.2`.

---

## Architecture

```mermaid
flowchart LR
  Agent["Coding Agent (Claude Code / Cursor / Zed)"] --> MCP["container-use stdio (Go MCP Server)"]
  CLI["Human CLI (cu)"] --> MCP
  MCP --> WT["Dedicated Git Worktree and Branch"]
  MCP --> Dag["Dagger Engine / BuildKit Container"]
  WT --> Dag
  Dag --> Logs["Command Logs and Diff Review"]
```

* Pairing one `Git` worktree with one ephemeral container isolated parallel agents effectively, though the extra Go wrapper and Docker VM layer proved heavy for routine local edits.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `4,121` GitHub stars, final release `v0.4.2`, pushed `2026-12-07`, status `ARCHIVED`, license `Apache-2.0`.
* **Operational overhead:** Wrapping every local coding task in a `BuildKit`/Docker VM adds container startup latency and memory footprint on developer laptops compared to native OS sandboxes and CoW worktrees.
* **Benchmark note:** Sharbh contains no local startup-time benchmark comparing archived `container-use` against `srx-vcs` APFS/`FICLONE` worktrees.

---

## Architectural Trade-offs, Security & User Pain Points

* **Archived read-only status:** No further upstream CVE fixes, `MCP` SDK updates, or `Git` compatibility patches arrive after December 3, 2026.
* **Mandatory Docker/VM overhead:** Requiring Docker and `Dagger Engine` for every routine agent edit adds heavy disk, RAM, and cold-start cost on macOS and Linux laptops.
* **Extra Go wrapper process:** Duplicates worktree creation, logging, and lifecycle state that belongs natively inside the ADE's VCS and kernel layers.
* **Host-engine trust boundary:** Misconfigured `Dagger` mounts or shared caches can expose host credentials or leak artifacts across concurrent task containers.
* **No unified policy or holdout verification:** Lacks built-in `Cedar` tool authorization, `TrustRank` taint tracking, or blind holdout verification (`srx-oracle`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Validated a clean two-part concurrency pattern: binding each coding agent to its own `Git` branch/worktree plus an isolated execution environment behind `MCP`.
* Made concurrent agent runs auditable with per-environment command logs and instant discard semantics.
* Offered simple integration across roughly 20 popular coding agent clients.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Archived upstream on December 3, 2026, making it unsuitable as a maintained dependency or recommended runtime.
* **Zero bundling or linkage:** Excluded from Sharbh's Cargo graph, release archives, and default workflows. Teams needing container-based CI DAGs can pair with active `dagger/dagger` (`Interop`).
* **Native pure-Rust replacement:** Implements per-agent CoW worktrees inside `srx-vcs` (APFS `clonefile` and Linux `FICLONE`) and OS-level isolation inside `srx-kernel` (`Landlock`, `seccomp`, Seatbelt, microVMs) with zero Docker or Go wrapper required.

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
