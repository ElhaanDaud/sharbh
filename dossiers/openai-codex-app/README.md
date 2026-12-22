# OpenAI Codex App

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [OpenAI Codex App](https://openai.com/codex/)
* **Access & License:** Desktop app wrapper and hosted Codex Cloud **Proprietary** (ChatGPT Plus / Pro / Business / Enterprise tiers); underlying CLI kernel **`openai/codex`** (`codex-rs`) **Apache-2.0**
* **Language / Stack:** Electron desktop shell (`pnpm` monorepo; macOS, Windows PowerShell/WSL2, Linux preview `.deb`/`.rpm` x64/ARM64) wrapping the Rust `codex-app-server` kernel
* **Sharbh Verdict:** **Supersede** *(clean-room replace the proprietary Electron desktop app; `openai/codex` CLI tracked separately in Section 4)*
* **Source Entry:** **OpenAI Codex App**
<!-- srx:research:start -->
* **Verified Snapshot:** source `openai.com/codex` + `codex-rs/app-server` (`Apache-2.0`) | desktop shell `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `openai/codex` (`codex-rs`) provides headless agent loops, sandbox execution, and `codex app-server`. |
| **TUI** | Full | Native Rust terminal client attaches directly to `codex-app-server` event streams. |
| **Desktop GUI** | Full | Proprietary Electron command center inside the ChatGPT desktop ecosystem managing parallel worktree threads. |
| **IDE** | Full | VS Code extension connects to the same local `codex-app-server` engine for diffs and approvals. |
| **Web** | Partial | Codex Cloud runs background offloaded threads when the local laptop sleeps. |
| **Mobile** | Indirect | Companion ChatGPT mobile app monitors cloud-backed tasks; no standalone local worktree client. |
| **Tablet** | Indirect | Relies on ChatGPT tablet/web views for remote cloud task monitoring. |
| **TV** | None | No TV client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local WebSocket listener:** `codex app-server --listen ws://127.0.0.1:4500` exposes the Rust core to remote UIs, VS Code extensions, and CLI harnesses.
* **Managed worktree file rules:** `.worktreeinclude` controls which gitignored files copy into newly spawned agent worktrees.
* **Full-duplex voice control (`GPT-Live`):** Voice shortcuts (such as `F8` toggle) let users interrupt, redirect, or query active background threads hands-free.
* **OS packaging disparity:** macOS ships first-class builds; Windows relies on PowerShell/WSL2; Linux `.deb`/`.rpm` builds remain preview-tier.

---

## Core Concepts and Technical Mechanisms

* **Parallel linked Git worktrees:** Spawns each autonomous agent thread inside its own isolated Git worktree checkout sharing one `.git` object store to prevent file collisions.
* **Split UI and Rust engine (`codex-app-server`):** Separates the closed Electron GUI from the open `Apache-2.0` Rust backend handling authentication, history, streaming events, diffs, MCP tools, and sandboxing.
* **Visual diff review and Handoff:** Presents structured diff trees, test output, and inline comments per thread, with explicit Handoff merging changes back into the primary checkout.
* **Full-duplex voice steering:** Layers real-time audio interaction (`GPT-Live`) over active threads so developers supervise background worktrees without switching windows.
* **Codex Cloud offload:** Transfers long-running jobs to OpenAI-hosted cloud sandboxes whenever local machines sleep or disconnect.
* **Local WebSocket RPC (`codex app-server`):** Listens at `ws://127.0.0.1:4500` so the Electron GUI, VS Code extension, and Rust TUI share one `Apache-2.0` backend.
* **Shared config inheritance:** Reads `~/.codex/config.toml` and trusted `.codex/config.toml` (`sandbox_mode`, `approval_policy`, `[sandbox_workspace_write]`).
* **Selective worktree copying (`.worktreeinclude`):** Copies listed gitignored local files automatically into each newly spawned linked Git worktree.
* **OS packaging asymmetry:** Ships first-class macOS builds, relies on PowerShell/WSL2 on Windows, and offers preview-tier `.deb`/`.rpm` Linux packages.
* **Open-vs-closed split:** Pairs the auditable `Apache-2.0` `codex-rs` engine with a proprietary Electron desktop shell and ChatGPT cloud quotas.

```mermaid
flowchart LR
    UI["Electron Desktop App (Proprietary)"] --> Server["codex-app-server (Rust, Apache-2.0)"]
    Voice["GPT-Live Voice (F8)"] --> UI
    Ext["VS Code / TUI Clients"] --> Server
    Server --> WT1["Git Worktree A"]
    Server --> WT2["Git Worktree B"]
    Server --> Cloud["Codex Cloud Offload"]
```

---

## Release Notes and Feature Evolution

* **2026 Desktop App Evolution:** Expanded into a multi-agent command center synchronizing user quotas across CLI, IDE extensions, desktop threads, and Codex Cloud containers. Added Linux `.deb`/`.rpm` preview builds alongside macOS and Windows PowerShell/WSL2, `GPT-Live` voice steering (`F8`), and simplified `Handoff` merging from linked worktrees.

---

## Application Settings, Keybindings, and Configuration Schema

* **Shared Rust core config:** Inherits `~/.codex/config.toml` and trusted `.codex/config.toml` (`sandbox_mode`, `approval_policy`, `[sandbox_workspace_write]`) via `codex-app-server`.
* **Worktree file inclusion:** `.worktreeinclude` lists gitignored local files copied automatically into newly spawned agent worktrees.
* **Listener & surface controls:** `codex app-server --listen ws://127.0.0.1:4500` binds local WebSocket RPC for desktop/IDE clients.
* **Keybindings:** `F8` toggles `GPT-Live` full-duplex voice steering across active background threads.

---

## Developer Workflow Analysis

1. **Multi-thread dispatch:** Developer opens the Codex App and spawns parallel threads across separate linked Git worktrees sharing one `.git` object store.
2. **Hands-free supervision:** Developer checks or redirects background threads via `F8` voice steering without losing context in the current pane.
3. **Visual diff & test review:** Developer inspects structured diff trees, test output, and inline comments per thread.
4. **Explicit Handoff:** Developer runs `Handoff` to merge verified thread changes back into the primary checkout.
5. **Sleep continuation:** When the laptop sleeps, long threads offload to Codex Cloud and sync back across ChatGPT mobile/web views.

---

## Empirical Metrics and Benchmarks

* **Desktop idle RSS vs. `srxd`:** Chromium plus Node memory overhead with multiple active worktree indexers remains `Unmeasured` in standardized Sharbh harnesses; Sharbh targets `<50 MB` daemon idle RSS.
* **Worktree spin-up latency:** Exact macOS/Windows/Linux checkout provisioning times for `.worktreeinclude` repos remain `Unmeasured`.
* **Voice barge-in latency:** End-to-end audio turn latency for `GPT-Live` steering remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Closed desktop wrapper:** While `codex-rs` is `Apache-2.0` and auditable, the Electron UI shell, telemetry plumbing, and Codex Cloud orchestration remain proprietary.
* **Platform sandbox variance:** OS confinement relies on native host primitives with documented Windows edge cases and preview-tier Linux packaging parity.
* **Parallel resource contention:** Concurrent compilers, indexers, and Electron renderer processes spike RAM and CPU on 16 GB laptops without a unified host-wide lease broker.
* **Subscription and rate-limit lock-in:** Heavy parallel agent execution exhausts ChatGPT tier quotas and requires vendor cloud connectivity for laptop-sleep handoff.
* **Local voice privacy:** Full-duplex cloud voice (`GPT-Live`) routes audio to OpenAI servers rather than local on-device VAD/STT/TTS pipelines.

---

## Architectural Trade-offs and Limitations

* **Electron runtime tax:** Shipping Chromium and Node duplicates browser engines and inflates idle memory relative to pure Rust.
* **Diff-only editing ergonomics:** Optimized for supervising bulk diffs rather than sub-16 ms in-process manual editing inside the same surface.
* **Single-vendor cloud dependency:** No pluggable open cluster burst target (`kagent`, `Argo`, `Tekton`, SSH) replaces Codex Cloud natively.
* **Missing sequential merge queue:** Handoff merges threads per task rather than driving automated sequential Refinery integration with blind holdout oracles.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean split separating proprietary Electron UI from open `Apache-2.0` Rust `codex-app-server`. | Closed Electron shell, telemetry, and Codex Cloud orchestration inflate RAM and block full audits. |
| Linked Git worktrees + `.worktreeinclude` + visual diff trees + explicit `Handoff` merge flow. | Concurrent compilers, indexers, and Electron renderers saturate `16 GB` laptops without a lease broker. |
| Full-duplex `GPT-Live` voice steering (`F8`) and Codex Cloud laptop-sleep offload. | Audio routes to OpenAI cloud servers rather than local on-device VAD/STT/TTS pipelines. |
| Shared `~/.codex/config.toml` syncs CLI, TUI, VS Code extension, and desktop threads cleanly. | OS packaging lags on Linux (`.deb`/`.rpm` preview) and Windows (PowerShell/WSL2 edge cases). |

| Opportunities | Threats |
| :--- | :--- |
| Build a pure-Rust worktree command center (`srx-ui` + `srxd`) with zero Electron or Chromium overhead. | Heavy parallel threads exhaust ChatGPT tier quotas and require cloud connectivity for sleep offload. |
| Replace cloud-only `GPT-Live` voice with local `silero-vad` + `sherpa-onnx` + `kokoro-82m-tts`. | Diff-only desktop UX forces context switching for `<16 ms` in-process manual edits. |
| Add `Resource Lease Broker`, Task DAG IR leases, sequential `Refinery`, and blind `srx-oracle` gates. | Single-vendor cloud offload lacks pluggable open cluster burst targets (`kagent`, `Argo`, `Tekton`, SSH). |
| Attach `codex` CLI (`codex-acp`) optionally as an `Interop` worker without installing the closed app. | Asymmetric OS sandbox maturity weakens guarantees across Windows and preview Linux builds. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Recreate the clean Rust-backend + worktree-thread UX natively inside `MIT` `srxd` + `srx-ui` (`<50 MB` idle RSS, `<16 ms` editor).
* **WO (Weaknesses + Opportunities):** Replace Electron, cloud voice, and quota-bound offload with local `srx-voice`, `Resource Lease Broker`, and open cluster burst targets.
* **ST (Strengths + Threats):** Support optional BYO `codex-acp` interop behind `srx-sandbox` and `Cedar` while keeping native `srx-agent` primary.
* **WT (Weaknesses + Threats):** Never wrap proprietary Electron shells around open Rust kernels or ship asymmetric sandboxes without `srx doctor` capability badging.

## Competitive Positioning and TCO

| Dimension | OpenAI Codex App | Direct Rivals (`claude-desktop-cowork` / `conductor`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Proprietary app + ChatGPT Plus/Pro/Business/Ent tiers; `codex-rs` `Apache-2.0`. | `claude-desktop`: Pro/Max/Ent. `conductor`: EOL early 2027. | `MIT` pure-Rust core; zero desktop license with local `srx-llm` or BYO. |
| **Idle Footprint** | Electron + Chromium + indexers RSS `Unmeasured` in Sharbh CI. | `claude-desktop`: Electron + `4–8 GB` VM. | `<50 MB` idle `srxd` + `<16 ms` in-process editor (zero Electron). |
| **Offline / Air-Gap** | Local `codex-rs` works with custom endpoints; sleep offload/voice need cloud. | Cloud-bound primary loops and voice. | 100% air-gapped editing, `srx-voice`, CoW worktrees, and `srx-llm`. |
| **Extensibility** | `codex-app-server` WS RPC, `.worktreeinclude`, `MCP`, VS Code/TUI. | `VirtioFS` + `MCP` / `conductor.json`. | `srx-proto`, `MCP`, `ACP` v2, Task DAG IR, and `WASI 0.3`. |
| **Governance / License** | App proprietary; underlying `openai/codex` `Apache-2.0`. | Both proprietary closed desktop products. | `MIT` core repo with zero single-vendor cloud gate. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Parallel Worktree Dev** | Run concurrent agent threads in linked worktrees, review diffs, and `Handoff` cleanly. | Electron + parallel compilers spike RAM on `16 GB` laptops; no sequential merge queue. | Low: `~/.codex/config.toml` and Git worktrees port directly. | `Resource Lease Broker` + CoW worktrees + `Refinery` + `srx-oracle`. |
| **Hands-Free Operator** | Redirect background coding threads via real-time voice without leaving active panes. | `GPT-Live` (`F8`) routes private voice audio to OpenAI cloud servers. | Low: push-to-talk habits transfer cleanly to local voice UI. | On-device `srx-voice` (`silero-vad`, `sherpa-onnx`, `kokoro-82m-tts`). |
| **Linux / Enterprise Admin** | Deploy uniform sandboxed orchestration across macOS, Linux, and Windows with open bursts. | Linux builds stay preview-tier; Codex Cloud cannot burst to self-hosted K8s. | Low: attach `codex-acp` optionally behind uniform `srx-sandbox`. | Full 3-OS parity + `srx doctor` badges + `kagent`/`Argo`/`Tekton` bursts. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Codex App | Current Mitigation | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local client connects to `ws://127.0.0.1:4500` app-server listener. | Loopback binding inside `codex app-server`. | Permissioned `0600` `UDS` / Named Pipe (`srx-proto`) with zero localhost HTTP/WS. |
| **Tampering** | Untrusted `.worktreeinclude` copies sensitive or altered files into worktrees. | Explicit file list rule inside repository root. | Fail-closed repo trust gate + quarantine `.env` secrets outside worktrees. |
| **Repudiation** | Parallel `Handoff` merges apply edits with opaque proprietary UI telemetry. | Open `codex-rs` logs + closed Electron UI shell. | Hash-chained `srx-audit` WAL binding lease IDs, diffs, and oracle receipts. |
| **Information Disclosure** | `GPT-Live` voice audio or Codex Cloud offload uploads private code/speech. | Cloud privacy terms; no local-first voice fallback. | Default `AirgapLocal` `srx-voice` + secret-redacting host egress proxy. |
| **Denial of Service** | Unbounded parallel builds + Electron renderers exhaust `16 GB` laptop RAM. | Manual user thread management across windows. | `Resource Lease Broker` (`Interactive > Foreground > Batch`) + 5 breakers. |
| **Elevation of Privilege** | Windows/Linux sandbox edge case grants broader host access than configured. | Native host sandbox via `sandbox_mode` / `[sandbox_workspace_write]`. | Explicit `srx doctor` capability badging + fail-closed `Cedar` policy wall. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Parallel compilers freeze `16 GB` laptop** | Medium | High | OS swap storm stalling UI and active agent turns. | Host memory pressure across Electron + build PIDs. | Gate concurrency with `Resource Lease Broker` CPU/RAM quotas. |
| **Unprotected local WS port hijacked** | High | Low | Local browser/process drives `codex-app-server` tasks. | Open loopback TCP port scan (`4500`). | Replace localhost WS listener with permissioned `UDS` (`srx-proto`). |
| **ChatGPT quota wall hits mid-parallel run** | Medium | High | Multiple worktree threads stall awaiting reset. | Rate-limit error across active threads. | Fall back to local `srx-llm` or alternate BYOK providers cleanly. |
| **Private voice audio leaks to cloud STT** | Medium | Medium | Sensitive code/design discussion leaves local device. | Outbound audio telemetry check. | Run on-device `srx-voice` (`silero-vad` + `sherpa-onnx`) by default. |
| **Handoff merge breaks `main` on concurrent PR** | High | Medium | Unverified cross-thread conflict lands on target branch. | Failed post-merge tests on primary checkout. | Queue every finished branch through `Refinery` + blind `srx-oracle`. |
| **Linux/Windows sandbox parity gap** | High | Medium | Inconsistent isolation guarantees across mixed OS teams. | `srx doctor` platform sandbox capability audit. | Enforce fail-closed `Tier2OsSandbox` / `Tier1MicroVm` with clear badges. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and engineering organizations on ChatGPT Plus, Pro, Business, or Enterprise tiers that supervise parallel worktree agents via Desktop GUI, IDE, and cloud offload. |
| **Positioning & Messaging** | Markets an integrated multi-agent command center combining linked Git worktrees, visual diff review, `Handoff`, `F8` `GPT-Live` voice steering, and `Codex Cloud` laptop-sleep continuity. |
| **Distribution & Acquisition Channels** | Distributed through `openai.com/codex`, ChatGPT desktop and mobile channels, VS Code extension, and `openai/codex` (`codex-rs` / `codex-app-server`, `Apache-2.0`) ecosystem touchpoints. |
| **Pricing, Packaging & Monetization** | Proprietary Electron shell and `Codex Cloud` bundle into commercial ChatGPT Plus, Pro, Business, and Enterprise tiers (exact dollar figures `Undisclosed`). Underlying `codex-rs` stays `Apache-2.0`. |
| **Sales Motion & Adoption Loop** | Land through existing ChatGPT subscriptions and shared `~/.codex/config.toml` across CLI, TUI, and VS Code, then lock teams into `GPT-Live` voice and `Codex Cloud` offload. |
| **Ecosystem, Partnerships & Moats** | ChatGPT subscription bundle distribution, shared `ws://127.0.0.1:4500` `codex-app-server` architecture, and `.worktreeinclude` plus `Handoff` ergonomics create high ecosystem convenience. |
| **Retention, Expansion & Risks** | Closed Electron telemetry, `16 GB` laptop RAM stalls, cloud-routed `GPT-Live` voice privacy, and Linux preview lag create friction. ChatGPT quota walls also push teams toward open ADEs. |

### Sharbh Counter-GTM Playbook

* **Open-shell & local-privacy displacement wedge:** Target ChatGPT-tier teams frustrated by closed Electron telemetry, `16 GB` laptop RAM stalls during parallel builds, cloud-routed `GPT-Live` audio, Linux preview-tier parity gaps, or quota walls.
* **Zero-Electron migration path:** Reuse `~/.codex/config.toml` and Git worktrees, and attach `codex-acp` optionally as an `Interop` worker (`ADR-0006`, `ADR-0008`). Adopt `srx-ui` plus `<50 MB` `srxd` (`<16 ms` `ropey` + `Tree-sitter` editor, `FF-UI-001`), local `srx-voice` (`silero-vad`, `sherpa-onnx`, `kokoro-82m-tts`, `ADR-0005`), `Resource Lease Broker`, `Refinery`, `srx-oracle`, and `kagent`/`Argo`/`Tekton` bursts (`ADR-0001`..`ADR-0007`).
* **Crisp counter-messaging:** Frame `OpenAI Codex App` as a proprietary Electron shell over an open Rust kernel. `MIT` Sharbh keeps the whole stack open, air-gap capable, `0600` `UDS`-secured, and badged via `srx doctor`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean decoupling between parallel worktree UI clients and a fast native Rust execution server (`codex-app-server`).
* Native Git worktree isolation paired with visual diff review, Handoff merging, and full-duplex voice steering.

### How Sharbh Outperforms or Uses It

* **Pure-Rust UI and daemon (`srx-ui` + `srxd`):** Delivers parallel worktree threads, structured diff/test review, and an in-process `ropey` + `Tree-sitter` editor (`<16 ms` keystroke budget, `<50 MB` idle daemon RSS) with zero Electron or Chromium wrapper (`ADR-0001`, `ADR-0002`, `FF-UI-001`).
* **Local-first voice pipeline:** Replaces cloud-bound audio steering with optional on-device `silero-vad`, `sherpa-onnx`, and `kokoro-82m-tts` pipelines inside `srx-voice` (`ADR-0005`).
* **Resource Lease Broker and Refinery:** Arbitrates CPU, RAM, and VRAM across concurrent worktrees (`Interactive > Foreground > Batch`), executes Task DAG IR leases in `srx-kernel`, and integrates branches sequentially through Refinery plus `srx-oracle` blind holdouts (`ADR-0003`, `ADR-0004`, `ADR-0007`).
* **Optional BYO-subscription interop:** Developers may attach `codex` CLI (`codex-acp`) as an external `Interop` ACP worker without installing the proprietary desktop shell (`ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never wrap a proprietary Electron shell or single-vendor subscription gate around open Rust execution kernels.
* Never rely on cloud-only voice or proprietary cloud offload when local-first alternatives work offline.
* Never ship asymmetric OS sandboxing without explicit `srx doctor` capability badging and fail-closed `Cedar` policy enforcement.

---

## Primary Sources

* [OpenAI Codex Product Page](https://openai.com/codex/)
* [openai/codex Repository (`codex-rs`)](https://github.com/openai/codex)
* [OpenAI Codex App Server Documentation](https://developers.openai.com/codex/app-server/)
* [OpenAI Help: Codex Worktrees and Handoff](https://help.openai.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 4, 18.1, 19)
* [Codex CLI Dossier](../codex-cli/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
