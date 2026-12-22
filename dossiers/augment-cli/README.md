# Augment CLI (`@augmentcode/auggie`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Augment Code](https://www.augmentcode.com) | [Auggie Docs](https://docs.augmentcode.com/cli/overview) | [augmentcode/auggie](https://github.com/augmentcode/auggie)
* **Access & License:** **Proprietary** commercial SaaS and token-based license (`SEE LICENSE IN LICENSE.md` on npm)
* **Language / Stack:** **TypeScript / Node.js** (`@augmentcode/auggie` CLI and `@augmentcode/auggie-sdk`), native **ACP**, and proprietary Context Engine MCP export
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Augment CLI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `augmentcode/auggie` | SPDX `NOASSERTION` | release `v0.28.0` | stars `299` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **Context Engine MCP export:** Runs `auggie --mcp` with `--mcp-auto-workspace` to share relationship-graph retrieval with peer agents.
* **Parallel Markdown subagents:** Loads built-in `explore`/`plan` plus custom `.augment/agents/` rules behind folder-trust gating.
* **Session lifecycle flags:** Supports `-c`/`--continue`, `-r`/`--resume`, `--session`, `--no-session`, and `--export <session.jsonl>`.
* **Multi-root and worktree flags:** Configures `-w`/`--workspace-root`, `--add-workspace`, `--worktree [slug]`, and `--allow-indexing`.
* **Model and cache controls:** Selects `--model`, `--thinking <effort>`, and `--augment-cache-dir` (`~/.augment`).
* **Local `srx-index` replacement:** Replaces metered proprietary indexing with pure-Rust `tree-sitter`, `SCIP`, `PageRank`, and `SQLite FTS5` (`<30 MB` idle).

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

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Decoupled `auggie --mcp` Context Engine (`500k`-file, `<100 ms` claimed), native `ACP` across CLI and SDK, multi-root/`--worktree` flags, and `.augment/agents/` subagents. |
| **Weaknesses** | Proprietary metered cloud retrieval, zero built-in OS sandbox, large Node.js/npm supply chain (`@augmentcode/auggie`), and no offline `Airgap-Local` semantic index. |
| **Opportunities** | Attach optionally over `ACP` or `MCP` (`FF-AGT-003`) behind `AgentPolicyGate`, while replacing metered cloud search with local pure-Rust `srx-index` (`<30 MB` idle). |
| **Threats** | Untrusted `.augment/agents/` configs risk prompt steering; proprietary npm runtime expands supply-chain surface outside `Cargo.lock`. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Augment CLI` (`auggie`)** | Proprietary SaaS / metered tokens (`SEE LICENSE IN LICENSE.md`) | Multi-repo Context Engine MCP (`--mcp`) and native `ACP` client/SDK. | Closed source, no OS sandbox, and cloud sync cost. |
| **`Sharbh srx-index`** | `MIT` (`$0` core software) | Local `tree-sitter` + `SCIP` + `PageRank` + `SQLite FTS5` + vector RRF (`k=60`). | Zero metered retrieval fees and full `Airgap-Local` parity. |
| **Open CLI Coding Agents** | Permissive OSS (`$0` client) | Local terminal loops without proprietary indexing. | Vary in multi-repo relationship-graph speed. |

* **Operational TCO:** Exact metered retrieval pricing remains `Undisclosed` in the dossier. Public `500k`-file / `<100 ms` claims and Node.js RSS vs. `<30 MB` `srx-index` remain `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Large-Monorepo Engineer Persona:** Plugs `auggie --mcp --mcp-auto-workspace` into peer agents for fast multi-repo relationship search.
* **ACP IDE User:** Attaches `@augmentcode/auggie` natively inside `Zed`, `Neovim`, `VS Code`, or `JetBrains` without bespoke plugins.
* **Offline / Sovereignty Team:** Replaces metered cloud retrieval with local-first `MIT` `srx-index` confined inside `srx-sandbox`.
* **Switching costs:** Low for `ACP`/`MCP` attachment and JSONL `--export` logs; moderate when moving custom `.augment/agents/` rules to `.agents/`.

---

## STRIDE Threat Model

