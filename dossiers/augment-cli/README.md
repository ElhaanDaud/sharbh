# Augment CLI (`@augmentcode/auggie`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Augment Code](https://www.augmentcode.com) | [Auggie Docs](https://docs.augmentcode.com/cli/overview) | [augmentcode/auggie](https://github.com/augmentcode/auggie)
* **Access & License:** **Proprietary** commercial SaaS and token-based license (`SEE LICENSE IN LICENSE.md` on npm)
* **Language / Stack:** **TypeScript / Node.js** (`@augmentcode/auggie` CLI and `@augmentcode/auggie-sdk`), native **ACP**, and proprietary Context Engine MCP export
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Augment CLI**
<!-- srx:research:start -->
* **Verified Snapshot:** source `augmentcode.com` (`@augmentcode/auggie` CLI + SDK + Context Engine MCP + ACP) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `@augmentcode/auggie` runs interactive shell sessions, headless CI/CD pipelines, `--mcp`, and native ACP mode. |
| **TUI** | Full | Interactive terminal interface with Ask Mode, prompt queuing, and custom slash commands. |
| **Desktop GUI** | Indirect | Accessed through VS Code, JetBrains, Zed, and Neovim ACP/extension integrations. |
| **IDE** | Full | First-party VS Code and JetBrains extensions plus ACP compatibility (`Zed`, `Neovim`). |
| **Web** | Partial | Cloud dashboard manages indexing, team billing, and GitHub App repository sync. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Context Engine over MCP (`auggie --mcp`):** Exports Augment's proprietary relationship-graph retrieval engine (code, dependencies, commit history, multi-repo links) directly to external MCP agents.
* **Native ACP session support:** Both `@augmentcode/auggie` CLI and `@augmentcode/auggie-sdk` speak ACP natively for decoupled IDE attachment.
* **Parallel Markdown subagents:** Loads built-in `explore`/`plan` plus custom `.augment/agents/` definitions alongside folder-trust gating and prompt queuing.
* **Scale claim:** Public product materials cite indexing up to `500k` files with sub-`100 ms` retrieval latency.

---

## Core Concepts and Technical Mechanisms

* **Decoupled Context Engine:** Separates multi-repo semantic/dependency indexing cleanly behind an MCP server so developers pair Augment retrieval with alternate coding harnesses.
* **Dual interactive/scriptable Unix ergonomics:** Runs identically as an interactive terminal assistant or headless CI/GitHub Actions utility.
* **ACP-native protocol alignment:** Integrates smoothly into Zed, Neovim, VS Code, and JetBrains without bespoke IDE adapters.

```mermaid
flowchart LR
    Editor["ACP Client / Sharbh (Interop)"] --> Gate["srx-sandbox + AgentPolicyGate"]
    Gate --> Cli["auggie CLI / SDK (Node.js, Proprietary)"]
    Cli --> Ctx["Context Engine MCP (auggie --mcp)"]
    Ctx --> Idx["Cloud / Local Multi-Repo Index"]
    Cli --> Sub["Parallel Subagents (.augment/agents/)"]
```

---

## Release Notes and Feature Evolution

* **`@augmentcode/auggie` and SDK expansion:** Added native ACP support across both CLI and SDK alongside folder-trust gating and prompt queuing.
* **Context Engine MCP export:** Exposed multi-repo relationship-graph retrieval via `auggie --mcp` (`--mcp-auto-workspace`) and added custom Markdown subagents under `.augment/agents/`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Flag | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Cache & config dir** | `~/.augment`, `--augment-cache-dir` | Relocates local cache and config storage | `XDG_CACHE_HOME` / `.srx/` |
| **Session flags** | `-c/--continue`, `-r/--resume`, `--session`, `--no-session`, `--export <session.jsonl>` | Continues, resumes, or exports JSONL transcripts | `srx session` resume / export |
| **Workspace flags** | `-w/--workspace-root`, `--add-workspace`, `--worktree [slug]`, `--allow-indexing` | Multi-root and worktree execution controls | `srx-vcs` CoW worktrees |
| **Model controls** | `--model`, `--thinking <effort>` | Selects model and reasoning effort tier | `srx-llm` routing & budget tier |
| **MCP export** | `auggie --mcp`, `--mcp-auto-workspace` | Exposes Context Engine to peer agents | Local `srx-index` MCP tool |
| **Custom subagents** | `.augment/agents/` | Built-in `explore`/`plan` plus custom Markdown subagents | `.agents/` + `srx-agent` subagents |

