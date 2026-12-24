# Kimi Code CLI

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [MoonshotAI/kimi-cli](https://github.com/MoonshotAI/kimi-cli) (archived `2026-09-22`; successor: `MoonshotAI/kimi-code`, `@moonshot-ai/kimi-code`)
* **Access & License:** Open-source, **Apache-2.0** (archived `MoonshotAI/kimi-cli` snapshot verified via GitHub SPDX API)
* **Language / Stack:** Legacy `kimi-cli` built in **Python** (`uv tool`, archived); active successor `kimi-code` rebuilt with standalone compiled binaries and Node.js/TypeScript packaging
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kimi Code CLI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `MoonshotAI/kimi-cli` | SPDX `Apache-2.0` | release `1.52.0` | stars `11,373` | pushed `2026-09-22` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Legacy Python `kimi-cli` (archived) replaced by `kimi-code` (`npm install -g @moonshot-ai/kimi-code` or standalone installer). |
| **TUI** | Full | Interactive terminal session UI with streaming tool calls and slash commands (`/login`). |
| **Desktop GUI** | Partial | Companion desktop wrapper offered around Kimi Code workflows. |
| **IDE** | Full | Native `kimi acp` server integrates with Zed, JetBrains, and VS Code extensions. |
| **Web** | Partial | Companion web session interface outside core CLI runtime. |
| **Mobile** | None | No official mobile coding IDE. |
| **Tablet** | None | No official tablet coding IDE. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **ACP mode command:** `kimi acp` launches the stdio Agent Client Protocol endpoint for IDE/ADE attachment.
* **Legacy config migration:** `kimi migrate` imports saved `MCP` configs from `~/.kimi/` when upgrading off archived `kimi-cli`.
* **Auth reset note:** Migration intentionally skips stored login tokens, requiring explicit `/login` re-authorization in `kimi-code`.
* **Deprecated install path:** `uv tool uninstall kimi-cli` removes the archived Python package before installing `@moonshot-ai/kimi-code`.

---

## Core Concepts & Technical Mechanisms

Kimi Code CLI connects terminal coding workflows, `ACP` editor attachment, and `MCP` tool servers around `Kimi` long-context models. The original `Python` `MoonshotAI/kimi-cli` (`1.52.0`) was archived on `2026-09-22` and superseded by `MoonshotAI/kimi-code`.

* **Archived `Python` predecessor (`kimi-cli`):** Distributed via `uv tool install kimi-cli`; now read-only and deprecated in favor of `kimi-code` (`@moonshot-ai/kimi-code`).
* **Migration command (`kimi migrate`):** Scans legacy `~/.kimi/` settings to carry over saved `MCP` definitions while requiring fresh `/login` re-auth.
* **Native `ACP` server mode (`kimi acp`):** Runs as a `stdio` background agent server for compatible editors and ADEs (`Zed`, `JetBrains`, Sharbh).
* **`MCP` tool hosting:** Attaches external `MCP` servers for repository actions, APIs, and custom tooling.
* **Scoped subagents:** Splits exploration and execution across subagent turns inside long-context (`1M+` token) model workflows.
* **Multi-provider successor (`kimi-code`):** Expanded beyond `Kimi`-only endpoints to support `OpenAI`, `Anthropic`, and `Gemini` API routing with faster startup.
* **Multi-surface ecosystem:** Spans `CLI`, `TUI`, desktop wrapper, web interface, and `IDE` extensions (`VS Code` and `ACP`).
* **Standalone + `npm` distribution:** Replaces legacy `uv tool` `Python` packaging with compiled binaries and `@moonshot-ai/kimi-code`.
* **Explicit `egress_tier` control:** Out-of-process `Interop` runs behind Sharbh's host egress proxy rather than uncontrolled ambient network access.
* **Indexed alternative (`srx-index`):** Native Sharbh replaces brute-force `1M+` token dumps with `FTS5`/`BM25` slicing, lossless `CAS`, and KV-cache prefix pinning.

```mermaid
flowchart LR
  User["BYO-Subscription User"] --> Gate["srx-sandbox + AgentPolicyGate (Cedar)"]
  Gate --> ACP["stdio ACP Escape Hatch (kimi acp)"]
  ACP --> CLI["External kimi-code (or Archived kimi-cli)"]
  CLI --> Proxy["Host Egress Proxy (egress_tier Control)"]
  Alt["Native Sharbh srx-agent + srx-llm"] --> Direct["Compatible Kimi / Local Open-Weight API"]
```

---

## Release Notes and Feature Evolution

* **`MoonshotAI/kimi-cli` `1.52.0` (`11,373` stars, archived `2026-09-22`):** Final `Apache-2.0` `Python` (`uv tool`) release; frozen read-only.
* **Successor `MoonshotAI/kimi-code` (`@moonshot-ai/kimi-code`):** Replaced `Python` with compiled binaries/`Node.js`, added multi-provider routing (`OpenAI`/`Anthropic`/`Gemini`), `kimi migrate`, and native `kimi acp`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** via `kimi acp` only; native `srx-agent` handles `Kimi` APIs directly.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `kimi acp` | `ACP` mode | Stdio `ACP` server for IDE/ADE attach | Out-of-process `Interop` behind `Cedar` |
| `kimi migrate` | Upgrade | Migrates `~/.kimi/` `MCP` configs | Explicit one-time user migration |
| `/login` | Auth | Fresh auth required post-migrate | OS keychain in `srx-llm` |
| `uv tool uninstall kimi-cli` | Cleanup | Removes archived `Python` package | Zero `Python` embedded in `srxd` |
| `@moonshot-ai/kimi-code` | Install | Successor CLI package | Optional user-installed binary |

---

## Developer Workflow Analysis

1. **Upgrade off archive:** User removes archived `kimi-cli` (`uv tool uninstall kimi-cli`), installs `@moonshot-ai/kimi-code`, runs `kimi migrate`, and re-authenticates via `/login`.
2. **Optional `ACP` attach:** Sharbh spawns user-installed `kimi acp` strictly out-of-process behind `srx-sandbox`, `AgentPolicyGate`, and the host egress proxy.
3. **Native default:** Standard Sharbh sessions call `Kimi`-compatible APIs or local open-weight models directly through `srx-agent` + `srx-llm`.
4. **Control token burn:** `srx-index` serves `FTS5`/`BM25` slices and lossless `CAS` rather than dumping `1M+` raw tokens per turn.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `11,373` GitHub stars, release `1.52.0`, pushed `2026-09-22`, status `ARCHIVED`, SPDX license `Apache-2.0` (`MoonshotAI/kimi-cli`).
* **Context target:** Designed around `1M+` token context workflows for repository-wide exploration.
* **Benchmark note:** Sharbh contains no measured startup or token-cost comparison between archived Python `kimi-cli`, successor `kimi-code`, and native pure-Rust `srx-agent` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Archived upstream repo (pain point):** `MoonshotAI/kimi-cli` is read-only since `2026-09-22` — referencing or pinning it without noting `kimi-code` causes stale installs and missing fixes.
* **External runtime weight:** Legacy `Python`/`uv` and successor `Node.js`/standalone distributions cannot link inside Sharbh's pure-Rust Cargo graph.
* **Missing native kernel sandbox:** Relies on external wrappers for `Landlock`, `seccomp`, or microVM isolation rather than built-in ADE confinement.
* **Long-context cost burn (pain point):** Feeding `1M+` raw tokens without `CAS` slicing, `FTS5` retrieval, or KV-cache prefix pinning inflates latency and API bills.
* **No Task DAG or blind oracle:** Lacks Sharbh's CoW worktree DAG, `Refinery` merge queue, and `srx-oracle` holdout verification.
* **CVEs and advisories:** Archived `kimi-cli` receives zero patches after `2026-09-22`; users must move to `kimi-code` or native `srx-agent`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Permissive `Apache-2.0` CLI lineage (`11,373` stars); native `kimi acp` and `MCP` support; multi-provider successor (`kimi-code`) with smooth `kimi migrate`. |
| **Weaknesses** | Legacy `kimi-cli` archived (`2026-09-22`); external `Python`/`Node.js` packaging; no built-in kernel sandbox; `1M+` context cost burn without slicing. |
| **Opportunities** | Supporting `kimi acp` strictly as an opt-in `BYO` escape hatch while native `srx-agent` handles `Kimi` APIs with `FTS5`/`CAS` slicing. |
| **Threats** | Stale archived `kimi-cli` installs missing fixes and runaway API bills from unindexed `1M+` token prompts. |

### Strategic Takeaways

* **SO:** Call `Kimi`-compatible APIs directly from `srx-agent` + `srx-llm` with `FTS5`/`BM25` slicing, lossless `CAS`, and KV-cache pinning (`FF-AGT-003`).
* **WO:** Attach user-installed `kimi-code` via `stdio` `kimi acp` strictly behind `srx-sandbox`, `AgentPolicyGate`, and the host egress proxy.
* **ST:** Never pin or embed archived `MoonshotAI/kimi-cli` (`Python`) inside Sharbh (`ADR-0001`, `ADR-0006`).
* **WT:** Cap runaway long-context spend using `5` persistent SQLite circuit breakers in `srx-kernel.db`.

---

## Competitive Positioning and TCO

| Dimension | `kimi-cli` (Archived) | `kimi-code` (`ACP` `Interop`) | `Sharbh` (`srx-agent` + `srx-llm`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (frozen) | User `BYO` / subscription | `MIT` core (`$0` + `BYOK`) | Zero lock-in |
| **Idle Footprint** | `Python` `uv tool` | External CLI proc | `<50 MB` local `srxd` | Single daemon |
| **Offline / Air-Gap** | `0%` cloud-centric | Multi-provider optional | Full `AirgapLocal` default | Local-first |
| **Context Efficiency** | Raw `1M+` dump | Raw long-context | `FTS5`/`BM25` + `CAS` | Low token cost |
| **Sharbh Status** | Avoid (archived) | Optional `Interop` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Kimi Subscription Dev** | Reuse `kimi-code` inside Sharbh. | Legacy `kimi-cli` archived Sep 2026. | Low (`kimi migrate` + `/login`). | Sandboxed `kimi acp` `Interop`. |
| **Cost-Focused Eng** | Avoid `1M+` raw token bills. | Unindexed context inflates spend. | Zero; automatic slicing. | `srx-index` `FTS5` + `CAS`. |
| **Security Engineer** | Confine CLI agent network/disk. | No built-in kernel sandbox. | Zero; fail-closed wrapper. | `srx-sandbox` + egress proxy. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Stale `~/.kimi/` token reused after migrate. | `kimi migrate` resets auth. | Force `/login` + OS keychain. |
| **Tampering** | Unconfined CLI edits outside task worktree. | None in bare CLI. | CoW worktree + `srx-sandbox` jail. |
| **Repudiation** | Disputed edit during `kimi acp` session. | `ACP` stdio stream. | Hash-chained `srx-audit.db` receipts. |
| **Information Disclosure** | `1M+` prompt sends unrelated secrets offsite. | Manual scoping. | `FTS5` slicing + `srx-redact` proxy. |
| **Denial of Service** | Unbounded long-context turn drains quota. | Manual abort. | `5` persistent SQLite circuit breakers. |
| **Elevation of Privilege** | Archived `kimi-cli` dependency exploited. | Archive warning (`2026-09-22`). | Exclude archived `Python` package. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Pinned archived `kimi-cli` unpatched** | High | High | Missing fixes / stale API | Archive status | Upgrade to `kimi-code` or `srx-agent`. |
| **Runaway `1M+` token cost spike** | High | High | Rapid API spend drain | Cost ledger alert | Enable `FTS5`/`CAS` + circuit breakers. |
| **Unsandboxed CLI tool call** | Critical | Medium | Host file/secret loss | Post-run diff | Enforce `srx-sandbox` + `Cedar`. |
| **Auth failure after `kimi migrate`** | Low | High | Interrupted workflow | Auth error | Prompt explicit `/login` re-auth. |
| **`ACP` schema drift on CLI update** | Medium | Medium | Attach failure | Protocol error | Fall back to native `srx-agent`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Developers who hold Kimi subscriptions and multi-provider terminal coding users who explore `1M+` long-context repo tasks inside `Zed`, `JetBrains`, `VS Code`, or `CLI`. |
| **Positioning & Messaging** | Long-context (`1M+` tokens) coding CLI ecosystem that transitions from archived `Apache-2.0` Python `kimi-cli` (`1.52.0`) to compiled/`Node.js` `kimi-code` with `kimi acp`. |
| **Distribution & Acquisition Channels** | Legacy GitHub traction (`MoonshotAI/kimi-cli`, `11,373` stars, archived `2026-09-22`), `@moonshot-ai/kimi-code` npm and standalone installers, `code.kimi.com`, and `IDE` `ACP` extensions. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` CLI lineage (`$0` tool install). Model access monetizes via user `Kimi` subscriptions or `OpenAI`/`Anthropic`/`Gemini` API keys (`Undisclosed` exact plan rates). |
| **Sales Motion & Adoption Loop** | Friction-reducing upgrade path: uninstall legacy `uv tool` `kimi-cli`, install `@moonshot-ai/kimi-code`, run `kimi migrate` for `~/.kimi/` `MCP` configs, and re-auth via `/login`. |
| **Ecosystem, Partnerships & Moats** | Native `kimi acp` stdio bridge, `MCP` server support, scoped subagents, and multi-provider support (`OpenAI`, `Anthropic`, `Gemini`) retain Kimi subscribers across editors. |
| **Retention, Expansion & Risks** | Long-context workflows and `MCP` configs drive reuse. Risks include unpatched archived `kimi-cli` installs, `1M+` raw token bill spikes, and absent kernel sandboxing. |

### Sharbh Counter-GTM Playbook

* Support user-installed `kimi-code` strictly as an optional `BYO`-subscription `Interop` bridge over `stdio` `kimi acp` (`FF-AGT-003`). Block archived `MoonshotAI/kimi-cli` (`Python`) from Sharbh dependency graphs (`ADR-0001`, `ADR-0006`).
* Give users zero-lock-in efficiency from day one: native `srx-agent` + `srx-llm` call Kimi-compatible APIs or local weights directly. `srx-index` (`FTS5`/`BM25`, lossless `CAS`, KV-cache prefix pinning) replaces expensive `1M+` token dumps (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).
* Keep external vendor CLIs optional and confined behind `srx-sandbox`, `AgentPolicyGate` (`Cedar`), `srx-redact`, and `5` persistent SQLite cost circuit breakers in `srx-kernel.db` (`ADR-0004`, `ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `Apache-2.0` CLI lineage implementing open **`ACP`** (`kimi acp`), **`MCP`**, and scoped subagent primitives cleanly.
* Smooth `kimi migrate` path transitioning archived Python `kimi-cli` users to faster `kimi-code`.

### How Sharbh Outperforms or Uses It

* **Optional BYO-subscription `Interop`:** Attaches user-installed `kimi-code` out-of-process over `stdio` `ACP` behind `srx-sandbox`, `AgentPolicyGate`, and the host egress proxy (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-AGT-003`).
* **Pure-Rust primary runtime:** Calls Kimi-compatible APIs or local open-weight models directly from `srx-agent` and `srx-llm` with `Cedar` policies, CoW worktrees, and `srx-oracle` verification (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Token discipline:** Replaces brute-force `1M+` context dumps with `srx-index` `FTS5`/`BM25` slicing, lossless `CAS`, and KV-cache prefix pinning (`ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No archived Python (`kimi-cli`) or Node.js (`kimi-code`) vendor CLI embedded inside Sharbh's `Apache-2.0` core.
* No unbounded CLI tool execution lacking kernel-level `Landlock`/`seccomp`/microVM confinement.
* No brute-force `1M+` context consumption replacing indexed retrieval and lossless `CAS`.

---

## Primary Sources

* [MoonshotAI/kimi-cli archived GitHub repository](https://github.com/MoonshotAI/kimi-cli)
* [Kimi Code CLI documentation](https://code.kimi.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