| Threat | Mechanism in `Augment CLI` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue external MCP server impersonates `auggie --mcp` endpoints. | Authenticate optional `Interop` behind `AgentPolicyGate` and pinned allowlists. |
| **Tampering** | Untrusted `.augment/agents/` definitions steer subagent prompts unchecked. | Enforce folder-trust gating and `TrustRank` policy floors (`ADR-0007`). |
| **Repudiation** | Remote cloud retrieval omits local verifiable index snapshots. | Anchor local `srx-index` lookups and `JSONL` receipts to `ChangeId`. |
| **Information Disclosure** | Cloud indexing syncs repository metadata to Augment SaaS backends. | Default to offline `srx-index` (`Airgap-Local`); opt-in `Interop` only (`ADR-0002`). |
| **Denial of Service** | Heavy Node.js/npm runtime spikes RAM or metered budget stops CI runs. | Use `<30 MB` pure-Rust `srx-index` with zero metered lookup fees. |
| **Elevation of Privilege** | No built-in OS sandbox around `auggie` command execution. | Confine every spawned subprocess in `srx-sandbox` (`Landlock`/`seccomp`/microVM). |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Unconfined command executes on host** | High | Medium | Sandbox audit failure | Wrap `auggie` inside `srx-sandbox` by default (`ADR-0003`, `ADR-0008`). |
| **Offline developer loses Context Engine** | Medium | High | Auth / network timeout | Fall back to pure-Rust `srx-index` (`SQLite FTS5` + `SCIP`). |
| **Metered retrieval bill spikes in CI** | Medium | Medium | Budget alarm | Route CI search through zero-fee local `srx-index`. |
| **Prompt steering from repo `.augment/agents/`** | High | Medium | Trust-gate check | Require explicit folder trust before loading repo subagents. |
| **Large npm supply-chain vulnerability** | Medium | Low | Audit alert | Keep `@augmentcode/auggie` optional out-of-process `Interop`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Large-monorepo engineering teams and IDE users who seek relationship-graph code search (`500k` files claimed) across VS Code, JetBrains, Zed, and CI. |
| **Positioning & Messaging** | Markets a decoupled Context Engine (`auggie --mcp`) with sub-`100 ms` retrieval claims and native `ACP` compatibility across CLI, SDK, and editors. |
| **Distribution & Acquisition Channels** | Distributes via npm (`@augmentcode/auggie`, `@augmentcode/auggie-sdk`), `augmentcode/auggie` (`299` stars, `v0.28.0`), GitHub App sync, and IDE marketplaces. |
| **Pricing, Packaging & Monetization** | Proprietary commercial SaaS (`SEE LICENSE IN LICENSE.md`; SPDX `NOASSERTION`) with metered token and retrieval plans (`Undisclosed` exact tier rates). |
| **Sales Motion & Adoption Loop** | Hybrid developer-led and enterprise sales: engineers install `auggie` or IDE extensions, plug `auggie --mcp` into peer agents, and scale to cloud billing. |
| **Ecosystem, Partnerships & Moats** | Proprietary multi-repo relationship-graph index (`~/.augment`), native `ACP` parity, `.augment/agents/` subagents, and peer-agent MCP portability (`Factory Droid`). |
| **Retention, Expansion & Risks** | No built-in OS sandbox; metered retrieval creates ongoing spend and cloud metadata sync; Node.js/npm trees and unverified `.augment/agents/` add supply-chain risk. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Attach `@augmentcode/auggie` strictly via native `ACP` or `auggie --mcp` out-of-process `Interop` behind `AgentPolicyGate`, `srx-sandbox`, and folder-trust gates (`FF-AGT-003`, `ADR-0001`, `ADR-0004`, `ADR-0006`).
* **Zero-lock-in land-and-expand path:** Default offline search to `srx-index` (`tree-sitter`, `SCIP`, PageRank, `SQLite FTS5`, RRF `k=60` under `<30 MB`, `ADR-0002`, `ADR-0005`). Map `.augment/agents/` rules to `.agents/`.
* **Boundary messaging:** Keep proprietary cloud retrieval optional so teams work offline in `Airgap-Local` mode with zero metered search fees, zero Node.js deps, and kernel sandboxing (`ADR-0003`, `ADR-0007`, `ADR-0008`).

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
