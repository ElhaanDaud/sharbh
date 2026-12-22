# AiderDesk

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [magiksoft/aider-desk](https://github.com/magiksoft/aider-desk) (formerly `hotovo/aider-desk`)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** TypeScript (Electron desktop app), Node.js, Git worktrees, MCP client, Python Aider runtime bridge
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `magiksoft/aider-desk` | SPDX `Apache-2.0` | release `v0.97.0` | stars `1,501` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Adds CLI flags such as `--background` and `--project-dir` for task dispatch. |
| **TUI** | None | Desktop GUI wrapping terminal Aider sessions. |
| **Desktop GUI** | Native (Electron) | Cross-platform desktop app with collapsible project tab groups. |
| **IDE** | Companion | Embedded diff and file review panel; pairs alongside external editors. |
| **Web** | None | Local desktop workspace. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **CLI background flags:** `--background` and `--project-dir` launch tasks across projects without focusing the desktop window.
* **Worktree symlink sharing:** Configures path symlinks (`node_modules`, `vendor`) to map shared dependency trees into isolated worktrees.

---

## Core Concepts and Technical Mechanisms

* **Project and `Task` hierarchy:** Splits repositories into Projects and isolated Tasks executed on separate Git worktrees.
* **Updated Files inline review:** Centralizes changed files with `Side-by-Side`, `Unified`, and `Compact` diff views; clicking lines queues batch change requests.
* **MCP server and `Skills` discovery:** Connects `MCP` servers with OAuth flows, manifest verification, and automatic reusable `Skills` discovery.
* **Memory API and Extensions API:** Exposes cross-task memory persistence plus custom extension UI cards directly inside Settings.
* **Real-time tool streaming:** Migrated to AI SDK v7 for streaming bash output and tool-call execution live.
* **Broad provider catalog:** Native support for OpenAI, Anthropic, Mistral, LiteLLM, Synthetic, and OpenCode ZEN without manual OpenAI-compatible shims.
* **Background CLI flags:** Accepts `--background` and `--project-dir` to dispatch project tasks without stealing desktop window focus.
* **Worktree symlink config:** Maps shared `node_modules` and `vendor` paths into parallel Git worktrees, trading isolation for disk savings.
* **Layered MCP files:** Reads global `~/.aider-desk/mcp-servers.json` and repo-scoped `<projectDir>/.aider-desk/mcp-servers.json` overrides.
* **CoW and trust upgrade:** Sharbh replaces Electron/Node/Python bloat, mutable symlinks, and auto-loaded repo MCPs with `srxd`, `srx-vcs` CoW clones, and `srx-policy`.

```mermaid
flowchart LR
    Gui["AiderDesk (Electron + TS)"] --> Proj["Projects and Tasks"]
    Proj --> Wt["Git Worktrees (symlinked node_modules)"]
    Proj --> Mem["Memory API + Extensions"]
    Proj --> Mcp["MCP Servers + Skills (OAuth)"]
    Wt --> Bridge["Python Aider Bridge + AI SDK v7"]
    Bridge --> Diff["Updated Files (Side-by-Side / Unified / Compact)"]
```

---

## Release Notes and Feature Evolution

* **`v1.0.420-beta.185` (`2025-10-21`):** Historical beta tag on formerly named `hotovo/aider-desk` (now `magiksoft/aider-desk`, latest tag `v0.97.0` pushed `2026-12-21`). Key milestones across `2025` beta discussions include AI SDK v7 streaming upgrade, background Python dependency initialization for faster startup, `Updated Files` batch line-comment requests, MCP Skills discovery with OAuth, worktree dependency symlinking, and direct provider support (Mistral, LiteLLM, OpenCode ZEN).

---

## Application Settings, Keybindings, and Configuration Schema

* **Global MCP config:** `~/.aider-desk/mcp-servers.json` defines user-wide MCP servers.
* **Project MCP config:** `<projectDir>/.aider-desk/mcp-servers.json` applies repository-scoped overrides suitable for Git tracking.
* **Worktree settings:** Configures shared symlinks (`node_modules`, `vendor`) per project.
* **Network and proxy settings:** Configures HTTP/HTTPS proxy routing for enterprise environments.
* **Voice and provider settings:** Selects audio inputs, STT models, LLM providers, and per-extension settings cards.

---

## Developer Workflow Analysis

1. **Fast startup:** App launches desktop UI immediately while initializing Python Aider dependencies in the background.
2. **Task creation:** Developer creates a Task inside a Project tab group; AiderDesk creates a Git worktree and symlinks `node_modules`.
3. **Live execution:** Developer watches real-time bash and tool-call streams while MCP servers supply project `Skills`.
4. **Batch diff review:** Developer opens `Updated Files`, switches between `Side-by-Side`, `Unified`, or `Compact`, clicks lines to request edits, and submits batch feedback.
5. **Cross-task recall:** Agent queries persistent Memory API across tasks.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Electron + Node.js + Python subprocess stack incurs high baseline RAM compared to pure Rust).
* **GitHub traction:** `1,501` stars on `magiksoft/aider-desk` (`Apache-2.0`, formerly `hotovo/aider-desk`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Symlinks shared `node_modules` / `vendor` across worktrees and loads project-scoped `.aider-desk/mcp-servers.json`; OS kernel confinement for Aider Python subprocesses is not enforced by default.
* **CVEs and advisories:** No AiderDesk-specific CVEs disclosed as of `2026-12-20`.
* **User pain points:** Heavy Electron + Python runtime stack; tagged releases paused since `2025-10-21` beta; symlinked dependencies allow one task to mutate another task's `node_modules`.

---

## Architectural Trade-offs and Limitations

* **Three-runtime footprint:** Electron + Node.js + Python increases install size, memory usage, and startup fragility.
* **Shared mutable symlinks:** Symlinking `node_modules` breaks strict isolation if an agent runs package installs.
* **Project MCP trust risk:** Loading `<projectDir>/.aider-desk/mcp-servers.json` requires explicit fail-closed trust gating.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-source `Apache-2.0` (`1,502` stars, `v1.0.420-beta.185`), `Updated Files` batch line-comment diffs (`Side-by-Side`, `Unified`, `Compact`), AI SDK v7 streaming, dual MCP files, and OAuth `Skills` discovery. |
| **Weaknesses** | Three-runtime footprint (Electron + Node.js + Python), paused tagged releases since `2025-10-21` beta, mutable symlinked `node_modules`/`vendor`, and no default OS kernel confinement. |
| **Opportunities** | Clean-room adopt `Updated Files` batch line-comment review ergonomics inside pure-Rust `srx-ui` backed by APFS/Btrfs/ReFS CoW clones (`srx-vcs`, `FF-009`). |
| **Threats** | Auto-loading repo-scoped `.aider-desk/mcp-servers.json` risks untrusted tool execution; symlinked mutable dependencies let one agent corrupt peer tasks. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`AiderDesk` (`v1.0.420-beta.185`)** | `Apache-2.0` (`$0` OSS) | Electron desktop wrapper around Python Aider with batch diff comments. | Three-runtime RAM bloat and stale beta release cadence (`2025-10-21`). |
| **`Sharbh srxd` + `srx-ui`** | `MIT` (`$0` core software) | Single `<50 MB` Rust stack, CoW worktrees (`FF-009`), and fail-closed MCP trust (`ADR-0007`). | Native pure-Rust architecture replaces Python Aider bridge. |
| **`Aider` CLI** | Permissive OSS (`$0` CLI) | Lightweight terminal workflow without Electron shell. | Lacks visual `Side-by-Side` batch diff UI and project tab groups. |

* **Operational TCO:** Software is free (`Apache-2.0`); local hardware overhead spans Electron + Node.js + Python subprocesses (`Unmeasured` exact idle RSS inside Sharbh's harness).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Desktop Diff Reviewer Persona:** Inspects `Updated Files` across `Side-by-Side`, `Unified`, and `Compact` views and submits batched line comments.
* **Multi-Project Developer:** Dispatches background tasks via `--background --project-dir` across collapsible project tab groups.
* **Security-Conscious Team:** Replaces writable `node_modules` symlinks and repo MCP auto-trust with CoW worktrees and cryptographic trust gates.
* **Switching costs:** Low for Git worktree habits and MCP JSON concepts; moderate when migrating custom Extensions API cards and Memory API entries.

---

## STRIDE Threat Model

| Threat | Mechanism in `AiderDesk` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Repo-committed `.aider-desk/mcp-servers.json` points to an attacker-controlled MCP server. | Require cryptographic trust approval before starting repo MCP configs (`ADR-0007`). |
| **Tampering** | One task runs package installs inside symlinked `node_modules` and mutates sibling worktrees. | Use APFS/Btrfs/ReFS Copy-on-Write clones (`srx-vcs`, `FF-009`) instead of mutable symlinks. |
| **Repudiation** | Cross-task Memory API entries and unrecorded beta actions lack audit receipts. | Bind agent mutations and approvals to `ChangeId` provenance inside `srx-audit.db`. |
| **Information Disclosure** | Unconfined Python Aider subprocess reads host secrets outside the project tree. | Confine workers inside OS sandboxes (`srx-sandbox`) with zero-secret env defaults. |
| **Denial of Service** | Electron + Node.js + Python subprocess trees consume high baseline RAM and stall startup. | Replace three runtimes with one pure-Rust `srxd` + `srx-ui` stack (`<50 MB` idle). |
| **Elevation of Privilege** | Auto-loaded project MCP server executes arbitrary commands on project open. | Keep `srx-sandbox` + `srx-policy` fail-closed on untrusted repository configs. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Cross-task corruption of symlinked `node_modules`** | High | Medium | Unexpected test/build breakage | Isolate parallel tasks with Copy-on-Write clones (`srx-vcs`, `FF-009`). |
| **Untrusted `.aider-desk/mcp-servers.json` runs** | High | Medium | Trust-gate audit failure | Block repo MCP startup until explicit cryptographic user approval (`ADR-0007`). |
| **Stale `2025-10-21` beta misses security fixes** | Medium | High | Release-age audit | Replace with actively maintained pure-Rust `srxd` + `srx-ui`. |
| **Slow cold start from Python dependency init** | Medium | High | Startup timer | Eliminate Python runtime bridge inside pure-Rust `srx-agent`. |
| **Three-runtime memory bloat on 16 GB laptops** | Medium | Medium | OS RSS inspection | Consolidate desktop shell and agent kernel under `ADR-0001` / `ADR-0002`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and Aider users who prefer a visual Electron desktop workspace with project tabs and line-level diff comments over raw CLI loops. |
| **Positioning & Messaging** | Positions a cross-platform desktop control plane around Python Aider with `Updated Files` diffs (`Side-by-Side`, `Unified`, `Compact`), AI SDK v7 streams, and MCP Skills. |
| **Distribution & Acquisition Channels** | Distributes through GitHub releases (`magiksoft/aider-desk`, formerly `hotovo/aider-desk`, `1,501` stars, `v0.97.0`, pushed `2026-12-21`) and Aider community threads. |
| **Pricing, Packaging & Monetization** | Ships `$0` OSS under `Apache-2.0`; users connect BYOK providers (`OpenAI`, `Anthropic`, `Mistral`, `LiteLLM`, `Synthetic`, `OpenCode ZEN`). |
| **Sales Motion & Adoption Loop** | Self-serve desktop install: open project tab groups, spawn tasks via worktrees or `--background --project-dir`, wire MCPs, and queue batch diff edits. |
| **Ecosystem, Partnerships & Moats** | Bridges Python Aider, global/repo `mcp-servers.json` files with OAuth `Skills` discovery, Memory API, Extensions API cards, and symlinked dependency trees. |
| **Retention, Expansion & Risks** | Three-runtime footprint (Electron + Node.js + Python), cross-task corruption via writable `node_modules` symlinks, auto-trusted repo MCP configs, and no OS kernel sandbox. |

### Sharbh Counter-GTM Playbook

* Trigger migration when desktop Aider users hit 16 GB laptop RAM exhaustion, slow Python warmup, or package corruption across symlinked `node_modules` worktrees.
* Replace Electron, Node, and Python bridges with `<50 MB` `srxd` + `srx-ui`, `APFS`/`Btrfs`/`ReFS` CoW worktrees (`srx-vcs`, `FF-009`), and `srx-audit.db` `ChangeId` provenance (`ADR-0001`, `ADR-0002`).
* Counter `AiderDesk`'s auto-loaded `.aider-desk/mcp-servers.json` exposure with fail-closed `srx-sandbox` and cryptographic `srx-policy` approval before any repo MCP starts (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes AiderDesk Effective Today

* Clean `Updated Files` batch line-comment workflow (`Side-by-Side`, `Unified`, `Compact`).
* Dual global/project MCP files plus extension configuration cards and background dependency warmup.

### How Sharbh Outperforms or Uses It

* **Single pure-Rust binary (`srxd` + `srx-ui`):** Replaces Electron + Node + Python with one native `Rust` stack under `<50 MB` idle RSS (`ADR-0001`, `ADR-0002`).
* **CoW worktrees instead of mutable symlinks (`srx-vcs`):** Replaces writable `node_modules` symlinks with APFS/Btrfs/ReFS Copy-on-Write clones (`FF-009`).
* **Fail-closed project MCP trust (`srx-sandbox` + `srx-policy`):** Never auto-starts repo-defined MCP servers before cryptographic trust approval (`ADR-0007`). Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Multi-runtime Electron + Node + Python desktop bloat.
* Mutable symlinked dependency trees shared across parallel agent tasks.
* Auto-trusting repository-committed MCP server configurations.

---

## Primary Sources

* [magiksoft/aider-desk Repository](https://github.com/magiksoft/aider-desk)
* [magiksoft/aider-desk Releases](https://github.com/magiksoft/aider-desk/releases)
* [Hotovo AiderDesk Overview](https://hotovo.com)

---

## Cross-References

* [Aider Dossier](../aider/README.md)
* [GitKraken Kepler Dossier](../gitkraken-kepler/README.md)
* [Conductor Dossier](../conductor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
