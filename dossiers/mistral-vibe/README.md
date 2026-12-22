# Mistral Vibe (`mistralai/mistral-vibe`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [mistralai/mistral-vibe](https://github.com/mistralai/mistral-vibe)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Hybrid **Python (`~73%`) + Rust (`~27%`)** — core agent loop in Python (`vibe/core/`); native Rust TUI binary **`vibe-rs`** (`Ratatui` + `Crossterm`) speaking newline-delimited JSON-RPC 2.0 over `stdio` to `vibe-app-server`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Mistral Vibe**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mistralai/mistral-vibe` | SPDX `Apache-2.0` | release `v3.2.7` | stars `5,692` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Python core CLI (`vibe/core/`) supporting flags, headless runs, compaction, and MCP/ACP hooks. |
| **TUI** | Native | Rust `vibe-rs` (`Ratatui` + `Crossterm`) thin client connected over JSON-RPC 2.0 `stdio` to `vibe-app-server`. |
| **Desktop GUI** | Native | Vibe Desktop available for macOS and Windows. |
| **IDE** | Native | Ships VS Code extension and native ACP entrypoint (`vibe/acp/entrypoint.py` / `vibe-acp`) for Zed and ACP hosts. |
| **Web** | Native | Vibe Code Web hosted workspace option powered by Mistral models (Devstral). |
| **Mobile** | None | No native iOS or Android app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No TV runtime surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Approval modes:** Supports `ask`, `accept-edits`, `smart-approve`, and `auto-approve` execution policies.
* **Sandbox flag (`--sandbox`):** Accepts `workspace-write` and `read-only` hints, though local OS kernel enforcement primitives remain unverified in detail.
* **ACP server entrypoint (`vibe/acp/entrypoint.py` / `vibe-acp`):** Launches Vibe over `stdio` for Zed, VS Code, or Sharbh out-of-process `Interop`.
* **TOML subagent definitions (`.vibe/agents/`):** Defines custom scoped agents alongside a default read-only `explore` subagent.

---

## Core Concepts & Technical Mechanisms

Mistral Vibe is Mistral AI's `Apache-2.0` terminal coding agent pairing a Python orchestration backend (`vibe/core/`) with a `Ratatui` + `Crossterm` Rust TUI frontend (`vibe-rs`).

* **Thin Rust TUI + Python server split:** `vibe-rs` renders chat streams, tool approvals, and subagent windows via `Ratatui` while delegating loop logic over newline-delimited JSON-RPC 2.0 `stdio` to `vibe-app-server`.
* **Native MCP integration:** Configures `stdio` and `SSE` MCP servers inside `config.toml` `[[mcp_servers]]` with tool-level permissions.
* **Native ACP server (`vibe-acp`):** Exposes multi-turn execution, context, tool approvals, sign-out, and subagent delegation to ACP-compatible editors.
* **TOML subagent definitions:** Stores scoped subagent specs under `.vibe/agents/`, shipping a default read-only `explore` specialist.
* **Session compaction & rewind:** Supports `/compact` context compression, model thinking toggles, and session history rewinds (`v3.x`).
* **Approval policy tiers:** Lets operators step between `ask`, `accept-edits`, `smart-approve`, and `auto-approve`.
* **Model focus (`Devstral`):** Tuned closely for Mistral coding models while supporting configurable providers and MCP retrieval tools.
* **Cloud sandbox vs local gap:** Hosted Vibe Code Web runs single-tenant cloud sandboxes, whereas local OS-level kernel confinement (`Landlock`/`seccomp`/Seatbelt) lacks public verification.
* **Component/TEA TUI pattern:** `vibe-rs` demonstrates a clean Rust `Ratatui` frontend communicating over NDJSON RPC—matching Sharbh's own daemon-to-TUI separation.
* **Community pure-Rust rewrite (`mistral-vibe-rs`):** Separate community efforts rewrite the Python loop in Rust to remove Python/`uv` startup overhead.

