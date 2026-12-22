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
* **Dispatch shutdown schedule:** Phased retirement ran December 7–11, 2026 across all accounts, leaving zero auto-migration for Dispatch memory, chats, or local schedules.
* **Manual 30-day export path:** Provided **Copy to project** (Pro/Max/Ultra) or **Download files** (`.zip`, excluded for HIPAA accounts) under **Settings > Desktop app**.
* **Platform hypervisor backends:** Uses macOS `@ant/claude-swift` (`Virtualization.framework` + `VirtioFS`), Windows Hyper-V / Virtual Machine Platform, and Linux `cowork-vm-service`.
* **Pipe-based host-VM bridge:** Connects Electron host to the Linux guest VM (`~2 GB` rootfs, `4–8 GB` RAM) over `stdin`/`stdout` pipes with egress domain allowlists.
* **Single-vendor ecosystem coupling:** Binds autonomous desktop sessions, scheduled tasks, and mobile steering strictly to Claude models and Anthropic subscriptions.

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
* **Zero offline local inference:** Cannot switch directly to local quantized weights or alternate BYOK providers when disconnected.
* **Opaque desktop runtime:** Proprietary Swift addons, Electron packaging, and cloud session routers block independent security verification.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Strong defense-in-depth pattern: lightweight Linux VM + guest `bubblewrap` + `seccomp` + egress allowlists. | Always-on `4–8 GB` RAM Linux VM plus Electron Chromium heavily pressures `16 GB` laptops. |
| Folder-scoped `VirtioFS` mounts restrict guest access strictly to user-approved directories. | Retired local Dispatch relay (`Dec 7–11, 2026`) without auto-migrating memory, chats, or schedules. |
| Cohesive chat, structured side-pane artifacts, and recurring scheduled task UX across surfaces. | Zero offline local-inference support; locked to Claude models and Anthropic cloud accounts. |
| Mobile/web monitoring covers cloud-backed Cowork sessions and Projects continuously. | Proprietary Swift addons, Electron shell, and cloud routers block independent security audits. |

| Opportunities | Threats |
| :--- | :--- |
| Replace forced cloud Cowork relays with zero-SaaS `iroh` QUIC P2P + `MLS` RFC 9420 mobile pairing. | Sudden vendor retirements (like Dispatch) strand users relying on closed local/cloud bridges. |
| Default to fast Tier 2 OS sandboxes (`Landlock`/`Seatbelt`) and escalate to Tier 1 microVMs on demand. | Coarse always-on VMs waste gigabytes of RAM even on trivial read-only editing tasks. |
| Keep artifact panes and cron DAG triggers inside `<50 MB` idle `srxd` + native `gpui` `srx-ui`. | Linux `cowork-vm-service` parity lags macOS `Virtualization.framework` GA maturity. |
| Enforce deterministic `TrustRank x ActionRisk` rules instead of opaque runtime injection monitors. | Cloud-only mobile steering routes private session context through vendor infrastructure. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Replicate folder-scoped mounts, egress allowlists, and artifact panes inside `MIT` pure-Rust `srx-sandbox` + `srx-ui` (`<50 MB` idle `srxd`).
* **WO (Weaknesses + Opportunities):** Replace the always-on `4–8 GB` VM and retired Dispatch relay with tiered `SandboxProvider` and self-hosted `iroh` + `MLS` mobile pairing.
* **ST (Strengths + Threats):** Keep model-neutral local inference (`srx-llm`) plus optional `claude-agent-acp` interop so vendor retirements never halt workflows.
* **WT (Weaknesses + Threats):** Never force cloud-hosted sessions or ship coarse gigabyte-scale VM overhead for baseline local developer tasks.

## Competitive Positioning and TCO

