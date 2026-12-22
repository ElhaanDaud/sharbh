# GitHub Copilot CLI (`github/copilot-cli`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [github/copilot-cli](https://github.com/github/copilot-cli)
* **Access & License:** **Proprietary**
* **Language / Stack:** Node.js / standalone binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Copilot CLI** (`github/copilot-cli`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/copilot-cli` | SPDX `NOASSERTION` | release `v1.0.129` | stars `11,601` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Official `github/copilot-cli` terminal agent in local Git worktrees with scripting flags (`--json`). |
| **TUI** | Full | Interactive terminal prompt, diff view, and approval controls. |
| **Desktop GUI** | None | No standalone desktop app for Copilot CLI. |
| **IDE** | Separate | VS Code, JetBrains, Xcode, and Visual Studio ship separate Copilot extensions. |
| **Web** | Separate | GitHub web offers Copilot Agent HQ cloud tasks. |
| **Mobile** | Separate | GitHub Mobile exposes cloud task review, not local CLI. |
| **Tablet** | None | No dedicated tablet client exists for Copilot CLI. |
| **TV** | None | No TV client exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config root override:** `COPILOT_HOME` relocates `~/.copilot/config.json` and `~/.copilot/mcp-config.json` (`%USERPROFILE%\.copilot\` on Windows).
* **Enterprise host flag:** `--host` targets custom GitHub Enterprise endpoints; `--global` and `--local` scope config writes.
* **Automation output:** `--json` emits machine-readable lists and responses for shell scripts and CI hooks.
* **MCP helper subcommand:** `copilot mcp add` updates MCP server entries without manual JSON edits.

---

## Core Concepts and Technical Mechanisms

* **Worktree-aware terminal agent:** Runs interactive or scripted tasks inside local Git repositories integrated with GitHub Copilot seats and PR workflows.
* **Folder trust gate:** Stores explicitly approved directories inside `trustedFolders` in `~/.copilot/config.json` before loading project-level configs.
* **Portable MCP wiring:** Reads user `~/.copilot/mcp-config.json` and portable workspace `.mcp.json` using `"mcpServers"` definitions.
* **Custom config root (`COPILOT_HOME`):** Relocates `~/.copilot/config.json` and `~/.copilot/mcp-config.json` (`%USERPROFILE%\.copilot\` on Windows) cleanly for isolated profiles.
* **GitHub Enterprise targeting (`--host`):** Connects CLI runs to custom GitHub Enterprise instances with `--global` and `--local` config scopes.
* **Scriptable JSON output (`--json`):** Emits machine-readable responses and listings for CI pipelines, shell hooks, and external orchestrators.
* **CLI MCP helper (`copilot mcp add`):** Registers `stdio` and HTTP tool servers without fragile manual JSON edits.
* **Multi-surface separation:** Keeps Copilot CLI distinct from VS Code/JetBrains extensions, web Copilot Agent HQ, and GitHub Mobile cloud review.
* **Proprietary cloud boundary:** Ties execution strictly to paid GitHub Copilot authentication and cloud endpoints with zero offline local-model mode.
* **Config schema separation:** Splits folder trust rules (`~/.copilot/config.json` `trustedFolders`) from MCP registries (`~/.copilot/mcp-config.json` and `.mcp.json` `"mcpServers"`).
* **Cross-platform user root:** Maps default user state to `~/.copilot/` on POSIX and `%USERPROFILE%\.copilot\` on Windows, relocatable via `COPILOT_HOME`.
* **Enterprise endpoint scoping:** Combines `--host`, `--global`, and `--local` flags cleanly for custom GitHub Enterprise deployments and profile overrides.

```mermaid
flowchart LR
    User["Developer / Script (--json)"] --> Cli["github/copilot-cli (Proprietary)"]
    Cli --> Cfg["~/.copilot/config.json (trustedFolders)"]
    Cli --> Mcp["~/.copilot/mcp-config.json / .mcp.json"]
    Cli --> Gh["GitHub Cloud / Enterprise (--host)"]
```

---

## Release Notes and Feature Evolution

* **`v1.0.129` (`pushed 2026-12-18`, `11,598` stars, `Proprietary`):** Active terminal agent release line tying local Git-worktree execution, `copilot mcp add`, and interactive diff approvals to GitHub Copilot subscriptions.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Path / Flag | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Main config** | `~/.copilot/config.json` (`COPILOT_HOME`) | JSON containing `trustedFolders` directory list | Signed repo trust receipts (`srx-kernel`) |
| **MCP registry** | `~/.copilot/mcp-config.json`, `.mcp.json` | Top-level `"mcpServers"` (`stdio` / HTTP); `copilot mcp add` | `srx-mcp` lazy server registry |
| **Enterprise & scope flags** | `--host`, `--global`, `--local` | Selects GitHub Enterprise host and config scope | `srx config` profile layers |
| **Machine output** | `--json` | Outputs structured JSON responses for automation | `srx --json` output contract |

---

## Developer Workflow Analysis

1. **Trust repository:** Developer adds a project path to `trustedFolders` inside `~/.copilot/config.json` before running autonomous tasks.
2. **Register MCP tools:** Developer invokes `copilot mcp add` to wire Playwright or database servers into `~/.copilot/mcp-config.json`.
3. **Interactive worktree run:** Developer launches the TUI inside a local Git worktree, inspects diffs, and answers approval prompts.
4. **Scripted or enterprise run:** CI scripts pass `--json` for structured output and `--host` to target GitHub Enterprise instances.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `11,598` GitHub stars (`github/copilot-cli`, `v1.0.129`, pushed `2026-12-18`).
* **Runtime footprint:** Proprietary Node.js/standalone binary idle RSS remains `Unmeasured` inside Sharbh CI compared to `srx-agent` (`<40 MB` target).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Uses `trustedFolders` checks and interactive terminal approvals; lacks kernel-enforced `Landlock`/`Seatbelt`/microVM isolation and `Cedar` policies around child commands.
* **CVEs and advisories:** No standalone NVD CVE catalogued here as of `2026-12-20`; closed-source packaging blocks independent auditing.
* **Subscription lock-in (pain point):** Requires paid GitHub Copilot authentication and cloud endpoints with zero offline local-model mode.

---

## Architectural Trade-offs and Limitations

* **Closed-source and GitHub subscription lock-in:** Requires paid Copilot authentication and GitHub-hosted cloud endpoints; zero reusable crates or offline local-model execution.
* **External runtime dependency:** Runs as a closed binary/Node.js tool outside Sharbh's immutable `Cedar` policy and `srx-oracle` holdout boundaries.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Native Git-worktree terminal workflow integrated with paid GitHub Copilot seats and PR flows. | Proprietary closed-source Node.js/standalone binary blocks audits and reusable Rust crates. |
| Explicit `trustedFolders` directory gate in `~/.copilot/config.json` before project config load. | Requires paid Copilot auth and GitHub cloud endpoints with zero offline local-model mode. |
| Supports `--json` automation, `--host` Enterprise targeting, `COPILOT_HOME`, and `copilot mcp add`. | Lacks kernel-enforced `Landlock`/`Seatbelt`/microVM confinement and `Cedar` policy gates. |
| Clean `.mcp.json` portability and `11,598` stars (`v1.0.129`, pushed `2026-12-18`). | Separate siloed products across CLI, IDE extensions, Web Agent HQ, and Mobile review. |

| Opportunities | Threats |
| :--- | :--- |
| Attach `copilot-cli` strictly as an optional BYO-subscription `Interop` worker behind `srx-sandbox`. | Seat-billing lock-in and cloud-only endpoints deter air-gapped and cost-sensitive teams. |
| Mirror `trustedFolders` intent with cryptographically signed repo trust receipts inside `srx-kernel`. | Interactive terminal approvals alone invite prompt-fatigue mistakes on risky shell commands. |
| Replace fragmented CLI/IDE/Web/Mobile silos with unified six-surface `srx` sharing one daemon. | Open-source pure-Rust CLIs (`codex-cli`, `opencode`, `goose`, `srx-agent`) move faster openly. |
| Add CoW worktrees, Task DAG IR, local `srx-llm` routing, and sequential `Refinery` merge queues. | Closed packaging limits independent CVE disclosure verification (`NOASSERTION` SPDX). |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Expose `github/copilot-cli` optionally via `Interop` behind `srx-sandbox` and `AgentPolicyGate` for teams already paying Copilot seats.
* **WO (Weaknesses + Opportunities):** Keep `srx-agent` primary in pure Rust with offline `srx-llm` routing, CoW worktrees, `Cedar`, and `srx-oracle` blind holdouts.
* **ST (Strengths + Threats):** Adopt explicit folder-trust UX (`trustedFolders` -> signed trust receipts) and `--json` scripting contracts inside `srx`.
* **WT (Weaknesses + Threats):** Never make a closed cloud-gated vendor CLI the primary local terminal coding runtime.

## Competitive Positioning and TCO

| Dimension | GitHub Copilot CLI (`v1.0.129`) | Direct Rivals (`codex-cli` / `gemini-cli`) | Sharbh (`srx-agent` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Proprietary binary requiring paid GitHub Copilot seat subscriptions. | `codex-cli`/`gemini-cli`: `Apache-2.0` + vendor API billing. | `MIT` pure-Rust core; \$0 license with local `srx-llm` or BYO keys. |
| **Idle Footprint** | Proprietary Node.js/binary RSS `Unmeasured` inside Sharbh CI. | `codex-cli`: Rust core. `gemini-cli`: Node 22 runtime. | `<40 MB` `srx-agent` / `<50 MB` idle `srxd` pure-Rust stack. |
| **Offline / Air-Gap** | None; requires GitHub cloud or Enterprise endpoint connectivity. | Cloud-bound primary loops. | 100% air-gapped local inference, CoW worktrees, and diffs. |
| **Extensibility** | `~/.copilot/mcp-config.json`, `.mcp.json`, `copilot mcp add`, `--json`, `--host`. | `MCP`, `ACP`, hooks, and instruction Markdown files. | `MCP`, `ACP` v2, `.agents/`, `SKILL.md`, and `WASI 0.3`. |
| **Governance / License** | Proprietary (`github/copilot-cli`, `11,598` stars, SPDX `NOASSERTION`). | Both `Apache-2.0` open-source CLIs. | `MIT` core repo with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Copilot Seat Holder** | Run quick terminal edits inside local Git worktrees using existing GitHub billing. | Zero offline local-model mode and fragmented silos across CLI/IDE/Web. | Low: `.mcp.json` configs and Git worktrees port directly. | Optional `Interop` wrapper inside `srx-sandbox` alongside native `srx`. |
| **GitHub Enterprise Admin** | Target internal `--host` endpoints with explicit `trustedFolders` and `--json` CI hooks. | Closed binary prevents security auditing and lacks OS sandbox enforcement. | Low: JSON scripting flags map cleanly to `srx --json` contracts. | Auditable `MIT` Rust + signed trust receipts + `Tier2OsSandbox`. |
| **Air-Gapped Developer** | Perform terminal coding tasks without cloud seats or outbound network access. | Copilot CLI stops completely without GitHub cloud connectivity. | Low: no proprietary repo state beyond `.mcp.json`. | 100% offline `srx-agent` + `srx-llm` + sequential `Refinery`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Copilot CLI | Current Mitigation (`v1.0.129`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious repo spoofs `--host` or registers rogue server via `.mcp.json`. | Explicit `trustedFolders` list inside `~/.copilot/config.json`. | Signed repo trust receipts + pinned `srx-mcp` server paths. |
| **Tampering** | Prompt injection alters shell command passed through terminal approval. | Interactive terminal diff/approval prompts only. | `Cedar` deny-wins policies + `TrustRank::ToolOutput` taint checks. |
| **Repudiation** | Scripted `--json` runs execute edits across worktrees with opaque cloud logs. | Local Git history and closed service telemetry. | Hash-chained `srx-audit` WAL binding lease IDs, diffs, and receipts. |
| **Information Disclosure** | Ambient host env vars or secrets leak into child MCP/shell processes. | No built-in credential-injecting egress proxy documented. | Strip host secrets; inject scoped tokens strictly at host proxy. |
| **Denial of Service** | Cloud rate limits or runaway scripted loops stall CI automation. | Manual interrupt and subscription quota caps. | Five hard `srx-flow` circuit breakers + local `srx-llm` fallback. |
| **Elevation of Privilege** | Approved child command executes unsandboxed with full host user UID. | Dialog approval only; zero `Landlock`/`Seatbelt`/microVM wall. | Mandatory `Tier2OsSandbox` or `Tier1MicroVm` around child runs. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prompt fatigue approves unsafe shell command** | Critical | High | Host files or secrets mutated under user UID. | Unexpected file write outside repo or egress alert. | Confine execution inside disposable CoW worktrees + `srx-sandbox`. |
| **GitHub cloud outage halts local CLI work** | Medium | Medium | Complete loss of terminal agent assistance. | Cloud API timeout / HTTP `5xx` error. | Switch directly to offline local `srx-llm` (`mistral.rs`/`llama-server`). |
| **Untrusted `.mcp.json` runs hostile `stdio` tool** | Critical | Medium | Arbitrary host execution in cloned workspace. | `trustedFolders` / signed trust receipt denial. | Fail closed until approved; spawn inside `srx-sandbox`. |
| **Closed binary blocks independent CVE audit** | High | Medium | Undisclosed bugs remain invisible to security teams. | Missing open source code / `NOASSERTION` SPDX. | Keep primary runtime on auditable `MIT` pure-Rust `srx-agent`. |
| **Unbounded `--json` CI script stalls pipeline** | Medium | Medium | Hung CI job consuming runner minutes. | Pipeline timeout or missing exit status. | Enforce hard `srx-flow` wall-clock and retry circuit breakers. |
| **Node.js wrapper bloats concurrent fleet RAM** | Low | Medium | Higher idle RSS when running many worktree panes. | OS memory pressure across concurrent CLI PIDs. | Run lightweight pure-Rust `srx-agent` workers (`<40 MB` target). |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | GitHub Copilot seat holders, terminal-centric developers, and GitHub Enterprise admins running scripted CI hooks via `--json` and `--host`. |
| **Positioning & Messaging** | Official worktree-aware terminal coding agent (`v1.0.129`) bringing interactive diff approvals and `copilot mcp add` to local Git repositories. |
| **Distribution & Acquisition Channels** | Distributed via `github/copilot-cli` (`11,601` stars, pushed `2026-12-21`) as a Node.js and standalone binary beside separate IDE and web Copilot surfaces. |
| **Pricing, Packaging & Monetization** | Proprietary (`NOASSERTION` SPDX) gated by paid Copilot subscriptions and cloud endpoints; standalone pricing and idle RSS remain `Undisclosed` or `Unmeasured`. |
| **Sales Motion & Adoption Loop** | Bottom-up adoption by existing Copilot subscribers using `trustedFolders` in `~/.copilot/config.json`, `COPILOT_HOME`, and portable `.mcp.json` server files. |
| **Ecosystem, Partnerships & Moats** | Direct tie-in to GitHub Enterprise `--host` endpoints, paid Copilot seat licensing, and `MCP` server registries (`~/.copilot/mcp-config.json`). |
| **Retention, Expansion & Risks** | Cloud-only dependency blocks air-gapped teams; closed packaging prevents CVE audits, and interactive approvals expose host UIDs to prompt fatigue. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Expose `github/copilot-cli` strictly as an optional BYO-subscription `Interop` worker inside `srx-sandbox` and `AgentPolicyGate`.
* **Zero-lock-in local expansion:** Transition CLI users from cloud-gated loops to `MIT` `srx-agent` (`<40 MB` target), offline `srx-llm`, `srx-flow` breakers, and `Refinery`.
* **Boundary messaging:** Keep `copilot-cli` outside Sharbh's core runtime so auditable Rust code, `Tier2OsSandbox`, `Cedar` policies, and signed trust receipts stay primary.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Familiar terminal workflow for developers already paying for GitHub Copilot seats and working inside GitHub-hosted repositories.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Invoked out of process behind `srx-sandbox`, `AgentPolicyGate`, and the host egress proxy for users bringing existing Copilot subscriptions.
* **Offline-capable pure-Rust primary runtime:** Sharbh delivers CoW worktree execution, Task DAG IR orchestration, local LLM routing (`srx-llm`), and sequential **Refinery** merges with zero Copilot seat or cloud dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* Closed-source vendor binary requiring cloud seat billing for core local terminal coding tasks.

---

## Primary Sources

* [github/copilot-cli GitHub Repository](https://github.com/github/copilot-cli)
* [GitHub Copilot CLI Configuration Docs](https://docs.github.com/en/copilot)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 4, 19)
* [GitHub Agent HQ Dossier](../github-agent-hq/README.md)
* [GitHub Agentic Workflows (`gh-aw`)](../gh-aw/README.md)
* [VS Code Copilot Agent Dossier](../vscode-copilot-agent/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