```mermaid
flowchart LR
    Editor["Sharbh / Zed / VS Code (ACP Host)"] --> Gate["AgentPolicyGate (Cedar)"]
    Gate --> Sandbox["srx-sandbox Out-of-Process Wrapper"]
    Sandbox --> ACP["vibe-acp (vibe/acp/entrypoint.py)"]
    ACP --> Server["vibe-app-server (Python Core)"]
    TUI["vibe-rs (Ratatui + Crossterm)"] -.NDJSON-RPC 2.0 stdio.-> Server
```

---

## Release Notes and Feature Evolution

* **`v3.2.7` (verified `2026-12-20`, `5,678` stars):** Active `v3.x` series advancing background processes, subagent window management, thinking toggles, and history rewinds.
* **Rust TUI adoption (`vibe-rs`):** Split terminal rendering out of Python into a `Ratatui` + `Crossterm` native client speaking NDJSON-RPC 2.0 over `stdio`.
* **Cross-surface expansion:** Added `vibe-acp`, Vibe Desktop (macOS/Windows), Vibe Code Web, and VS Code integration.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `[[mcp_servers]]` | `config.toml` | Registers `stdio`/`SSE` MCP with tool perms | `.srx/mcp.yaml` + `AgentPolicyGate` |
| `.vibe/agents/` | Repo TOML | Defines custom subagents (`explore` default) | `SKILL.md` / `srx-agent` roles |
| `--sandbox` | CLI flag | `workspace-write` / `read-only` hint | Enforced via real `srx-sandbox` kernel rules |
| `ask` / `smart-approve` / `auto-approve` | Approval mode | Controls tool confirmation gates | Replaced by deny-wins `Cedar` policies |
| `/compact` | Slash command | Compresses long chat context | Bounded `srx-agent` compaction |
| `vibe-acp` | Entrypoint | Runs ACP server over `stdio` | Optional out-of-process `Interop` |

---

## Developer Workflow Analysis

1. **Optional BYO attach:** Operator enables Mistral Vibe as a BYO-subscription `ACP` escape hatch inside Sharbh (`vibe-acp`).
2. **Sandboxed launch:** `srx-agent` spawns `vibe-acp` inside `srx-sandbox` with scoped mounts and `AgentPolicyGate` interception—never bundling Python in core Sharbh.
3. **Interactive loop:** `vibe-app-server` handles model turns, `[[mcp_servers]]` calls, and read-only `explore` subagents over JSON-RPC.
4. **Pure-Rust alternative:** Default Sharbh runs keep both `srx-tui` (`Ratatui`) and the agent daemon (`srxd`/`srx-agent`) 100% pure Rust.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `5,678` GitHub stars on `mistralai/mistral-vibe`, release `v3.2.7`, pushed `2026-12-18`, SPDX `Apache-2.0`.
* **Language mix:** Roughly `73%` Python backend + `27%` Rust TUI frontend (`vibe-rs`).
* **Startup & RSS:** Exact cold-start latency and RAM footprint comparing `vibe-rs` + Python `vibe-app-server` against pure-Rust `srxd` + `srx-tui` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Unverified local OS sandbox (pain point):** CLI exposes `--sandbox workspace-write` / `read-only` flags, yet concrete kernel enforcement (`Landlock`/`seccomp`/Seatbelt) is not verified in public docs.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `mistralai/mistral-vibe` `v3.2.7` as of `2026-12-20`; track Python/`uv` dependencies and repo-local `.vibe/` config loading.
* **Python backend tax (pain point):** Despite shipping a fast Rust `Ratatui` TUI, runtime execution requires Python and `uv`, preventing single-binary deployment.
* **Approval fatigue (pain point):** Application-layer `smart-approve`/`auto-approve` lacks Z3-verifiable `Cedar` policy guarantees and host egress credential injection.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `Apache-2.0` license; clean `Ratatui` + NDJSON-RPC thin-client split (`vibe-rs`); native `MCP` + `ACP` (`vibe-acp`); TOML read-only `explore` subagents; broad desktop/web/VS Code surfaces. |
| **Weaknesses** | Python (~73%) backend blocks pure-Rust embedding; unverified local OS kernel sandboxing beneath `--sandbox`; no multi-worktree `Refinery` or blind holdout oracle. |
| **Opportunities** | Clean optional BYO `ACP` `Interop` lets Devstral/Mistral users run inside Sharbh's `srx-sandbox` and `AgentPolicyGate` without polluting Sharbh's Rust core. |
| **Threats** | Community pure-Rust forks (`mistral-vibe-rs`) and native Rust ADEs reducing appeal of hybrid Python+Rust backends. |

