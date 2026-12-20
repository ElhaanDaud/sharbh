# CodeRabbit

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [CodeRabbit](https://www.coderabbit.ai)
* **Access & License:** **Proprietary** SaaS, CLI binaries, IDE extensions, and MCP server (`.coderabbit.yaml` schemas and templates use permissive terms).
* **Language / Stack:** Cloud ingress workers, TypeScript and YAML configuration, sandboxed `ast-grep`, ecosystem linters (`clippy`, `golangci-lint`, `eslint`), and LLM agents.
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **CodeRabbit** (Platform, CLI, IDE Extensions, MCP Server, Issue Planner)

---

## Core Concepts & Technical Mechanisms

CodeRabbit combines deterministic static tools with sandboxed LLM agents over a repository graph. It ships as a PR bot, a local CLI, an IDE extension, and a bi-directional MCP hub.

* **Hybrid deterministic and agentic pipeline:** The platform runs `ast-grep` rules, language linters, and security scanners inside a sandbox. LLM agents then inspect those results with shell tools (`cat`, `grep`, `ast-grep`).
* **Local pre-push CLI:** Developers run `coderabbit review --uncommitted`, `coderabbit review --committed`, or `coderabbit review --agent` before `git push`. The CLI emits structured text for agent workflows.
* **Bi-directional MCP hub:** The hosted server at `mcp.coderabbit.ai` exposes more than 150 operations over OAuth and PKCE. As an MCP client, CodeRabbit connects to Jira, Linear, Confluence, and Datadog.
* **`CodeGraph` MCP tools:** Five graph tools map repository structure and change impact: `explore`, `node`, `search`, `callers`, and `impact`.
* **`Learnings` knowledge base:** Teams store review preferences and architectural rules in `AGENTS.md`, `CLAUDE.md`, and the hosted `Learnings` store.
* **`Issue Planner`:** The planner reads tickets from Jira, Linear, GitHub Issues, or GitLab. It queries `CodeGraph` and outputs phased task plans and agent prompts.
* **CI auto-fix loops:** After a PR review posts alerts, CodeRabbit monitors CI checks and dispatches follow-up patches to resolve failed steps.

```mermaid
flowchart LR
  Diff["Git Diff or Local Tree"] --> Static["ast-grep and Linters"]
  Static --> Graph["CodeGraph MCP Tools"]
  MCP["External MCP (Jira, Linear, Confluence, Datadog)"] --> Agent["LLM Review Agent"]
  Learn["Learnings (AGENTS.md, CLAUDE.md)"] --> Agent
  Graph --> Agent
  Agent --> Out["PR Comments, CLI --agent, CI Auto-Fix"]
```

---

## Surface Audit

| Surface | Status | Observed Capabilities & Notes |
| :--- | :--- | :--- |
| `CLI` | Supported | Provides `coderabbit review --uncommitted`, `--committed`, and `--agent` for local pre-push reviews and agent loops. |
| `TUI` | Unsupported | No dedicated full-screen terminal UI ships; terminal output stays linear or feeds another CLI agent. |
| `Desktop GUI` | Unsupported | No standalone desktop application ships outside IDE hosts and web browsers. |
| `IDE` | Supported | Ships extensions for VS Code, Cursor, Windsurf, and JetBrains IDEs (beta) with sidebar reviews and fix handoff. |
| `Web` | Supported | Hosts PR dashboards, `Issue Planner` specs, `Learnings` records, analytics, and `mcp.coderabbit.ai` OAuth setup. |
| `Mobile` | Unsupported | No native iOS or Android app ships; access relies on mobile web views or Git host apps. |
| `Tablet` | Unsupported | No tablet-specific layout or touch workspace ships; access relies on responsive web pages. |
| `TV` | Unsupported | No TV dashboard or big-screen wallboard client ships. |

---

## Architectural Trade-offs & Limitations

* **Closed-source cloud dependency:** Source diffs and repository graph metadata leave the local host unless teams pay for self-hosted enterprise tiers.
* **Quota and rate limits:** Frequent local `--uncommitted` runs and CI auto-fix loops hit per-developer rolling limits and slow iteration.
* **Linter-config sensitivity:** Review depth drops on repositories without configured linters or on large diffs that exceed cloud context limits.
* **Split MCP trust boundary:** Over 150 remote MCP tools plus outbound SaaS connectors widen credential scope and prompt-injection exposure.
* **Weak ADE provenance:** Alerts live as PR comments or transient CLI output instead of immutable worktree `ChangeId` attestations or merge-queue gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* It pairs deterministic `ast-grep` rules and native linters with LLM agents and tools over a cross-file graph.
* Pre-push `--agent` mode catches defects before CI round-trips and feeds structured remediation tasks back to coding agents.
* `Learnings` and `Issue Planner` connect ticket context, repository structure, and repeat defect rules in one workflow.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust review (`srx-verify`):** `VerifyLane 0` runs `ast-grep-core` and workspace linters in under 200 ms with zero tokens.
* **Offline `CodeGraph` (`srx-index`):** Local `Tree-sitter` skeletons and 1–2 hop `scip_edges` queries replace hosted `explore`, `node`, `search`, `callers`, and `impact` tools.
* **Compact `SKILL.md` stub:** Sharbh injects a tiny `SKILL.md` stub with graph lookup commands instead of 150+ remote MCP tool schemas.
* **Defect-to-rule promotion:** Verified review defects promote into local `ast-grep-core` rules and `.srx/` policies instead of cloud-only `Learnings` records.
* **`ChangeId` provenance:** Every finding binds to an immutable `ChangeId`, patch hash, and `Bucket D` or `Bucket N` evidence tier.
* **Isolated fix handoff:** Agents fix defects inside copy-on-write worktrees tracked by the Refinery merge queue with zero external PR round-trip.
* **Optional external interop:** Teams with active CodeRabbit seats may invoke the user-installed `coderabbit` CLI externally without a core runtime link.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never upload private source code or git history to a proprietary review cloud by default.
* Never gate pre-push reviews on rolling SaaS quotas or outbound network access.
* Never inject 150+ remote MCP schemas into agent context windows by default.
* Never copy closed CodeRabbit backends, prompts, or CLI binaries; Sharbh stays strictly clean-room under `MIT`.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
