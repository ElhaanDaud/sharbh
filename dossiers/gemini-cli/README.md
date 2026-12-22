# Gemini CLI (`google-gemini/gemini-cli`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) | [geminicli.com](https://geminicli.com)
* **Access & License:** Open-source, **Apache-2.0** (Google Gemini API and account quotas are commercial/proprietary)
* **Language / Stack:** **TypeScript / Node 22** + multi-stage container sandbox + `MCP` client + `ACP` stdio server
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google-gemini/gemini-cli` | SPDX `Apache-2.0` | release `v0.74.1` | stars `110,149` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Interactive and headless CI modes across Stable, Preview, and Nightly channels (`v0.74.1`). |
| **TUI** | Full | Rich terminal chat, diff confirmation, and tool-approval prompts. |
| **Desktop GUI** | None | CLI-first runtime; integrates into editors via `ACP`. |
| **IDE** | Companion | Exposes an `ACP` JSON-RPC 2.0 stdio server consumed by Zed, JetBrains, and VS Code hosts. |
| **Web** | None | No first-party browser IDE in this repository. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Hierarchical context (`GEMINI.md`):** Reads root and nested `GEMINI.md` files for build commands, conventions, and repo rules.
* **Three release tracks:** Ships Stable, Preview, and Nightly channels (`v0.74.x` landed mid-December 2026).
* **Container sandbox toggles:** Runs untrusted commands inside a lean multi-stage **Node 22** container image with `npm`/`npx` omitted by default unless explicitly opted in.
* **Workspace `.env` hardening (`v0.74.0`):** Blocks sensitive proxy/TLS environment variable overrides from leaking via repository `.env` files and requires HTTPS for Google credential providers.

---

## Core Concepts and Technical Mechanisms

* **Long-context agent loop:** Uses Gemini's `1M+` token context window for broad repo reads, tool calling, and checkpointed multi-turn execution inside a TypeScript core loop.
* **Multi-stage container sandbox:** Modernized in `v0.74.0` onto a stripped Node 22 container image without `npm`/`npx` installed by default, shrinking attack surface during autonomous shell calls. Artifact Registry tags superseded images with update-available lifecycle markers.
* **Hardened OAuth and MCP client:** Enforces RFC 8414 issuer checks, strict OAuth origin consistency, fast failure on discovery errors, and cryptographic **SHA-256 consent prompts** before installing extensions or hooks.
* **ACP server (`stdio` JSON-RPC 2.0):** Exposes session lifecycle and explicit session-close cleanup (`v0.73.0+`) so editors such as Zed and JetBrains host Gemini CLI out of process.
* **Recursive shell-wrapper inspection:** Inspects nested shell wrappers and Windows `cmd.exe` quoting (`v0.73.0`) to detect command-substitution bypasses inside policy checks.
* **Bounded web search retries:** `v0.74.0` enforces strict timeouts and immediate retry cancellation on abort to avoid hung headless jobs.
* **Shadow-Git checkpoint store:** Saves snapshots under `~/.gemini/history/<project_hash>` before `write_file` or `replace` calls so `/restore` reverses failed edits and chat turns.
* **Deterministic hook protocol:** Runs `BeforeTool`, `AfterTool`, and `startup` hooks over `stdin`/`stdout` JSON only; exit `0` parses decisions and exit `2` hard-blocks tool calls.
* **Workspace `.env` and HTTPS guards:** Blocks proxy and TLS variable overrides from repository `.env` files and requires HTTPS for Google credential providers (`v0.74.0`).
* **Multi-tier sandbox selection:** Resolves sandbox engine in order from `-s`/`--sandbox`, `GEMINI_SANDBOX`, and `tools.sandbox` (`docker`, `podman`, `sandbox-exec`, `runsc`, `lxc`).

```mermaid
flowchart LR
    User["Terminal / CI / Zed (ACP)"] --> Cli["gemini-cli (Node 22 / TS)"]
    Cli --> Ctx["GEMINI.md + Checkpoints"]
    Cli --> Api["Gemini API (HTTPS)"]
    Cli --> Box["Node 22 Container Sandbox (no npm default)"]
    Cli --> Mcp["MCP Client (RFC 8414 + SHA-256 Consent)"]
