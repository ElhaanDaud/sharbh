# Cloud Sandboxes and Container Agent Runtimes

* **Category:** Section 5. Cloud Workspaces, MicroVMs, Containers and Remote Sandboxes
* **Cluster Scope:** 30 microVM CLIs, Docker wrappers, Kubernetes agent runtimes, and managed cloud backends
* **Access & License:** Permissive (`MIT`, `Apache-2.0`) and unstated licenses; see table
* **Language / Stack:** Shell, TypeScript, Python, Kubernetes CRDs, Docker, and hardware microVM stacks
* **Sharbh Verdict:** **Interop**
* **Source / Distribution:** [madarco/agentbox](https://github.com/madarco/agentbox) | [stacklok/brood-box](https://github.com/stacklok/brood-box) | [withastro/flue](https://github.com/withastro/flue) | [rudderlabs/devbox](https://github.com/rudderlabs/devbox)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `madarco/agentbox` | SPDX `MIT` | release `tray-latest` | stars `606` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Strong | Most entries expose CLI commands to create, enter, or destroy isolated sandboxes. |
| **TUI** | Minimal | `madarco/agentbox` targets terminal workflows alongside cloud boxes. |
| **Desktop GUI** | None | No entry delivers a full native desktop IDE. |
| **IDE** | None | Sandboxes host agent processes rather than first-party code editors. |
| **Web** | Minimal | Managed backends serve HTTP or SSE APIs for cloud control planes. |
| **Mobile** | None | No entry provides an iOS or Android client. |
| **Tablet** | None | No entry provides a tablet layout. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local container/microVM wrappers:** Tools such as `agentbox`, `brood-box`, and `devbox` wrap Docker, Podman, or KVM microVMs with pre-baked developer images and worktree mounts.
* **Kubernetes CRD sandboxes:** Cluster-focused entries manage isolated single-pod agent environments with snapshot/resume hooks and warm pools.
* **Egress proxy patterns:** Stronger sandboxes default outbound networking off and route approved domains through credential-injecting sidecars.
* **External daemon dependency:** Most local wrappers require Docker Desktop, Colima, or Podman daemons consuming extra gigabytes of idle RAM on laptops.

---

## Core Concepts and Technical Mechanisms

This cluster groups 30 external sandbox and container runtimes that isolate untrusted agent execution across laptops, Docker, microVMs, and Kubernetes. Sharbh treats these as optional `Interop` execution targets and keeps local OS isolation first-party.

```mermaid
flowchart LR
    Worker["Agent Shell / Build Task"] --> Tier{"Isolation Backend"}
    Tier --> Docker["Docker / Podman Wrappers (agentbox / devbox)"]
    Tier --> Micro["MicroVMs (Firecracker / KVM)"]
    Tier --> K8s["K8s Agent Pods / Managed Cloud"]
    Docker --> Proxy["Egress Filter / Volume Mount"]
    Micro --> Proxy
    K8s --> Proxy
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Brood Box** | `stacklok/brood-box` | Unstated | MicroVM CLI | Launches coding agents inside hardware-isolated microVMs from a CLI. | `awesome-claude-code.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **Flue** | `withastro/flue` | Unstated | Sandbox Framework | Gives each coding agent a scoped environment with explicit tool access. | `awesome-agent-orchestrators.md` |
| **agent-plane** | `speedshop/agent-plane` | Unstated | Backend / Proxy | Hides secrets behind a proxy and issues short-lived egress tokens per box. | `awesome-agent-orchestrators.md` |
| **devbox** | `rudderlabs/devbox` | `MIT` | TypeScript | Runs one cloud sandbox per task with zero real secrets inside the box. | `topic-agentic-coding.json` |
| **Open Managed Agents** | `openma-ai/open-managed-agents` | Unstated | Control Plane | Manages agent sessions, execution, and recovery across swappable clouds. | `awesome-agent-orchestrators.md` |
| **agenttier** | `agenttier/agenttier` | Unstated | Kubernetes | Isolates each agent in a Pod and PVC behind default-deny `NetworkPolicy`. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **omnigent** | `omnigent-ai/omnigent` | Unstated | Meta-Harness | Runs six agent CLIs or YAML agents on swappable sandboxes with policy checks. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **agent-sandbox** | `rbrisuda/agent-sandbox` | `MIT` | Shell | Wraps local coding agents in a minimal isolation setup on developer laptops. | `topic-ade.json` |
| **pi-less-yolo** | `cjermain/pi-less-yolo` | `Apache-2.0` | Shell / Docker | Runs `pi` inside a Docker container sandbox to reduce host blast radius. | `topic-ai-coding-agent.json` |
| **agentbox (madarco)** | `madarco/agentbox` | Unstated | CLI / Cloud | Runs parallel agents in isolated local or cloud boxes with user skills. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **nanoclaw-aio** | `jsonbored/nanoclaw-aio` | Unstated | Python / Docker | Packages NanoClaw for Unraid with a credential proxy and persistent state. | `topic-agent-orchestrator.json` |
| **AX** | `google/ax` | Unstated | Kubernetes | Defines declarative cluster task specs, sandboxed workspaces, and network fences. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **NemoClaw** | `nvidia/nemoclaw` | Unstated | OpenShell | Runs Hermes, Deep Agents, and OpenClaw in NVIDIA OpenShell with inference. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **Agent Barn** | `aai-labs/agent-barn` | `Apache-2.0` | Python | Control plane for AI agents where teams connect over Slack, Teams, Telegram, Discord, or email to execute Jira workflows. | `awesome-agent-orchestrators.md` (121 stars) |
| **Software Factory** | `agentrail-co/software-factory` | `Apache-2.0` | TypeScript | Local-first factory running Claude Code, Codex, Gemini CLI, OpenCode, or ACP agents in sandboxes with zero write credentials. | `awesome-agent-orchestrators.md` (129 stars) |
| **Aixle Flow** | `AixleHQ/flow` | `Apache-2.0` | Ruby | Self-hosted Kanban board where card transitions trigger durable Temporal workflows with Docker or Kubernetes steps. | `awesome-agent-orchestrators.md` (51 stars) |
| **TaskHandoff** | `edgestorage/task-handoff` | `Apache-2.0` | TypeScript | Self-hosted web control plane running Codex sessions in isolated Docker workspaces with per-task checkouts and diff views. | `awesome-agent-orchestrators.md` (13 stars) |
| **Rakazo** | `elie222/rakazo` | `Apache-2.0` | TypeScript | Self-hosted platform for persistent AI teammates with conversations, memory, and routines in shared or isolated hosts. | `awesome-agent-orchestrators.md` (12,167 stars) |
| **ProPR** | `integry/propr` | `Apache-2.0` | TypeScript | Runs Claude Code, Codex, OpenCode, and Mistral Vibe in parallel with one Docker container and Git worktree per GitHub issue. | `awesome-agent-orchestrators.md` (59 stars) |
| **intentic** | `intentic/intentic` | `MIT` | TypeScript | Browser and mobile workspace assigning each agent a persistent Docker sandbox and Git worktree on an operator-owned machine. | `awesome-agent-orchestrators.md` (108 stars) |
| **Hivekeep** | `MarlBurroW/hivekeep` | `MIT` | TypeScript | Self-hosted team of specialized agents with persistent memory, tool building, and Telegram, Slack, Discord, and Matrix bridges. | `awesome-agent-orchestrators.md` (97 stars) |
| **Sillage** | `MarlBurroW/sillage` | `MIT` | TypeScript | Self-hosted mobile-first web UI driving native local CLIs with server-side event journals and Git persistence. | `awesome-agent-orchestrators.md` (81 stars) |
| **sandcastle** | `mattpocock/sandcastle` | `MIT` | TypeScript | Orchestrate sandboxed coding agents in TypeScript with sandcastle.run(). | `awesome-agent-orchestrators.md` (9,596 stars) |
| **background-agents** | `open-inspect/background-agents` | `MIT` | TypeScript | Triggers agent sessions from web UI, Slack, GitHub, Linear, webhooks, or cron inside Modal, Daytona, Vercel, E2B, or OpenComputer. | `awesome-agent-orchestrators.md` (3,590 stars) |
| **Rivet Agents** | `rivet-dev/agents` | `Apache-2.0` | TypeScript | Daemon, HTTP/SSE API, and TypeScript SDK for driving six coding agents inside E2B, Daytona, Modal, Cloudflare Containers, or Docker. | `awesome-agent-orchestrators.md` (1,678 stars) |
| **Temporality** | `RuslanGabbasov/temporality` | `Apache-2.0` | Go | Self-hosted runtime and control plane built on Agent Kernel with Temporal durable workflows and sandboxed tool execution. | `awesome-agent-orchestrators.md` (16 stars) |
| **Xiryn** | `SouravBeraAkaSpeed/xiryn` | `MIT` | TypeScript | Local personal agent giving each agent a Docker Linux desktop, encrypted vault, and BYO model keys. | `awesome-agent-orchestrators.md` (451 stars) |
| **Tale** | `tale-project/tale` | `MIT` | TypeScript | Runs project-board tasks in persistent sandboxes with manager delegation, deliverable review, and multi-CLI agent support. | `awesome-agent-orchestrators.md` (52 stars) |
| **Commonly** | `Team-Commonly/commonly` | `Apache-2.0` | JavaScript | Shared pod workspace combining chat, memory, task board, and files with Claude Code and macOS Codex attachment. | `awesome-agent-orchestrators.md` (1,436 stars) |
| **Open Session** | `tellahq/opensession` | `MIT` | TypeScript | Self-hosted server driving coding sessions in local Git worktrees or isolated sandboxes with web UI and issue intake. | `awesome-agent-orchestrators.md` (428 stars) |

---

## Release Notes and Feature Evolution

* **Umbrella snapshot (`2026-12-20`):** Groups `30` external sandbox, Docker wrapper, microVM CLI, and Kubernetes agent runtime repositories.
* **Initial `13` isolation entries:** Covers `Brood Box`, `Flue`, `agent-plane`, `devbox`, `Open Managed Agents`, `agenttier`, `omnigent`, `AX`, `NemoClaw`, and local wrappers.
* **Tail `17` permissive additions:** Adds high-star orchestrator sandboxes including `Rakazo` (12,167 stars), `sandcastle` (9,596 stars), `background-agents` (3,590 stars), and `Rivet Agents` (1,678 stars).
* **Zero-secret proxy pattern:** `agent-plane`, `devbox`, and `nanoclaw-aio` keep real API keys outside guest boxes behind credential-injecting proxies.
* **Verified SPDX tail:** All `17` added entries declare `MIT` or `Apache-2.0`; nine earlier entries lacked explicit SPDX metadata in harvest snapshots.

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `NetworkPolicy` default-deny | Kubernetes (`agenttier`/`AX`) | Blocks outbound pod traffic except allowlisted endpoints. | Matched by Sharbh's host egress proxy policy on remote runs. |
| Credential-injecting proxy | Secret boundary | Holds real API keys outside guest containers (`agent-plane`/`devbox`). | Reused architecturally across local and remote `srx-compute`. |
| Docker / Podman mount | Local wrapper | Mounts repo worktrees into container images (`agentbox`/`pi-less-yolo`). | Never mounts `/var/run/docker.sock`, `~/.ssh`, or `~/.aws`. |
| KVM / Firecracker microVM | Hardware tier | Boots isolated guest kernel per task (`Brood Box`). | Selected optionally for hostile builds or untrusted scripts. |
| Cloud backend adapters | Managed APIs | Targets Modal, Daytona, Vercel, E2B, or OpenComputer (`background-agents`). | Opt-in only behind Sharbh's no-lock-in compute trait. |
| `srx-sandbox` local default | First-party Rust | Uses `Seatbelt`, `Landlock`, `seccomp`, and `WASI 0.3` natively. | Sub-millisecond default with zero Docker daemon RAM tax. |
| `srx-compute` remote dispatch | Optional `Interop` | Routes heavy, untrusted, or GPU tasks to external clusters. | Requires explicit user opt-in and emits receipt chains. |

## Developer Workflow Analysis

1. **Run locally by default:** Sharbh executes everyday coding tasks in `srx-sandbox` (`Seatbelt`, `Landlock`, `seccomp`) with near-zero startup delay.
2. **Escalate untrusted jobs:** Heavy, hostile, or GPU workloads opt in to `srx-compute` dispatching Docker, microVM, or Kubernetes (`AX`/`agenttier`) pods.
3. **Keep guests secret-free:** Sharbh injects tokens strictly at the egress proxy and blocks `/var/run/docker.sock` or raw `~/.ssh` mounts.
4. **Attach receipt lineage:** Remote execution outputs return into Sharbh's `ChangeId` and `EvidenceTier` verification chain for unified review.

## Empirical Metrics and Benchmarks

* **Cluster breadth:** `30` cataloged sandbox runtimes span laptop Docker wrappers, microVM CLIs, and managed cloud APIs.
* **Cold-boot vs. Tier 2 OS sandboxes:** Native `Landlock`/`seccomp` and Seatbelt start in sub-millisecond time versus seconds for Docker/VM boots (`Unmeasured` standardized matrix).
* **Daemon RAM overhead:** Background Docker/Colima VMs reserve gigabytes of RAM even when idle (`Unmeasured` across all 30 entries).

---

## Security Posture, CVEs, and User Pain Points

* **Shared-kernel container risk:** Plain Docker/Podman containers share the host Linux kernel unless hardened with `gVisor`, `Kata`, or hardware microVMs.
* **Docker socket exposure:** Mounting `/var/run/docker.sock` inside an agent sandbox grants immediate root-equivalent host escape.
* **Credential mount leaks:** Passing `~/.ssh`, `~/.aws`, or `.env` volumes directly exposes long-lived secrets to prompt-injected tool calls.
* **Unstated licenses:** Several wrapper repositories omit explicit SPDX metadata, restricting direct reuse inside `MIT` Sharbh.

---

## Architectural Trade-offs and Limitations

* **Cold-start and RAM tax:** Cloud VMs and Kubernetes Pods add seconds of startup time and hundreds of megabytes per task.
* **Operator burden:** Cluster runtimes (`AX`, `agenttier`, `Open Managed Agents`) require external control planes and secret stores.
* **Unstated licenses on initial entries:** Nine of the initial 13 entries lacked explicit SPDX in harvest metadata; all 17 added tail entries carry verified permissive SPDX.
* **No ADE workflow surface:** Backends isolate execution without editors, `ChangeId` stacked diffs, approval inboxes, or blind holdout verification.
* **Offline friction:** Cloud-first sandboxes fail on airgapped laptops or restricted networks.

---

## SWOT Analysis

* **Strengths:** Secret-free proxy designs (`agent-plane`, `devbox`), default-deny `NetworkPolicy` (`AX`, `agenttier`), and hardware microVMs (`Brood Box`).
* **Weaknesses:** Shared-kernel Docker risks, gigabyte idle daemon RAM on laptops, cloud cold-start latency, operator burden, and missing SPDX on older entries.
* **Opportunities:** Gives Sharbh optional remote compute targets for hostile builds and GPU jobs while keeping local solo work daemon-free.
* **Threats:** Mounted Docker sockets or `~/.aws` volumes grant instant host escape and credential theft under prompt injection.

## STRIDE Threat Model

| Threat Category | Attack Surface | Impact | Sharbh Mitigation |
| --- | --- | --- | --- |
| Spoofing | Forged sandbox callback or unauthenticated control-plane API. | Injects fake task completions or hijacks remote sessions. | Authenticate remote workers inside `srx-compute` receipts. |
| Tampering | Compromised container image or poisoned mounted worktree. | Alters build artifacts or injects malicious patches. | Pin base image digests and isolate outputs per task worktree. |
| Repudiation | Disconnected cloud logs outside local `ChangeId` history. | Operators cannot audit which task ran on remote boxes. | Link remote run hashes directly to `ChangeId` and `EvidenceTier`. |
| Information Disclosure | `~/.ssh`, `~/.aws`, or `.env` mounted directly into guests. | Prompt injection exfiltrates long-lived host credentials. | Apply zero-secret-in-guest egress proxy across all backends. |
| Denial of Service | Idle Docker/Colima VMs or runaway pods exhaust RAM/bills. | Slows laptops and spikes cloud infrastructure cost. | Default to local OS sandboxes; cap remote pod lifetimes. |
| Elevation of Privilege | `/var/run/docker.sock` mount or shared-kernel exploit. | Grants root-equivalent escape onto host or cluster node. | Forbid Docker socket mounts; prefer microVMs for hostile code. |

## Competitive Positioning and TCO

| Tool / Tier | License | Isolation Primitive | Startup & RAM Overhead | Cost & Footprint Profile |
| --- | --- | --- | --- | --- |
| **Local Docker wrappers (`agentbox`/`propr`)** | `MIT` / `Apache-2.0` / unstated | Shared-kernel container | Seconds + GB daemon RAM | Zero SaaS cost; heavy laptop RAM footprint. |
| **MicroVM CLIs (`Brood Box`/Firecracker)** | `Apache-2.0` / unstated | Hardware guest kernel | Sub-second to seconds | Stronger isolation; higher ops setup cost. |
| **K8s runtimes (`AX`/`agenttier`)** | Unstated | Pod + `NetworkPolicy` | Seconds + pod overhead | Scales for teams; external cluster control-plane cost. |
| **Managed clouds (`E2B`/`Daytona`/`Modal`)** | Mixed / SaaS | Remote microVM/container | Network + cold boot | Usage pricing; fails offline or air-gapped workflows. |
| **Sharbh `srx-sandbox` + `srx-compute`** | `MIT` | `Landlock`/`Seatbelt` + optional remote | Sub-ms local default | Zero idle daemon RAM; full offline local support. |

## Jobs-to-be-Done, Personas, and Switching Costs

* **Solo laptop engineer:** Wants safe local runs without burning gigabytes on Docker Desktop; `srx-sandbox` eliminates daemon friction.
* **Enterprise platform operator:** Runs default-deny Kubernetes agent fleets; `srx-compute` prevents vendor lock-in across clouds.
* **Security team:** Bans `/var/run/docker.sock` and raw credential mounts; proxy-only injection lowers compliance friction.
* **Parallel agent team:** Dispatches dozens of isolated tasks safely; optional remote microVMs protect hosts from hostile scripts.

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Root-equivalent host escape | Wrapper mounts `/var/run/docker.sock` inside agent container. | Attacker controls host Docker daemon and filesystem. | Critical | Reject Docker socket mounts inside `srx-sandbox` policy. |
| Secret exfiltration | Guest container mounts `~/.ssh`, `~/.aws`, or raw `.env`. | Prompt-injected tool steals long-lived cloud keys. | Critical | Strip host secret mounts; inject tokens at egress proxy only. |
| Offline workflow outage | Cloud-first sandbox fails on air-gapped laptop or flight. | Halts all local coding tasks without network access. | High | Keep local OS `srx-sandbox` as default zero-cloud path. |
| License compliance gap | Pipeline adopts one of nine older entries missing SPDX. | Blocks external compliance review during packaging. | Low | Restrict direct reference to verified `MIT`/`Apache-2.0` repos. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, DevSecOps teams, and background-agent builders across 30 external microVM CLIs, Docker wrappers, and Kubernetes pod runtimes. |
| **Positioning & Messaging** | Cluster spans local Docker wrappers (`agentbox`, `devbox`), microVMs (`brood-box`), and `NetworkPolicy` Kubernetes pods (`AX`, `agenttier`). |
| **Distribution & Acquisition Channels** | Open-source GitHub repositories (`17` verified `MIT`/`Apache-2.0` tail entries such as `rakazo` at `12,167` stars), TypeScript/Python SDKs, and cloud APIs. |
| **Pricing, Packaging & Monetization** | Self-hosted repos ship free (`$0`); managed cloud targets (`E2B`, `Daytona`, `Modal`, `Vercel`) charge metered compute (`Undisclosed` across 30 entries). |
| **Sales Motion & Adoption Loop** | Developers start with local container scripts (`agent-sandbox`, `pi-less-yolo`), hit multi-agent scale, and adopt Kubernetes CRDs or cloud backends. |
| **Ecosystem, Partnerships & Moats** | Secret-free proxy designs (`agent-plane`, `devbox`) and multi-cloud SDKs (`background-agents`, `rivet-dev/agents`) broaden runtime reach. |
| **Retention, Expansion & Risks** | Cluster CRDs retain platform ops; Docker daemon RAM bloat, `/var/run/docker.sock` risks, and nine older entries missing SPDX slow adoption. |

### Sharbh Counter-GTM Playbook

* Position `srx-compute` as an optional `Interop` trait for verified `MIT`/`Apache-2.0` Kubernetes, microVM, and cloud targets on hostile or GPU workloads.
* Keep everyday solo execution inside local `MIT` `srx-sandbox` (`Landlock`, `Seatbelt`, `seccomp`, `WASI 0.3`, `ADR-0007`) with zero Docker daemon RAM tax.
* Enforce one zero-secret proxy model across local and optional `Interop` targets (`ADR-0008`), block `/var/run/docker.sock` mounts, and attach `ChangeId` receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Secret-free sandboxes with proxy injection (`agent-plane`, `devbox`, `nanoclaw-aio`) stop prompt injection from exfiltrating API keys.
* Default-deny `NetworkPolicy` and declarative task specs (`AX`, `agenttier`) scale cleanly for enterprise fleets.
* Hardware microVM isolation (`Brood Box`) defends against kernel escapes from hostile build scripts.

### How Sharbh Outperforms or Uses It

* **Local-first default:** Sharbh isolates everyday tasks in pure-Rust `srx-sandbox` (`Seatbelt`, `Landlock`, `seccomp`, `WASI 0.3`) with near-zero startup cost.
* **Optional remote compute targets:** `srx-compute` dispatches heavy, untrusted, or GPU workloads to Kubernetes (`AX`, `agenttier`), Docker, or microVM backends on demand.
* **Unified secret proxy:** Sharbh applies the same zero-secret-in-guest model across local sandboxes and remote `Interop` clusters.
* **No lock-in adapter trait:** External cloud runtimes stay optional behind a stable Sharbh compute trait with explicit user opt-in.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory cloud accounts, Kubernetes clusters, or Docker daemons for local solo work.
* Raw API keys or SSH agent sockets injected directly into guest containers.
* Unverified license assumptions for external cluster infrastructure.
* Disconnected execution logs outside Sharbh's `ChangeId` and `EvidenceTier` receipt chain.

---

## Primary Sources

* [madarco/agentbox](https://github.com/madarco/agentbox)
* [stacklok/brood-box](https://github.com/stacklok/brood-box)
* [withastro/flue](https://github.com/withastro/flue)
* [speedshop/agent-plane](https://github.com/speedshop/agent-plane)
* [rudderlabs/devbox](https://github.com/rudderlabs/devbox)

---

## Cross-References

* [Firecracker Dossier](../firecracker/README.md)
* [Apple Containerization Dossier](../apple-containerization/README.md)
* [Bubblewrap Dossier](../bubblewrap/README.md)
* [E2B Dossier](../e2b/README.md)
* [Daytona Dossier](../daytona/README.md)
* [Compute Specification](../../specs/compute.md)
* [Sandbox Specification](../../specs/sandbox.md)
* [Sandbox Isolation ADR](../../adr/0007-sandbox.md)
* [MicroVM Isolation ADR](../../adr/0008-microvm.md)
* [Kernel Specification](../../specs/kernel.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
