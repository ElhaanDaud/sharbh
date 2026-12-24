# Codex CLI (`openai/codex`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [openai/codex](https://github.com/openai/codex) | [openai.com/codex](https://openai.com/codex/)
* **Access & License:** Open-source, **Apache-2.0** (hosted OpenAI API/ChatGPT subscription terms are proprietary)
* **Language / Stack:** **Rust** (`codex-rs` workspace, `Ratatui` TUI, `tokio`, `codex-app-server` JSON-RPC 2.0, `bwrap`+`Landlock` / `Seatbelt`)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openai/codex` | SPDX `Apache-2.0` | release `rust-v0.180.0` | stars `139,798` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Interactive and headless (`codex exec`) pure-Rust binary with pre-built static ARM64/x86_64 builds. |
| **TUI** | Full | `Ratatui` terminal UI with Vim-style navigation, text-yank motions, and streaming diffs. |
| **Desktop GUI** | Companion | Proprietary OpenAI Codex Desktop App connects via `codex-app-server` JSON-RPC 2.0. |
| **IDE** | Companion | VS Code and IDE extensions attach to the same `codex-app-server` backend over stdio/sockets. |
| **Web** | Companion | Codex Cloud executes asynchronous tasks remotely; cloud threads reconnect from `rust-v0.179.x`. |
| **Mobile** | None | No native mobile client in `openai/codex`. |
| **Tablet** | None | No native tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Trust and sandbox flags:** `--trust` gates project-level config loading in `codex exec`; `sandbox_mode` selects `read-only`, `workspace-write`, or `danger-full-access`.
* **App-server mode:** `codex app-server` exposes bidirectional JSON-RPC 2.0 over `stdio`, Unix sockets, or WebSockets to decouple client UIs from `codex-core`.
* **Voice session sleep handling:** `rust-v0.179.x` prevents macOS and Linux system sleep automatically during active voice sessions.
* **Model defaults:** Routes standard coding loops to GPT-6.1 *Sol* and reserves heavier reasoning tasks for GPT-6 *Astra*.

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust rewrite (`codex-rs`):** Replaced the original Node/TypeScript CLI prototype with a multi-crate Rust workspace separating `Ratatui` presentation, `codex-core` orchestration, model SSE streaming, and OS sandboxing.
* **Monotonic context invariance:** Organizes execution into `Thread -> Session -> Turn -> Step` scopes and keeps prompt history strictly append-only to preserve provider KV-cache prefixes across multi-turn coding loops.
* **Two-axis safety model:** Separates **sandbox boundaries** (what OS resources the child command can touch) from **approval policy** (when the user must confirm actions). Retrying a failed sandboxed command without restrictions triggers a mandatory secondary approval prompt.
* **Native OS kernel confinement:** Confines Linux execution with **Bubblewrap (`bwrap`)** namespaces plus **Landlock LSM**, and confines macOS execution with Apple **Seatbelt (`.sbpl`)** profiles — zero Docker daemon required.
* **Bidirectional `codex-app-server`:** Unifies CLI, VS Code, and desktop frontends over one JSON-RPC 2.0 wire protocol so every surface shares identical turn semantics, approvals, and tool execution.
* **Native MCP client:** Connects to external stdio and HTTP MCP servers with OAuth credential handling and subprocess isolation.
* **Project instructions (`AGENTS.md`):** Reads hierarchical `AGENTS.md` files alongside repository trust gates before loading project hooks or MCP configs.
* **Config schema and trust gating:** Reads `~/.codex/config.toml` and trusted `.codex/config.toml` (only after explicit trust or `--trust` in `codex exec`), rejecting obsolete `on-failure` and `untrusted` keys strictly.
* **Granular safety enums:** Combines `sandbox_mode` (`read-only`, `workspace-write`, `external-sandbox`, `danger-full-access`) with independent `approval_policy` (`on-request`, `never`, `granular`) and `[sandbox_workspace_write]` controls (`network_access`, `writable_roots`).
* **Model routing and UX features:** Targets GPT-6.1 *Sol* and GPT-6 *Astra*, provides `Ctrl+X o` sidebar toggles, Vim transcript motions, Codex Cloud thread reconnect, and sleep prevention during active voice sessions.

```mermaid
flowchart LR
    Tui["Ratatui TUI / codex exec"] --> Core["codex-core (Thread / Turn / Step)"]
    Ide["VS Code / Codex App"] --> Rpc["codex-app-server (JSON-RPC 2.0)"]
    Rpc --> Core
    Core --> Llm["SSE Model Client (Append-Only Cache)"]
    Core --> Box["OS Sandbox (bwrap + Landlock / Seatbelt)"]
    Core --> Mcp["MCP Subprocess Client"]