### Strategic Takeaways

* **SO:** Offer `vibe-acp` strictly as an optional out-of-process `Interop` escape hatch guarded by `srx-sandbox` and `AgentPolicyGate`.
* **WO:** Match `vibe-rs`'s `Ratatui` thin-client ergonomics while keeping both frontend (`srx-tui`) and backend (`srxd`/`srx-agent`) pure Rust.
* **ST:** Wrap local `--sandbox` execution inside verified `Landlock`/`seccompiler`/Seatbelt/microVM layers rather than trusting unverified CLI flags.
* **WT:** Never bundle Python or `uv` runtimes inside Sharbh releases.

---

## Competitive Positioning and TCO

| Dimension | `Mistral Vibe` (`v3.2.7`) | `Codex CLI` | `Claude Code` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) + API | `Apache-2.0` + API | Proprietary + API | `MIT` core + BYOK/local weights |
| **Idle Footprint** | Rust TUI + Python server | Pure Rust | Bun native | `<50 MB` `srxd` + pure-Rust TUI |
| **Offline / Air-Gap** | Needs Python + local model | OpenAI-centric | Anthropic cloud-only | `AirgapLocal` + local weights |
| **Extensibility** | `MCP`, `ACP`, `.vibe/agents/` | `MCP`, `AGENTS.md` | `MCP`, `ACP`, `SKILL.md` | `MCP`, `ACP`, `SKILL.md`, `WASI 0.3` |
| **Local Sandbox** | Unverified CLI `--sandbox` | `Landlock` / Seatbelt | Shell-only `bwrap`/Seatbelt | Uniform `srx-sandbox` + `Cedar` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Mistral / Devstral User** | Run Mistral coding loops inside their preferred ADE. | Hybrid Python backend lacks verified local sandboxing. | Low; native `vibe-acp` works cleanly over `stdio`. | Drop-in `ACP` `Interop` wrapped in `srx-sandbox` + `Cedar`. |
| **TUI Systems Engineer** | Drive responsive terminal coding UI over remote SSH. | Python backend adds install/runtime friction on servers. | Low; `Ratatui` mental model matches `srx-tui`. | Single static pure-Rust `srxd` + `srx-tui` stack. |
| **Enterprise Security Lead** | Confine every coding-agent subprocess uniformly. | Unverified `--sandbox` claims fail compliance reviews. | Low when wrapped out-of-process. | Fail-closed `srx-sandbox` capability descriptors. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local MCP server registers conflicting tool names. | `[[mcp_servers]]` tool-level permissions in `config.toml`. | Needs `TrustRank` tagging on external tool descriptions. |
| **Tampering** | Untrusted `.vibe/agents/` TOML widens tool rights on open. | Approval mode defaults (`ask`). | Repo-local agent configs must never weaken `UserGlobal` policy. |
| **Repudiation** | `auto-approve` runs shell commands with no signed receipt. | Session history / rewind logs. | Needs append-only hash-chained `srx-audit.db`. |
| **Information Disclosure** | Python worker reads host API keys from `environ`. | External `ACP` wrapper can strip env vars. | Host credential-injecting egress proxy missing upstream. |
| **Denial of Service** | Unbounded subagent/MCP loop burns API budget. | `/compact` trims token growth. | Needs persistent SQLite 5-breaker cost caps. |
| **Elevation of Privilege** | `--sandbox workspace-write` fails to block host FS writes. | Cloud sandboxes on web tier. | Local kernel enforcement requires `srx-sandbox` wrapper. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unverified local `--sandbox` gap** | High | Medium | Host FS write outside workspace | `srx-sandbox` wrapper probe | Always wrap `vibe-acp` inside `srx-sandbox`. |
| **Missing Python/`uv` on host** | Low | High | Optional `Interop` unavailable | `srx doctor` check | Fall back cleanly to native `srx-agent`. |
| **NDJSON-RPC desync on stderr noise** | Medium | Medium | Broken `ACP` turn framing | Frame parser error log | Isolate stdout/stderr; restart subprocess cleanly. |
| **Runaway `auto-approve` tool loop** | High | Medium | Unwanted edits or token burn | Turn/cost watchdog | Enforce `Cedar` gates and 5-breaker caps. |
| **Untrusted repo `.vibe/agents/` override** | Medium | Medium | Altered subagent instructions | Workspace trust check | Treat repo configs as `RepoUnverified`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Mistral `Devstral` developers, SSH terminal users, and IDE/ACP adopters (`Zed`, `VS Code`) who seek multi-surface agent coding loops. |
| **Positioning & Messaging** | Mistral AI's `Apache-2.0` agent suite (`mistralai/mistral-vibe`, `v3.2.7`) that pairs a Python core (`vibe/core/`) with a `Ratatui` Rust TUI (`vibe-rs`). |
| **Distribution & Acquisition Channels** | GitHub (`5,692` stars), `docs.mistral.ai`, `vibe-acp` entrypoint, Vibe Desktop (macOS/Windows), VS Code extension, and Vibe Code Web. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` client and server (`$0`). It drives Mistral `Devstral` API usage and hosted Vibe Code Web (`Undisclosed` tier pricing). |
| **Sales Motion & Adoption Loop** | Developers adopt `vibe-rs` CLI/TUI or `vibe-acp` in Zed/VS Code with `.vibe/agents/` TOML subagents, then scale into Vibe Code Web. |
| **Ecosystem, Partnerships & Moats** | Native `MCP` (`[[mcp_servers]]`) and `ACP` (`vibe-acp`) openness, clean NDJSON-RPC 2.0 `stdio` split, and close `Devstral` model tuning. |
| **Retention, Expansion & Risks** | Hybrid `~73%` Python backend blocks single-binary distribution, local `--sandbox` kernel confinement lacks verification, and community `mistral-vibe-rs` forks compete. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Attach `vibe-acp` (`vibe/acp/entrypoint.py`) strictly as an optional BYO-subscription `ACP` `Interop` escape hatch inside `srx-sandbox` and `AgentPolicyGate`.
* **Zero-lock-in land-and-expand:** Keep existing `.vibe/agents/` and `[[mcp_servers]]` workflows behind `Cedar` policies and 5-breaker caps. Transition default runs to 100% pure-Rust `srxd`, `srx-agent`, `srx-pty`, and `srx-tui` (`Ratatui`).
* **Boundary messaging:** Keep Python and `uv` outside Sharbh release binaries and deliver verified `Landlock`/`seccompiler`/Seatbelt/microVM isolation beyond unverified `--sandbox` flags.

---

## How Sharbh Surpasses or Uses This

### What Makes Mistral Vibe Effective Today

* Clean `Apache-2.0` reference for a `Ratatui` + `Crossterm` thin-client TUI (`vibe-rs`) speaking NDJSON-RPC 2.0 over `stdio`, with native `MCP`, `ACP` (`vibe-acp`), and TOML read-only `explore` subagents.

### How Sharbh Outperforms or Uses It

* **Optional BYO `Interop` escape hatch:** Attaches `vibe-acp` (`vibe/acp/entrypoint.py`) out of process behind `srx-sandbox` and `AgentPolicyGate`, keeping Python completely outside Sharbh's core binary.
* **Pure-Rust frontend *and* backend:** Matches `vibe-rs`'s `Ratatui` SSH/CLI baseline while keeping `srxd`, `srx-agent`, and `srx-pty` 100% pure Rust with verified `Landlock`/`seccompiler`/microVM sandboxing.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a Python orchestration runtime behind a Rust terminal frontend.
* Trusting unverified local CLI `--sandbox` flags without real OS kernel confinement.

---

## Primary Sources

* [mistralai/mistral-vibe GitHub repository](https://github.com/mistralai/mistral-vibe)
* [Mistral AI Documentation](https://docs.mistral.ai/)
* [Mistral Vibe Releases (`v3.2.7`)](https://github.com/mistralai/mistral-vibe/releases)

---

## Cross-References

* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
