# Claude Desktop / Dispatch / Cowork (Anthropic)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [Claude Desktop](https://claude.ai/download)
* **Access & License:** **Proprietary** (bundled with Claude Pro / Max / Ultra / Enterprise plans; **Dispatch** local mobile-to-desktop relay retired December 7–11, 2026)
* **Language / Stack:** Electron desktop shell (Chromium + Node.js) running Claude Code CLI and MCP connectors inside lightweight Linux VMs (macOS `@ant/claude-swift` / `Virtualization.framework` + `VirtioFS`; Windows Hyper-V / Virtual Machine Platform; Linux `cowork-vm-service`); guest confinement via `bubblewrap`, `seccomp`, and egress proxy allowlists
* **Sharbh Verdict:** **Supersede** *(clean-room replace desktop shell, scheduled dispatch, and artifact panes in pure Rust; optional BYO-subscription `claude-agent-acp` interop tracked under `claude-code`)*
* **Source Entry:** **Claude Desktop / Cowork**
<!-- srx:research:start -->
* **Verified Snapshot:** source `claude.ai/download` (Dispatch retired `2026-12-11`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Embeds Claude Code CLI inside guest VMs; standalone CLI tracked separately under `claude-code`. |
| **TUI** | None | Desktop application is graphical only; terminal workflows live in Claude Code CLI. |
| **Desktop GUI** | Full | Electron desktop shell hosting chat, Cowork autonomous sessions, scheduled tasks, and structured artifact panes. |
| **IDE** | None | Operates outside traditional IDE buffer trees as an assistant and task workspace. |
| **Web** | Full | Cloud-backed Cowork sessions and Projects (Beta) replaced local Dispatch relay across web and desktop. |
| **Mobile** | Full | Monitors and steers cloud-backed Cowork sessions and Projects; retired local Dispatch relay in December 2026. |
| **Tablet** | Partial | Accessible through responsive mobile/web surfaces without dedicated local worktree controls. |
| **TV** | None | No TV client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Dispatch shutdown timeline:** Anthropic began phased retirement of Dispatch on December 7, 2026 and completed shutdown across all accounts on December 11, 2026.
* **Data export window:** Users received a minimum 30-day window under **Settings > Desktop app** to run **Copy to project** (Pro/Max/Ultra) or **Download files** (`.zip`, excluded for HIPAA accounts).
* **Host-VM IPC transport:** Exchanges commands between Electron host and Linux guest VM (`~2 GB` rootfs) over `stdin`/`stdout` pipes with folder-scoped `VirtioFS` mounts.
* **No automatic migration:** Dispatch memory, chat transcripts, and local scheduled task lists did not auto-migrate to cloud Cowork or Projects.

---

## Core Concepts and Technical Mechanisms

* **Defense-in-depth VM plus namespace sandbox:** Launches a hardware-isolated Linux VM (`Virtualization.framework` or Hyper-V) and adds guest `bubblewrap`, `seccomp`, prompt-injection monitoring, and egress domain allowlists.
* **Folder-scoped `VirtioFS` mounts:** Exposes only user-approved host directories to autonomous sessions instead of full home-directory access.
* **Artifact and scheduled task workspace:** Pairs conversational chat with structured side-pane artifacts and recurring local/cloud task schedules.
* **Cloud Cowork pivot (December 2026):** Replaced peer-paired local desktop relaying (Dispatch) with cloud-hosted sessions synchronized across desktop, web, and mobile clients.

```mermaid
flowchart LR
    Mobile["Mobile / Web Client"] --> Cloud["Anthropic Cloud Cowork (Post-Dispatch)"]
    Cloud --> Electron["Claude Desktop (Electron)"]
    Electron --> Ipc["stdin/stdout Host-VM IPC"]
    Ipc --> VM["Linux VM (~2 GB rootfs, 4-8 GB RAM)"]
    VM --> Guest["bubblewrap + seccomp + Egress Allowlist"]
    Guest --> Virtio["Folder-Scoped VirtioFS Mount"]
```

---

## Release Notes and Feature Evolution

* **Dispatch retirement (`Dec 7–11, 2026`):** Anthropic phased out local mobile-to-desktop **Dispatch** relaying across all accounts in favor of cloud-backed **Cowork** and Projects (Beta), with a 30-day manual export window.
* **Defense-in-depth VM sandbox:** Wraps Claude Code CLI and MCP connectors inside lightweight Linux VMs across macOS `Virtualization.framework` (`@ant/claude-swift`), Windows Hyper-V, and Linux `cowork-vm-service`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Setting / Layer | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Dispatch export** | `Settings > Desktop app` | `Copy to project` or `Download files` (`.zip`; HIPAA excluded) | User-owned local exports |
| **Folder mounts** | `VirtioFS` host mount list | Folder-scoped directories only (no full home dir) | `srx-sandbox` explicit mount rules |
| **Guest isolation** | Linux VM (`~2 GB` rootfs, `4–8 GB` RAM) + `bubblewrap` + `seccomp` | Adds egress domain allowlists and injection checks | Tier 2 OS default / Tier 1 microVM |
| **Host-VM IPC** | `stdin`/`stdout` pipes | Bridges Electron shell and guest VM | Framed `srx-proto` over UDS/`vsock` |

---

## Developer Workflow Analysis

1. **Folder approval:** Developer approves specific project directories exposed to guest sessions through `VirtioFS`.
2. **Confined execution:** Electron shell dispatches Cowork tasks and schedules over `stdin`/`stdout` IPC into the guest VM running `bubblewrap`, `seccomp`, and egress allowlists.
3. **Artifact inspection:** Developer reviews structured side-pane artifacts alongside conversational steering.
4. **Cloud mobile steering:** Following Dispatch retirement, mobile and web apps monitor cloud-hosted Cowork and Projects sessions directly.

---

## Empirical Metrics and Benchmarks

* **Baseline memory footprint:** Allocating 4–8 GB RAM for the guest Linux VM alongside Electron/Chromium heavily pressures 16 GB developer laptops; exact optimized peak RSS remains `Undisclosed`.
* **VM cold-boot latency:** Exact startup latency across macOS AVF, Windows Hyper-V, and Linux `cowork-vm-service` remains `Unmeasured` inside Sharbh harnesses.
* **Injection mitigation rate:** Third-party benchmark recall for Anthropic's runtime prompt-injection monitor remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Forced migration and workflow loss:** Retiring Dispatch terminated local scheduled tasks immediately and required manual `.zip` or project export within a limited 30-day window.
* **Heavy memory contention:** Running an always-on Linux VM plus Electron restricts concurrent local compilers, Docker stacks, and local LLM weights on standard laptops.
* **Cloud-only mobile steering:** Replacing local desktop pairing with cloud-hosted Cowork forces session context through Anthropic infrastructure.
* **Platform parity gaps:** Official GA parity for Linux `cowork-vm-service` remains less verified than macOS `Virtualization.framework`.
* **Single-vendor lock-in:** Bound exclusively to Claude models, Anthropic subscriptions, and closed desktop automation code.

---

## Architectural Trade-offs and Limitations

* **Coarse VM granularity:** Always-on VM isolation consumes gigabytes of RAM even for trivial read-only edits where Tier 2 OS namespaces suffice.
* **No open orchestration IR:** Lacks reusable multi-agent Task DAG specifications, `ChangeId` provenance logs, or sequential Refinery merge queues.
* **Zero offline local inference:** Cannot swap seamlessly to local quantized weights or alternate BYOK providers when disconnected.
* **Opaque desktop runtime:** Proprietary Swift addons, Electron packaging, and cloud session routers block independent security verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Provides a defense-in-depth confinement pattern combining lightweight hypervisors, guest namespaces, folder-scoped mounts, and egress domain allowlists.
* Combines conversational steering, artifact inspection, and scheduled task workflows inside one cohesive UI.

### How Sharbh Outperforms or Uses It

* **Low-RSS pure-Rust shell and scheduler (`srx-ui` + `srxd`):** Delivers desktop agent UX, artifact panes, and Task DAG IR cron triggers under `<50 MB` idle daemon RSS without Electron or an always-on 4–8 GB Linux VM (`ADR-0001`, `ADR-0002`, `FF-UI-002`).
* **Local-first mobile pairing replacing retired Dispatch:** Uses open `iroh` QUIC P2P transport, MLS RFC 9420 encrypted group key rotation, and blind store-and-forward mailboxes in `srx-collab` so phones and tablets steer local sessions with zero vendor-cloud mandate (`ADR-0005`, `ADR-0006`).
* **Tiered `SandboxProvider` with Resource Lease Broker:** Defaults to fast Tier 2 OS confinement (`Landlock` + `seccompiler` / Seatbelt) and escalates to Tier 1 microVMs (`Firecracker` / `apple/containerization`) on demand with explicit RAM/VRAM budgets (`ADR-0004`).
* **Model-neutral injection defense:** Supports local weights (`srx-llm`), any BYOK API, and optional `claude-agent-acp` interop while enforcing deterministic `TrustRank x ActionRisk` non-amplification and signed declassification receipts (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never mandate an always-on 4–8 GB Linux VM plus Electron Chromium shell for baseline developer workflows.
* Never retire local user-owned relay pairing in favor of forced cloud-hosted sessions.
* Never lock automation, artifacts, or scheduled tasks to one closed model vendor.

---

## Primary Sources

* [Claude Desktop Download](https://claude.ai/download)
* [Anthropic Help: Dispatch Retirement Notice](https://support.anthropic.com/)
* [Data Studios: Claude Dispatch December 2026 Retirement](https://www.datastudios.org/post/claude-dispatch-retirement)
* [Claude Code Dossier](../claude-code/README.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 4, 18.1, 18.2, 19)
* [Claude Code Dossier](../claude-code/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
