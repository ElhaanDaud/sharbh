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

* **2026 Desktop App Evolution:** Expanded into a multi-agent command center synchronizing user quotas across CLI, IDE extensions, desktop threads, and Codex Cloud containers. Added Linux `.deb`/`.rpm` preview builds alongside macOS and Windows PowerShell/WSL2, `GPT-Live` voice steering (`F8`), and streamlined `Handoff` merging from linked worktrees.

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