```

---

## Release Notes and Feature Evolution

* **`rust-v0.179.0` (Dec 2026):** Added `Ctrl+X` then `o` shortcut to toggle sidebars, improved multi-line transcript expansion and Vim-style transcript navigation, reconnected Codex Cloud threads cleanly, prevented macOS/Linux system sleep during voice sessions, and enforced explicit secondary approval before retrying a failed command outside the sandbox.
* **Schema cleanup (2026):** Replaced legacy `on-failure` approval alias with `on-request` and phased out obsolete `untrusted` config keys with strict validator errors.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config file precedence:** User `~/.codex/config.toml` (`%USERPROFILE%\.codex\config.toml` on Windows) plus trusted repository `.codex/config.toml` (loaded only after explicit trust or `--trust` in `codex exec`).
* **`sandbox_mode` (technical OS boundary):**
  * `read-only`: blocks disk writes; `network_access = false` by default.
  * `workspace-write` (recommended default): permits writes strictly inside workspace and temp dirs; `[sandbox_workspace_write]` configures `network_access = false` and `writable_roots = []`.
  * `external-sandbox`: delegates isolation to an outer container or VM.
  * `danger-full-access`: disables OS confinement (ephemeral containers/CI only).
* **`approval_policy` (human confirmation gate, independent from `sandbox_mode`):**
  * `on-request` (default): runs sandbox-allowed actions automatically, prompts on out-of-bounds or network requests.
  * `never`: disables prompts; out-of-bounds actions fail closed under sandbox limits.
  * `granular`: prompts on selected categories while rejecting others.
* **Keybindings:** `Ctrl+X` then `o` hides/shows TUI sidebars; Vim motions navigate and yank transcript lines.

---

## Developer Workflow Analysis

1. **Trusted repo launch:** Developer launches `codex` inside a repository (or `codex exec --trust` in CI) so `.codex/config.toml` and `AGENTS.md` load safely.
2. **Everyday edit loop:** Under `workspace-write` + `on-request`, Codex runs tests and edits inside the repo without noisy confirmations while pausing on network or out-of-bounds calls.
3. **Escalation safety check:** When a command fails inside the sandbox, retrying unsandboxed forces a separate explicit human approval.
4. **Transcript inspection:** Developer navigates multi-line tool traces with Vim keys and toggles sidebars via `Ctrl+X o`.
5. **Surface hand-off:** Developer attaches VS Code or Codex Desktop App to `codex app-server` or reconnects Codex Cloud threads.

---

## Empirical Metrics and Benchmarks

* **KV-cache efficiency:** Append-only monotonic history design targets `97%+` prompt KV-cache hit rates across multi-turn tool sessions.
* **Adoption and velocity:** `139,250` GitHub stars (`openai/codex`, `rust-v0.179.0`, pushed `2026-12-20`).
* **Idle RSS and cold start:** Exact idle RSS and `exec` startup latency vs. Sharbh `srxd` + `srx-agent` remain `Unmeasured` inside Sharbh's CI harness until Checkpoint `0B`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Strong OS-level confinement for agent shell commands (`bwrap` + `Landlock` on Linux, `Seatbelt` `.sbpl` on macOS). Default modes separate `read-only` from `workspace-write` and `danger-full-access`.
* **Disclosed CVE (`CVE-2026-19592`):** Git metadata collection executed repository-local `core.fsmonitor` helper hooks outside the command sandbox with user privileges. Mitigated by requiring explicit `--trust` before loading project configs in `codex exec` and hardening Git monitoring calls.
* **MCP server evolution (pain point):** Shifted away from running the CLI itself as a nested MCP server daemon toward direct subprocess invocation after OAuth and credential race bugs.
* **Single-session scope (pain point):** Focuses on one interactive thread per CLI invocation rather than a local multi-worktree Task DAG orchestrator, `Refinery` merge queue, or blind `srx-oracle` verification harness.
* **Vendor model alignment (pain point):** Defaults and prompt tuning optimize for OpenAI endpoints; local quantized inference routing (`llama-server`, `mlx-lm`, `mistral.rs`) is secondary.

---

## Architectural Trade-offs and Limitations

* **No multi-worktree DAG or merge queue:** Leaves parallel CoW worktree lifecycle, single-lease claiming, and sequential verify-before-merge queues to external orchestrators.
* **No formal policy engine:** Relies on three coarse `sandbox_mode` presets plus interactive prompts instead of Z3-analyzable `Cedar` policies and host credential-injecting egress proxies.
* **Git helper blind spot lesson:** Shows that *every* subprocess (including metadata readers like `git status`) must run inside the sandbox or strip executable repo hooks (`core.fsmonitor`).
* **No blind holdout oracle:** Self-checks run inside the same workspace where the agent writes code.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pure-Rust `codex-rs` workspace (`Apache-2.0`, `139,250` stars, active `rust-v0.179.0`); native zero-Docker OS sandboxing (`bwrap`+`Landlock` Linux, `Seatbelt` `.sbpl` macOS); decoupled `codex-app-server` JSON-RPC 2.0 protocol; monotonic append-only history targeting `97%+` KV-cache hit rates; clean two-axis `sandbox_mode` vs `approval_policy` design. |
| **Weaknesses** | Single-thread CLI scope (zero local multi-worktree DAG, `Refinery` merge queue, or blind `srx-oracle`); coarse 3-mode sandbox presets instead of Z3-checked `Cedar` rules; `CVE-2026-19592` exposed unconfined `core.fsmonitor` Git helper hook execution; defaults tuned strictly for OpenAI endpoints; exact idle RSS `Unmeasured` in Sharbh CI; no native mobile client. |
| **Opportunities** | Strong developer preference for `Apache-2.0` pure-Rust coding agents; clean-room adoption of monotonic KV-cache invariance, two-axis safety separation, and `app-server` JSON-RPC separation inside Sharbh. |
| **Threats** | Rapid competition from Claude Code, OpenCode, and Cursor; vendor-alignment tension when enterprises demand local quantized weights (`llama-server`, `mlx-lm`, `mistral.rs`); ongoing discovery of auxiliary helper escapes (`git`, formatters, MCP subprocesses) outside shell wrappers. |

### Strategic Takeaways

* **SO:** Match Codex CLI's pure-Rust speed, monotonic KV-cache invariance, and zero-Docker `Landlock`/`Seatbelt` baseline inside `srx-agent` and `srx-sandbox`.
* **WO:** Add multi-worktree CoW orchestration, `Refinery` merge queue, vendor-neutral local LLM routing, and blind `srx-oracle` verification.
* **ST:** Close `CVE-2026-19592`-class helper blind spots by stripping repo Git hooks (`GIT_CONFIG_NOSYSTEM=1`, empty hooks path) and gating every tool with `Cedar`+Z3.
* **WT:** Keep optional `ByoProxyInjected` ACP interop for existing Codex subscribers without coupling Sharbh's core to OpenAI defaults.

---

## Competitive Positioning and TCO

| Dimension | Codex CLI (`openai/codex`) | Direct Category Rivals (`Claude Code`, `OpenCode`, `Gemini CLI`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `Apache-2.0` CLI; OpenAI API / ChatGPT tiers (`Undisclosed`) | Claude proprietary (`Undisclosed`); OpenCode/Gemini OSS + API | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | `Unmeasured` (pure Rust `codex-rs` + `Ratatui`) | Claude Bun (`Unmeasured`); OpenCode TS/Bun (`Unmeasured`) | `<50 MB` `srxd` + `<40 MB` `srx-agent` target |
| **Offline / Air-Gap** | Local sandbox works offline; primary inference targets OpenAI API | OpenCode supports local endpoints; Claude requires cloud API | `AirgapLocal` default + local weights |
| **Extensibility** | `AGENTS.md`, `MCP` subprocesses, `codex-app-server` JSON-RPC 2.0 | `CLAUDE.md`/`SKILL.md`, MCP, ACP | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | `Apache-2.0` CLI (hosted API/app proprietary) | OpenCode `MIT`; Claude Code proprietary | `MIT` core + `Cedar` + `srx-audit.db` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Terminal Engineer** | Run fast sandboxed coding sessions with Vim navigation and low overhead. | Single-session CLI lacks multi-worktree DAG, `Refinery`, and IDE editor. | `~/.codex/config.toml`, `AGENTS.md`, and OpenAI subscription habits. | Shared `AGENTS.md`, `<50 MB` `srxd`, native `srx-editor`, and CoW worktrees. |
| **CI / Headless Operator** | Execute deterministic non-interactive `codex exec` runs safely. | `CVE-2026-19592` required `--trust`; no blind holdout oracle. | CI wrappers around `codex exec` and `approval_policy = "never"`. | `srx-oracle` blind verification + `Cedar` deny-wins + fail-closed Git helpers. |
| **Multi-Model Team** | Route simple loops to local weights and complex tasks to frontier APIs. | Defaults align to GPT-6.1 *Sol* / GPT-6 *Astra* rather than local engines. | OpenAI enterprise billing and Codex Cloud thread workflows. | Vendor-neutral `srx-llm` + local `mistral.rs`/`llama-server`/`mlx-lm` routing. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious MCP server or rogue local client connects to `codex-app-server`. | Direct subprocess MCP model; `--trust` gates project config loading. | Shared-UID local sockets still need capability tokens. |
| **Tampering** | Repository `.git/config` injects `core.fsmonitor` helper (`CVE-2026-19592`). | Hardened Git monitoring calls and mandatory `--trust` in `codex exec`. | Auxiliary non-shell helpers remain a recurring bypass class. |
| **Repudiation** | Headless `codex exec` runs under `approval_policy = "never"` without signed proof. | Append-only thread history (`Thread -> Session -> Turn -> Step`). | No cryptographic `prev_row_hash` chain (`srx-audit.db`). |
| **Information Disclosure** | Secret leaks during MCP OAuth or network-enabled sandbox run. | `network_access = false` default in `read-only` and `workspace-write`. | No host credential-injecting proxy isolating keys from child env. |
| **Denial of Service** | Unbounded retries or long voice session drains laptop battery/API budget. | `97%+` KV-cache append-only ordering; sleep prevention during voice. | No local `5`-breaker SQLite cost/fault guard. |
| **Elevation of Privilege** | Failed sandbox command retried with `danger-full-access`. | Mandatory secondary explicit human approval before unsandboxed retry. | Coarse 3-mode presets lack fine-grained `Cedar` capability limits. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Git `core.fsmonitor` sandbox bypass** | Critical | Low | Host user code execution | Security advisory / trust gate | Upgrade past `CVE-2026-19592` fix; require `--trust`. |
| **Deprecated config key error** | Low | Medium | CLI startup failure | Strict TOML validator (`on-failure`/`untrusted`) | Migrate to `on-request` in `config.toml`. |
| **MCP OAuth/credential race** | Medium | Medium | Broken external tool calls | Tool auth failure log | Direct subprocess invocation + manual re-auth. |
| **Codex Cloud thread disconnect** | Low | Medium | Remote async run visibility | Network timeout | Reconnect thread cleanly (`rust-v0.179.x`). |
| **Unsandboxed retry approval error** | High | Low | Host filesystem writes | Secondary human approval gate | Restore via Git/worktree manually (no `HolisticCheckpoint`). |
| **OpenAI API outage or quota limit** | High | Medium | Session stall | HTTP rate-limit/error | Wait for quota reset or switch manually to local endpoint. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and engineering teams that use OpenAI API or ChatGPT subscriptions. Targets terminal-first builders and CI operators who run `codex exec` jobs. |
| **Positioning & Messaging** | Pure-Rust, zero-Docker coding CLI with native `bwrap`/`Landlock` and `Seatbelt` sandboxing. Pairs monotonic KV-cache history with `codex-app-server` JSON-RPC 2.0 across surfaces. |
| **Distribution & Acquisition Channels** | Open-source GitHub repo (`openai/codex`, `139,460` stars, `rust-v0.179.0`), static ARM64/x86_64 binaries, VS Code extensions, proprietary Codex Desktop App, and Codex Cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CLI binary. Monetization flows through proprietary OpenAI API usage and ChatGPT subscription tiers (`Undisclosed` exact tier pricing and ARR). |
| **Sales Motion & Adoption Loop** | Bottom-up CLI install leads to `AGENTS.md` and `~/.codex/config.toml` adoption. Teams expand into VS Code, Codex Desktop App, and Codex Cloud threads. |
| **Ecosystem, Partnerships & Moats** | OpenAI model alignment (GPT-6.1 *Sol*, GPT-6 *Astra*), `97%+` prompt KV-cache target, MCP subprocess support, and cross-surface `codex-app-server` reuse. |
| **Retention, Expansion & Risks** | High stickiness from subscription billing and Codex Cloud threads. Key risks include `CVE-2026-19592`, single-session scope, coarse 3-mode sandboxes, and OpenAI vendor lock-in. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target teams that hit single-session limits, want local quantized weights (`llama-server`, `mlx-lm`, `mistral.rs`), or audit `CVE-2026-19592`-class Git helper gaps.
* **Migration and proof-of-value motion:** Keep existing `AGENTS.md` files and run side-by-side multi-worktree DAG tasks with `srx-agent`, `srx-sandbox`, `srx-vcs`, `srx-oracle`, and `Refinery` under `ADR-0003` and `ADR-0006`.
* **Counter-messaging:** Keep Codex CLI's pure-Rust speed and cache-safe history inside Sharbh's `Apache-2.0` core. Add `Cedar` policies, vendor-neutral `srx-llm`, and optional `ByoProxyInjected` ACP access for OpenAI subscribers.

---

## How Sharbh Surpasses or Uses This

### What Makes Codex CLI Effective Today

* Proves a pure-Rust `Ratatui` coding CLI paired with `bwrap`/`Landlock` + `Seatbelt` confinement delivers fast startup and practical zero-Docker sandboxing.
* Demonstrates append-only monotonic context ordering for `97%+` prompt-cache efficiency and clean `app-server` JSON-RPC decoupling.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `srx-agent` + `Cedar` policy (`ADR-0003`, `ADR-0006`):** Preserves monotonic cache-safe compaction and `Landlock`/`Seatbelt` confinement while adding Z3-analyzable `Cedar` rules, `Tier1MicroVm` option, and a host credential-injecting egress proxy across *every* tool, MCP server, and Git helper (blocking `CVE-2026-19592`-class `core.fsmonitor` escapes).
* **Full ADE + multi-worktree factory:** Adds `srx-editor`, `srx-vcs` CoW worktrees, `srx-kernel` Task DAG IR, `Refinery` merge queue, and blind `srx-oracle` verification.
* **Vendor-neutral local-first routing:** Routes freely across local weights (`srx-llm` over `mistral.rs`, `llama-server`, `mlx-lm`) or any BYOK API with optional `ByoProxyInjected` ACP interop for existing Codex subscriptions. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unconfined auxiliary Git metadata readers trusting repository `.git/config` hooks (`core.fsmonitor`).
* Coarse 3-mode sandbox presets instead of fine-grained `Cedar` capability policies.
* Single-thread CLI scope lacking native worktree orchestration and blind holdouts.

---

## Primary Sources

* [OpenAI Codex GitHub Repository](https://github.com/openai/codex)
* [OpenAI Codex Product Page](https://openai.com/codex/)
* [OpenAI Codex App-Server Guide](https://developers.openai.com)
* [NVD — CVE-2026-19592](https://nvd.nist.gov/vuln/detail/CVE-2026-19592)

---

## Cross-References

* [Claude Code Dossier](../claude-code/README.md)
* [Gemini CLI Dossier](../gemini-cli/README.md)
* [Goose Dossier](../goose/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
