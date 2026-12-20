# Gemini CLI (`google-gemini/gemini-cli`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) | [geminicli.com](https://geminicli.com)
* **Access & License:** Open-source, **Apache-2.0** (Google Gemini API and account quotas are commercial/proprietary)
* **Language / Stack:** **TypeScript / Node 22** + multi-stage container sandbox + `MCP` client + `ACP` stdio server
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google-gemini/gemini-cli` | SPDX `Apache-2.0` | release `v0.74.1` | stars `110,112` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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