```

---

## Release Notes and Feature Evolution

* **Mid-2026 Audience Split:** Individual free and Google One Pro/Ultra users moved to **Antigravity CLI (`agy`)**, focusing `google-gemini/gemini-cli` on **Gemini Code Assist Standard/Enterprise**, GitHub Code Assist, paid API, and Vertex AI accounts.
* **`v0.73.0` – `v0.74.1` (Dec 2026, weekly Tuesday cadence across `nightly`/`preview`/`stable`):** Moved sandboxing onto a stripped multi-stage Node 22 container image (omitting `npm`/`npx` by default), blocked workspace `.env` proxy/TLS overrides, enforced strict web-search timeouts/abort cancellation, added recursive shell-wrapper and Windows `cmd.exe` quoting checks, and tightened MCP OAuth RFC 8414 validation plus SHA-256 extension consent prompts.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config files:** User `~/.gemini/settings.json` and workspace `<repo>/.gemini/settings.json` (editable interactively via `/settings`).
* **Key schema fields:**
  * `general.vimMode`: enables Vim motions inside the CLI input.
  * `general.defaultApprovalMode`: sets baseline tool confirmation behavior.
  * `general.checkpointing.enabled`: enables shadow-Git snapshots stored at `~/.gemini/history/<project_hash>`.
  * `tools.sandbox`: selects `true`, `"docker"`, `"podman"`, `"sandbox-exec"`, `"runsc"`, or `"lxc"`.
* **Sandbox precedence:** `-s` / `--sandbox` flag -> `GEMINI_SANDBOX` env var -> `settings.json` `tools.sandbox`.
* **Hook stdout/exit contract:** Hooks (`BeforeTool`, `AfterTool`, `startup`) communicate via `stdin`/`stdout` JSON only (logs go to `stderr`); exit `0` parses JSON (`{"decision":"deny"}`), exit `2` hard-blocks the tool call with `stderr` reason.
* **Context & restore commands:** Root/nested `GEMINI.md` supplies instructions; `/restore` rolls back files and chat from shadow-Git checkpoints.

---

## Developer Workflow Analysis

1. **Enterprise sandbox start:** Developer runs `gemini -s` (or configures `tools.sandbox = "docker"`) inside a repo with `GEMINI.md`.
2. **Long-context analysis:** Agent ingests wide repository context (`1M+` tokens) and proposes edits with diff confirmations.
3. **Checkpoint rollback:** Before `write_file` or `replace`, Gemini CLI writes a shadow-Git commit; `/restore` reverses bad edits and re-proposes the tool call.
4. **Deterministic hook gating:** `BeforeTool` hooks return strict JSON or exit `2` to block forbidden actions before execution.
5. **ACP embedding:** Zed or JetBrains hosts `gemini-cli` over `stdio` JSON-RPC 2.0 while sharing the same enterprise auth and extensions.

---

## Empirical Metrics and Benchmarks

* **Adoption and cadence:** `110,112` GitHub stars (`google-gemini/gemini-cli`, `v0.74.1`, pushed `2026-12-20`).
* **Context ceiling:** Built around `1M+` token Gemini context windows.
* **Idle RSS and container cold start:** Exact idle RSS and container startup timings vs. `srxd` + `srx-agent` remain `Unmeasured` inside Sharbh's benchmark suite.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Strongest when container sandbox mode is enabled (`v0.74.0` lean Node 22 image). Without container runtime, commands fall back to host shell execution governed by interactive approvals and shell-wrapper checks.
* **Disclosed CVEs (2026):**
  * **`CVE-2026-85259` (Critical, CWE-78):** Addressed credential persistence in GitHub Action checkouts by enforcing `persist-credentials: false` and hardening shell-wrapper parsing.
  * **`CVE-2026-12537`:** Headless CI vulnerability where older builds auto-trusted local workspace folders before sandbox start. Patched via explicit workspace trust boundaries and input validation.
* **Node 22 + container weight (pain point):** Requires Node runtime and container engine for full sandboxing, increasing cold-start overhead compared to native Rust + `Landlock`/`Seatbelt`.
* **Quota and auth coupling (pain point):** Bound tightly to Google Gemini accounts and API endpoints rather than vendor-neutral local inference.
* **Windows quoting edge cases (pain point):** Needed dedicated `v0.73.0` hardening around `cmd.exe` command quoting and shell wrapper inspection.

---

## Architectural Trade-offs and Limitations

* **TypeScript/Node runtime footprint:** Carries heavier startup/memory overhead than pure-Rust `srx-agent` (`<40 MB` idle RSS).
* **Container-dependent sandbox:** Omits native zero-Docker `Landlock`/`seccompiler` isolation by default on bare Linux hosts.
* **Single-vendor primary loop:** Optimized for Gemini models rather than local quantized weights (`mistral.rs`, `llama-server`, `mlx-lm`) or multi-vendor pools.
* **No local multi-worktree control plane:** Lacks Task DAG IR, CoW worktrees, `Refinery` merge queues, and blind `srx-oracle` verification.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Apache-2.0 open-source core with `110,112` stars and weekly release cadence across `stable`, `preview`, and `nightly` tracks. | TypeScript and Node 22 runtime carries heavier startup latency and memory footprint than native Rust binaries. |
| Large `1M+` token context loop paired with shadow-Git checkpoints and `/restore` rollback for edits and chat. | Full isolation requires a container engine (`docker`, `podman`, or `runsc`) instead of built-in `Landlock` or `Seatbelt` defaults. |
| Strong `v0.73`–`v0.74` security hardening: stripped Node 22 sandbox image, RFC 8414 OAuth checks, and SHA-256 extension consent. | Mid-2026 split moved individual free users to Antigravity CLI (`agy`), narrowing `gemini-cli` toward enterprise Gemini accounts. |
| Mature `ACP` stdio JSON-RPC 2.0 server embeds directly inside Zed, JetBrains, and VS Code hosts. | Single-vendor primary loop lacks local quantized model routing, Task DAG IR, CoW worktrees, and blind oracle gates. |

| Opportunities | Threats |
| :--- | :--- |
| Standardize `ACP` session-close lifecycle and SHA-256 consent prompts across enterprise IDE integrations. | Past CI vulnerabilities (`CVE-2026-85259`, `CVE-2026-12537`) keep enterprise security reviews focused on workspace trust gates. |
| Serve as a low-friction BYO-subscription `Interop` backend inside multi-vendor Rust orchestrators such as Sharbh. | Competing open-source CLIs (`codex-cli`, `opencode`, `goose`) target multi-vendor and local-inference developer cohorts. |
| Expand deterministic `BeforeTool` / `AfterTool` hook policies into standardized CI security guardrails. | Audience fragmentation between `gemini-cli` and Antigravity CLI (`agy`) splits community docs and issue triage. |
| Broaden Vertex AI and Code Assist Enterprise adoption where `1M+` context audits replace manual repo scans. | Cloud API quota limits and pricing shifts reduce appeal for high-concurrency automated fleets. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Expose `gemini-cli` inside Sharbh as an optional `ACP` `Interop` worker for enterprises that already pay for Gemini Code Assist.
* **WO (Weaknesses + Opportunities):** Wrap `gemini-cli` inside `srx-sandbox` and `AgentPolicyGate` so teams gain zero-Docker `Landlock`/`Seatbelt` confinement without Node container cold starts.
* **ST (Strengths + Threats):** Adopt the SHA-256 extension consent pattern and `.env` proxy/TLS blocks inside Sharbh's native `srx-mcp` loader before untrusted extensions load.
* **WT (Weaknesses + Threats):** Do not adopt `gemini-cli` as Sharbh's core loop; keep primary execution vendor-neutral in pure Rust under `MIT`.

## Competitive Positioning and TCO

| Dimension | Gemini CLI (`v0.74.1`) | Direct Rivals (`codex-cli` / `claude-code`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` CLI; Gemini API, Vertex AI, or Code Assist Enterprise billed separately. Exact fleet cost varies by token use. | `codex-cli`: `Apache-2.0` + OpenAI billing. `claude-code`: proprietary + Anthropic billing. | `MIT` pure-Rust core; \$0 orchestrator license. Local inference via `srx-llm` or optional BYO cloud keys. |
| **Idle Footprint** | `Unmeasured` inside Sharbh harness; Node 22 runtime plus optional container image adds cold-start overhead. | `codex-cli`: native Rust core (lower baseline). `claude-code`: Node/Bun bundle overhead. | `<50 MB` idle `srxd` daemon target with native `srx-agent` Rust binary and no container requirement. |
| **Offline / Air-Gap** | None for core loop; requires HTTPS access to Google Gemini or Vertex AI endpoints. | Cloud-dependent by default (`codex-cli` supports custom compatible endpoints). | Local quantized models (`mistral.rs`, `llama-server`, `mlx-lm`) run air-gapped with zero cloud calls. |
| **Extensibility** | `MCP` client with RFC 8414 validation, SHA-256 consent, `GEMINI.md`, and JSON `BeforeTool`/`AfterTool` hooks. | `MCP` servers, `AGENTS.md`/`CLAUDE.md`, plugins, and hook systems. | `MCP`, `MCP Apps`, `ACP` v2, `.agents/` canonical rules, and Z3-checked `Cedar` policies. |
| **Governance / License** | `Apache-2.0` open-source CLI; proprietary Gemini backend and quotas. | `codex-cli`: `Apache-2.0`. `claude-code`: proprietary closed CLI. | `MIT` core across all six surfaces with strict permissive dependency allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Enterprise Security Engineer** | Run headless CI triage and code review on large repos inside strict compliance walls. | Needs Docker/Podman containers for full isolation and must guard against CI auto-trust bugs like `CVE-2026-12537`. | Medium: `GEMINI.md`, Vertex AI IAM bindings, and `BeforeTool` JSON hook scripts. | Drop-in fail-closed `srx-sandbox` (`Landlock`/`Seatbelt`/microVM) plus `Cedar` policies and `.env` quarantine. |
| **Multi-Editor Developer** | Reuse one coding agent session across Zed, JetBrains, and terminal CI without manual copy-paste. | Single-vendor model coupling and no unified multi-worktree dashboard or merge queue. | Low: `ACP` stdio protocol and `~/.gemini/settings.json` transfer cleanly across hosts. | Keep `gemini-cli` attached via `ACP` inside `srx-ui`/`srx-tui` while adding CoW worktrees and `Refinery`. |
| **High-Context Codebase Auditor** | Read wide monorepos (`1M+` tokens) to trace cross-package regressions and propose checkpointed edits. | Heavy Node + container overhead and API quota ceilings during parallel batch runs. | Medium: team prompts and shadow-Git `/restore` muscle memory. | Hybrid `srx-index` AST/SCIP retrieval + local small-model routing + optional `gemini-cli` escalation on hard audits. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Gemini CLI | Current Mitigation (`v0.74.1`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious `MCP` server impersonates a trusted OAuth issuer or hijacks extension install. | RFC 8414 issuer validation, strict OAuth origin checks, and SHA-256 extension consent prompts. | Mutual cryptographic pins in `srx-mcp`, signed capability manifests, and fail-closed `Cedar` approval gates. |
| **Tampering** | Repository `.env` overrides proxy/TLS variables or injects shell-wrapper command substitutions. | `v0.74.0` blocks sensitive `.env` overrides; `v0.73.0` adds recursive shell-wrapper and `cmd.exe` quoting checks. | Parse commands as typed argv arrays with zero shell interpolation and strip untrusted `.env` files before spawn. |
| **Repudiation** | Headless CI or local agent runs destructive edits without tamper-evident provenance. | Shadow-Git checkpoints under `~/.gemini/history/<project_hash>` record file snapshots. | Append-only hash-chained `srx-audit` WAL with `OTLP` `AdeSpanEvent` traces and signed Git/JJ change IDs. |
| **Information Disclosure** | GitHub Action checkout persists raw tokens (`CVE-2026-85259`) or leaks secrets to child processes. | Enforces `persist-credentials: false` and HTTPS-only Google credential providers. | Zero ambient host credentials inside sandboxes; host `ByoProxyInjected` egress proxy injects short-lived tokens. |
| **Denial of Service** | Hung web-search retries or unbounded agent loops stall headless CI pipelines indefinitely. | `v0.74.0` enforces strict web-search timeouts and immediate retry cancellation on abort. | Five hard `srx-flow` circuit breakers cap wall-clock time, retries, tokens, spend, and stalled processes. |
| **Elevation of Privilege** | Older CI builds auto-trust untrusted local workspace folders before sandbox entry (`CVE-2026-12537`). | Explicit workspace trust boundaries and stripped Node 22 container image omitting `npm`/`npx`. | Mandatory fail-closed repo trust gate before any hook, `.env`, or `MCP` config parses; default `Tier2OsSandbox` jail. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unsandboxed host fallback when Docker is absent** | High | Medium | Host filesystem and user dotfiles exposed to agent commands. | CLI startup check on `tools.sandbox` and missing container daemon warning. | Sharbh refuses unsandboxed fallback by default; falls back to native `Landlock`/`Seatbelt` or aborts fail-closed. |
| **GitHub Action credential leak (`CVE-2026-85259` class)** | Critical | Low | Repository push tokens and cloud secrets exposed to prompt injection. | CI config scan checking `persist-credentials` and outbound secret-redaction filter. | Rotate leaked tokens immediately; inject scoped egress headers exclusively from host proxy. |
| **Workspace auto-trust bypass (`CVE-2026-12537` class)** | Critical | Low | Malicious repo executes hooks or scripts before user consent. | Pre-launch trust registry check comparing repo canonical hash. | Quarantine workspace, purge temp artifacts, and re-run inside ephemeral microVM. |
| **Windows `cmd.exe` quoting bypass** | High | Medium | Crafted tool arguments break out of policy allowlists on Windows hosts. | Policy parser unit fuzzing and `BeforeTool` hook exit `2` blocks. | Eliminate shell string execution; pass explicit argv slices to `CreateProcessW` inside Job Objects. |
| **Web search hang or API quota exhaustion** | Medium | Medium | Headless CI batch blocks or fails midway across multiple files. | Strict timeout error, HTTP `429` telemetry, and retry cancellation abort. | Resume from shadow-Git checkpoint (or `srx-kernel` single-active-lease) using fallback provider. |
| **Bad multi-file refactor corrupts working tree** | Medium | High | Broken build and partial diffs across workspace files. | Failed test suite or diff inspection before commit. | Run `/restore` on shadow-Git snapshot; in Sharbh, discard disposable CoW worktree in milliseconds. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise teams on Gemini Code Assist Standard/Enterprise, GitHub Code Assist, Vertex AI, and paid Gemini API plans. Mid-2026 split shifted free individuals to Antigravity CLI (`agy`). |
| **Positioning & Messaging** | Open-source `Apache-2.0` CLI for `1M+` token repo analysis with hardened Node 22 container sandboxes, RFC 8414 OAuth checks, SHA-256 extension consent, and `ACP` stdio support. |
| **Distribution & Acquisition Channels** | GitHub repo (`google-gemini/gemini-cli`, `110,149` stars, `v0.74.1`), weekly Stable/Preview/Nightly tracks, `geminicli.com`, GitHub Actions, and `ACP` hosting in Zed, JetBrains, and VS Code. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` CLI with proprietary backend billing via Gemini API, Vertex AI, or Code Assist Enterprise seats (`Undisclosed` exact fleet pricing and ARR). |
| **Sales Motion & Adoption Loop** | Enterprise Google Cloud IAM drives top-down rollout alongside developer `GEMINI.md` and `.gemini/settings.json` configs. `BeforeTool`/`AfterTool` hooks and shadow-Git `/restore` anchor CI adoption. |
| **Ecosystem, Partnerships & Moats** | Google Cloud / Vertex AI distribution, `1M+` token context window, mature `ACP` stdio server, and active weekly security engineering across `v0.73` to `v0.74`. |
| **Retention, Expansion & Risks** | Vertex AI IAM and `GEMINI.md` hooks retain enterprise accounts. Risks include `CVE-2026-85259`, `CVE-2026-12537`, Node 22 container overhead, single-vendor coupling, and `agy` audience split. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Expose `gemini-cli` as an `ACP` `Interop` worker inside Sharbh for enterprises with paid Gemini Code Assist or Vertex AI seats.
* **Zero-lock-in land-and-expand path:** Run `gemini-cli` out of process behind `srx-sandbox`, `AgentPolicyGate`, and `ByoProxyInjected` or `ByoOAuthEscrow` (`ADR-0003`, `ADR-0006`). Teams add `srx-vcs` CoW worktrees, `Refinery`, and native `srx-mcp` without rewriting `GEMINI.md`.
* **Boundary messaging:** Keep `gemini-cli` strictly optional outside Sharbh's core `MIT` loop. Avoid Node 22 container cold starts, auto-trusted CI workspaces, and single-vendor lock-in by default.

---

## How Sharbh Surpasses or Uses This

### What Makes Gemini CLI Effective Today

* High-momentum open-source `Apache-2.0` CLI (`110k+` stars) with mature `ACP` stdio integration, `1M+` context support, and responsive `v0.73`–`v0.74` security engineering.
* Sets a clear bar with SHA-256 extension consent prompts, RFC 8414 OAuth checks, and stripping `npm`/`npx` from default sandbox images.

### How Sharbh Outperforms or Uses It

* **Optional BYO-subscription `Interop` (`ACP`):** Attached out of process behind `srx-sandbox` and `AgentPolicyGate` (`ByoProxyInjected` or `ByoOAuthEscrow`), never as Sharbh's primary engine.
* **Zero-Docker pure-Rust sandboxing:** Replaces Node 22 container startup with native `Landlock` + `seccompiler` / `Seatbelt` / optional `Tier1MicroVm` plus Z3-verifiable `Cedar` policies (`ADR-0003`, `ADR-0006`).
* **Workspace `.env` and CI trust defaults:** Enforces fail-closed repo trust gates before any hook, `.env`, or MCP config loads (preventing `CVE-2026-12537` and `CVE-2026-85259`-class CI leaks). Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Node.js/TypeScript runtime as baseline core overhead.
* Auto-trusting cloned CI workspaces before entering a sandbox.
* Persisting raw credentials inside container checkouts or child process environments.

---

## Primary Sources

* [Gemini CLI GitHub Repository](https://github.com/google-gemini/gemini-cli)
* [Gemini CLI Official Site and Releases](https://geminicli.com)
* [Gemini CLI ACP Documentation](https://geminicli.com/docs/)
* [NVD — CVE-2026-85259 / CVE-2026-12537 Search](https://nvd.nist.gov)

---

## Cross-References

* [Codex CLI Dossier](../codex-cli/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