---

## Developer Workflow Analysis

1. **Worktree or ACP launch:** Developer runs `auggie --worktree` in a terminal or attaches `@augmentcode/auggie` natively over ACP inside Zed, Neovim, or VS Code.
2. **Context Engine sharing:** Developer plugs `auggie --mcp --mcp-auto-workspace` into peer tools such as Factory Droid to share relationship-graph search.
3. **Subagent delegation:** Main session dispatches read-only research to `explore` and `plan` subagents under `.augment/agents/`.
4. **Session archival:** Developer resumes threads via `-r/--resume` or exports JSONL logs with `--export` for CI audits.

---

## Empirical Metrics and Benchmarks

* **Indexing scale claim:** Public marketing cites `500k`-file indexing at `<100 ms` retrieval latency (`Unmeasured` independently inside Sharbh CI).
* **Node.js runtime overhead:** Requires Node.js/npm runtime outside pure Rust (`Unmeasured` idle RSS delta vs. `srx-index` `<30 MB` target).
* **Offline parity:** Full Context Engine features rely on Augment SaaS auth and metered retrieval pricing.

---

## Security Posture, CVEs, and User Pain Points

* **No built-in OS sandbox:** Official docs recommend running `auggie` inside external sandboxes for untrusted command execution.
* **Proprietary metered retrieval:** Closed-source indexing engine incurs ongoing token/retrieval spend and transmits code metadata to Augment cloud backends when synced remotely.
* **Node.js/npm supply-chain risk:** Global npm install (`@augmentcode/auggie`) pulls large JavaScript dependency trees outside Sharbh's curated `Cargo.lock`.
* **Untrusted `.augment/agents/` risk:** Repository-local subagent definitions require folder-trust gating to prevent unintended prompt steering.

---

## Architectural Trade-offs and Limitations

* **Closed proprietary core:** Cannot audit, embed, or redistribute inside `MIT` Sharbh packages.
* **External runtime dependency:** Requires Node.js and active vendor accounts for core retrieval.
* **No local-first airgap index:** Cannot deliver zero-cost offline `Airgap-Local` semantic graph search.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean decoupling of a multi-repo relationship-graph Context Engine behind MCP (`auggie --mcp`) paired with native ACP support.
* Polished CLI ergonomics (`Ask Mode`, prompt queuing, custom slash commands) bridging terminal and CI pipelines.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Attaches solely via native ACP or as an optional MCP tool server behind `AgentPolicyGate` and pinned egress allowlists (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-AGT-003`).
* **Local-first open `srx-index`:** Replaces metered proprietary indexing with pure-Rust `tree-sitter` + `SCIP` + PageRank + `SQLite FTS5` + vector RRF (`k=60`) under `<30 MB` idle RSS (`ADR-0002`, `ADR-0005`).
* **Verified OS confinement:** Confines every spawned agent subprocess inside `srx-sandbox` (`Landlock`/`seccomp`/Seatbelt/microVM) by default (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never gate core code navigation behind proprietary, metered cloud indexing.
* Never ship an unconfined CLI that pushes sandboxing responsibility onto end users.
* Never require Node.js/npm to run local semantic symbol retrieval.

---

## Primary Sources

* [Augment Code Official Site](https://www.augmentcode.com)
* [Auggie CLI Documentation](https://docs.augmentcode.com/cli/overview)
* [augmentcode/auggie Repository](https://github.com/augmentcode/auggie)

---

## Cross-References

* [Local Hybrid BM25 + Vector + RRF Dossier](../local-hybrid-bm25-vector-rrf/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
