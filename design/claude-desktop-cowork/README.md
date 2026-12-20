# Claude Desktop / Dispatch / Cowork (Anthropic)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [Claude Desktop](https://claude.ai/download)
* **Access & License:** **Proprietary** (bundled with Claude Pro/Max/Ultra/Enterprise subscriptions; **Dispatch** local mobile-to-desktop relay officially retired December 2026 in favor of cloud-backed Cowork sessions)
* **Language / Stack:** Electron desktop shell (Chromium + Node.js) running Claude Code CLI + MCP connectors inside hardware-isolated Linux VMs: macOS via native Swift addon (`@ant/claude-swift`, `Virtualization.framework` + `VirtioFS` + ~2 GB Linux rootfs); Windows via Hyper-V / Virtual Machine Platform; Linux via `cowork-vm-service` daemon; guest confinement via `bubblewrap`, `seccomp`, and egress proxy allowlists; host-VM IPC over `stdin`/`stdout`
* **Sharbh Verdict:** **Supersede** *(clean-room replace desktop shell, scheduled dispatch, and artifact panes natively in pure Rust; optional BYO-subscription `claude-agent-acp` interop tracked under `claude-code`)*
* **Source Entry:** **Claude Desktop / Cowork**

---

## Core Concepts & Technical Mechanisms

### Defense-in-Depth VM + Guest Namespace Sandboxing
* Executes multi-step autonomous tasks inside lightweight Linux VMs backed by folder-scoped `VirtioFS` mounts (`stdin`/`stdout` host-VM IPC), then layers `bubblewrap`, `seccomp`, runtime prompt-injection monitoring, and configurable domain egress allowlists inside the guest.
* Combines desktop chat, Cowork autonomous sessions, scheduled tasks, and structured artifact review panes inside a merged interface with multi-model switching (Opus/Sonnet).

---

## Architectural Trade-offs & Limitations

* **Heavy combined RAM footprint:** Allocating 4–8 GB for the guest Linux VM (~2 GB rootfs) alongside an Electron/Chromium desktop shell overwhelms 16 GB laptops running local builds or local models.
* **Dispatch retirement & cloud pivot:** Retiring local Dispatch relay in December 2026 shifted mobile-to-session access onto Anthropic's cloud infrastructure rather than user-owned local-first pairing.
* **Closed source & vendor lock-in:** Bound exclusively to Anthropic Claude models, subscriptions, and proprietary VM/UI layers with no open multi-agent orchestration protocol, Git worktree DAG, or reusable crates.
* **Coarse Linux parity:** Official GA parity of `cowork-vm-service` across Linux distributions remains unverified relative to macOS.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Layered hypervisor (`AVF`/`Hyper-V`) + in-guest `bwrap`/`seccomp` + domain egress allowlists establish a strong template for confining autonomous multi-step agents with folder-scoped mounts.
* Unified workspace combining conversational steering, scheduled task execution, and structured artifact review panes.

### How Sharbh Outperforms or Uses It
* **Local-first pure-Rust desktop shell & artifact panes:** Clean-room delivers desktop agent UX, artifact review, and scheduled tasks natively inside `srx-ui` + `srxd` (`<50 MB` idle RSS) and `srx-kernel` cron/trigger nodes in the Task DAG IR — cutting baseline RAM well below Electron + an always-on 4–8 GB Linux VM.
* **Local-first mobile pairing replacing retired Dispatch:** Uses open **`iroh`** QUIC P2P + MLS RFC 9420 encrypted group key rotation and blind store-and-forward mailboxes inside `srx-collab` so phone/tablet monitoring and approvals work without forcing sessions onto a vendor cloud.
* **Explicit Tier 1/2/3 `SandboxProvider` + Resource Lease Broker:** Applies Tier 2 OS confinement (`Landlock` + `seccompiler` / Seatbelt) by default for low overhead and spins up optional Tier 1 microVMs (`Firecracker` / `apple/containerization`) on demand with explicit RAM/VRAM budgeting and host credential-injecting egress proxies.
* **Model-neutral + `TrustRank × ActionRisk` injection defense:** Supports local weights (`srx-llm`), any BYOK API, and optional `claude-agent-acp` interop while defending against prompt injection deterministically via `min(source_ranks)` memory non-amplification and signed declassification receipts.

### Structural Weaknesses Sharbh Refuses to Inherit
* Mandatory 4–8 GB always-on guest VM plus Electron Chromium overhead on a 16 GB developer machine.
* Retiring local relay access in favor of proprietary vendor-cloud session hosting.
* Single-vendor model lock-in and closed-source desktop automation with zero local `ChangeId` provenance or sequential Refinery merge queue.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 4, 18.1, 18.2, 19)
* [Claude Code Dossier](../claude-code/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
