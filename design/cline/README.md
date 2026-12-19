# Cline

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** Open-source, **Apache-2.0** (core repo, CLI, and `@cline/sdk`)
* **Language / Stack:** TypeScript standalone agent runtime SDK (`@cline/sdk`) driving thin clients for VS Code, JetBrains, CLI, and Kanban
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Cline** (`cline/cline`)

---

## Core Concepts & Technical Mechanisms

Cline began as an in-IDE coding agent extension and evolved into a decoupled TypeScript agent runtime (`@cline/sdk`) serving multiple thin clients (VS Code, JetBrains, CLI, and Kanban surfaces).

* **Decoupled Agent Loop:** Extracting `@cline/sdk` out of the VS Code extension host allows agent sessions to survive IDE window reloads and run identically from headless CLI/CI pipelines.
* **Plan Mode vs. Act Mode:** Separates read-only planning turns from mutating execution turns, with step-level human approval prompts before file edits or terminal commands.
* **Workspace Checkpoints & Rollback:** Captures workspace snapshots during agent runs so users can compare diffs and restore prior states after failed edits.
* **Native MCP Host:** Supports both `stdio` and Streamable HTTP/SSE MCP transports with dynamic tool discovery and an integrated MCP marketplace.
* **Headless CI & Cron:** Exposes structured JSON execution modes and scheduled runs for automated tasks.

### Surfaces and Unofficial / Power-User Variations
* **Acquisition status:** Replit acquired Cline as a multi-surface agent product.
* **CLI (`@cline/cli`):** Offers an interactive terminal mode plus headless `--json` output for CI runs.
* **IDE and orchestration surfaces:** Provides VS Code and JetBrains extensions plus Kanban workflows for task orchestration.

---

## Architectural Trade-offs & Limitations

* **Node.js / TypeScript runtime weight:** Ships a JS/TS runtime instead of a single native Rust binary, increasing baseline RSS and startup latency when multiplied across concurrent agents.
* **Coarse binary mode split:** A two-state Plan/Act toggle conflates autonomy level, OS sandbox isolation, and network egress permission rather than separating them as independent policy axes.
* **Context growth and approval fatigue:** Step-by-step approval loops and uncompacted tool outputs drive latency and token spend upward on long tasks.
* **Host-process trust boundary:** Without kernel-level `Landlock`/microVM confinement or credential-injecting egress proxies, shell tools execute under the developer's ambient OS credentials and filesystem view.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Decoupling the agent loop from IDE UI lifecycles lets sessions survive client restarts and run headlessly in CI.
* Clear Plan-versus-Act separation and intermediate checkpoints make destructive edits inspectable before commit.
* First-class MCP host support (`stdio` + Streamable HTTP/SSE) lowers tool integration friction.

### How Sharbh Outperforms or Uses It
* **Native Rust `srx-agent`:** Replaces `@cline/sdk` with a lazy disposable Rust worker (target `<40 MB` idle RSS) speaking framed UDS RPC to `srxd`, paired with `rmcp` MCP hosting and zero Node.js runtime tax.
* **Three orthogonal control axes compiled to `Cedar`:** Replaces binary Plan/Act with independent **Autonomy Mode** (`Manual` -> `Pair/XP` -> `Supervised Wave` -> `Dark Factory`), **Sandbox Tier** (`Tier 1 microVM` | `Tier 2 OS NS/LSM` | `Tier 3 worktree-only`), and **Egress Tier** (`Airgap-Local` | `LAN/VPN-Mesh` | `Internet-Relay`), blocking unsafe cells such as `Dark Factory × Tier 3` and taint-to-egress paths.
* **Two-phase `HolisticCheckpoint` and circuit breakers:** Replaces ad-hoc workspace snapshots with a WAL manifest binding worktree tree OIDs, session offsets, and DB branches—while keeping `srx-audit.db`, 5 SQLite circuit breakers, and `srx-oracle` probe counts strictly non-rewindable.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding Node.js/TypeScript runtimes per client or agent session.
* Collapsing approval policy, filesystem isolation, and network egress into a single UI mode toggle.
* Allowing dynamic unpinned MCP marketplace installs without `sigstore` verification, single-hop `AgentPolicyGate`, or `Cedar` deny-wins checks.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