| Dimension | Claude Desktop / Cowork | Direct Rivals (`openai-codex-app` / `devin`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Proprietary; bundled with Claude Pro / Max / Ultra / Enterprise plans. | `codex-app`: ChatGPT tiers. `devin`: `$0`–`$200`/mo + ACU. | `MIT` pure-Rust core; zero desktop fee with local `srx-llm` or BYOK. |
| **Idle Footprint** | Electron + `~2 GB` rootfs / `4–8 GB` RAM VM (exact peak `Undisclosed`). | `codex-app`: Electron (`Unmeasured`). `devin`: cloud microVMs. | `<50 MB` idle `srxd` + lazy Tier 2 OS / Tier 1 microVM on demand. |
| **Offline / Air-Gap** | Zero offline local inference; post-Dispatch steering requires cloud. | Both rely primarily on vendor cloud APIs. | 100% air-gapped local + zero-SaaS `iroh` P2P mobile steering. |
| **Extensibility** | Embedded Claude Code CLI, `MCP` connectors, scheduled tasks, artifacts. | `codex-app`: `codex-app-server` WS. `devin`: `ACP` + `DeepWiki`. | `MCP`, `ACP` v2, Task DAG IR crons, `WASI 0.3`, and `Cedar`. |
| **Governance / License** | Proprietary closed-source desktop app (HIPAA zip export excluded). | Both proprietary closed platforms. | `MIT` core repo with user-owned local exports and zero lock-in. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Displaced Dispatch User** | Steer local desktop agent tasks from mobile without vendor-cloud mandates. | Dispatch retired `Dec 2026` with only a 30-day manual export window. | Low: local `.zip` exports and `MCP` configs transfer cleanly. | Zero-SaaS `iroh` QUIC + `MLS` mobile pairing inside `srx-mobile`. |
| **Laptop Power User** | Run sandboxed agent sessions alongside local compilers, Docker, and local LLMs. | Always-on `4–8 GB` Linux VM + Electron starves `16 GB` laptops. | Low: standard folder-mount lists map straight to `srx-sandbox`. | Tier 2 OS default (`Landlock`/`Seatbelt`), Tier 1 microVM on demand. |
| **Security / HIPAA Compliance** | Audit isolation boundaries, injection rules, and data export controls completely. | Opaque Swift addons, closed injection recall (`Undisclosed`), HIPAA zip limit. | Medium: enterprise plan contracts and org connectors. | Auditable `MIT` Rust + `TrustRank x ActionRisk` + signed receipts. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Claude Desktop | Current Mitigation (Post-Dispatch) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `MCP` connector or spoofed host-VM pipe injects commands. | `stdin`/`stdout` pipe IPC inside Electron -> Linux VM. | Framed `srx-proto` over permissioned `UDS`/`vsock` + pinned `srx-mcp`. |
| **Tampering** | Indirect prompt injection alters files inside mounted `VirtioFS` folder. | Guest `bubblewrap`, `seccomp`, and runtime injection monitor. | Deterministic `TrustRank x ActionRisk` non-amplification in `Cedar`. |
| **Repudiation** | Retired Dispatch tasks lose local history or scheduled execution proof. | 30-day manual export (`Copy to project` / `.zip`). | Permanent local hash-chained `srx-audit.db` WAL under user control. |
| **Information Disclosure** | Post-Dispatch cloud Cowork syncs private session context to vendor servers. | Egress domain allowlists inside guest VM; cloud session sync. | Default `AirgapLocal` + `iroh`/`MLS` blind mailboxes (zero vendor read). |
| **Denial of Service** | Always-on `4–8 GB` guest VM + Electron exhausts laptop RAM quickly. | Fixed VM resource sizing (`~2 GB` rootfs, `4–8 GB` RAM). | `Resource Lease Broker` allocates Tier 1 microVMs lazily within budget. |
| **Elevation of Privilege** | Compromised `MCP` connector escapes guest VM or abuses broad home mount. | Folder-scoped `VirtioFS` mounts + `bubblewrap` + `seccomp`. | Strict per-lease mounts + zero ambient secrets + signed declassification. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Vendor retires local relay feature (realized)** | High | High | Mobile workflows, local schedules, and chats break abruptly. | Shutdown notice (`Dec 7–11, 2026`) and 30-day export clock. | Use open `MIT` `iroh` + `MLS` pairing immune to SaaS retirement. |
| **Always-on `4–8 GB` VM starves `16 GB` laptop** | Medium | High | Swapping stalls compilers, Docker, and desktop UI. | High memory pressure from VM + Electron PIDs. | Default to lightweight Tier 2 OS sandbox; boot microVMs lazily. |
| **Prompt injection slips past opaque monitor** | High | Medium | Unintended file mutation or egress inside mounted folder. | `Undisclosed` recall; discovered via diff or egress log. | Enforce deterministic `Cedar` `TrustRank x ActionRisk` invariant. |
| **Linux VM backend lags macOS GA parity** | Medium | Medium | Inconsistent isolation across Linux vs. macOS teammates. | `cowork-vm-service` startup or mount error. | Ship unified 3-OS `SandboxProvider` with `srx doctor` badges. |
| **Missed 30-day window loses Dispatch history** | Medium | Medium | Unexported chats and local schedules permanently deleted. | Account expiration alert post-retirement. | Keep all session/audit data locally in open SQLite + Markdown. |
| **Cloud outage halts post-Dispatch Cowork** | Medium | Medium | Mobile/web clients cannot reach active sessions. | Cloud sync error in desktop/mobile UI. | Route directly over LAN/`iroh` P2P with zero cloud dependency. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Claude Pro, Max, Ultra, and Enterprise users who run GUI chat, artifact panes, and scheduled Cowork tasks on laptops. |
| **Positioning & Messaging** | Desktop workspace pairs folder-scoped `VirtioFS` Linux VMs, guest `bubblewrap` and `seccomp`, artifacts, and cloud Cowork mobile sync. |
| **Distribution & Acquisition Channels** | Direct `claude.ai/download` installer, Anthropic web workspace, and companion mobile apps across macOS, Windows, and Linux. |
| **Pricing, Packaging & Monetization** | Proprietary Electron shell bundled inside paid Claude Pro, Max, Ultra, and Enterprise plans (`Undisclosed` standalone desktop share). |
| **Sales Motion & Adoption Loop** | Solo users adopt chat and artifacts locally, attach MCP connectors, and expand into team Projects and scheduled Cowork sessions. |
| **Ecosystem, Partnerships & Moats** | Embedded Claude Code CLI, macOS `@ant/claude-swift` VMs, and cross-device cloud Cowork sync lock workflows to Anthropic. |
| **Retention, Expansion & Risks** | Multi-surface Projects retain teams; December 2026 Dispatch retirement, `4–8 GB` VM memory strain, and HIPAA zip limits erode trust. |

### Sharbh Counter-GTM Playbook

* Target `16 GB` laptop developers starved by Electron plus `4–8 GB` VMs and users displaced by Anthropic's December 2026 Dispatch shutdown.
* Migrate `.zip` exports and `MCP` configs into `MIT` `srx-ui` (`<50 MB` `srxd`, `FF-UI-002`), `srx-sandbox` (`ADR-0004`), and `srx-collab` (`iroh` + `MLS`, `ADR-0005`, `ADR-0006`).
* Guarantee local-first `AirgapLocal` artifacts, offline `srx-llm` inference (`ADR-0003`), and `TrustRank x ActionRisk` rules (`ADR-0007`) immune to SaaS shutdowns.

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
