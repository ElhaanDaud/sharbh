# Cloud Sandboxes and Container Agent Runtimes

* **Category:** Section 5. Cloud Workspaces, MicroVMs, Containers and Remote Sandboxes
* **Cluster Scope:** 13 microVM CLIs, Docker wrappers, Kubernetes agent runtimes, and managed cloud backends
* **Access & License:** Permissive (`MIT`, `Apache-2.0`) and unstated licenses; see table
* **Language / Stack:** Shell, TypeScript, Python, Kubernetes CRDs, Docker, and hardware microVM stacks
* **Sharbh Verdict:** **Interop**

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

---

## Core Concepts and Technical Mechanisms

This cluster groups 13 external sandbox and container runtimes that isolate untrusted agent execution across laptops, Docker, microVMs, and Kubernetes. Sharbh treats these as optional `Interop` execution targets and keeps local OS isolation first-party.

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

---

## Architectural Trade-offs and Limitations

* **Cold-start and RAM tax:** Cloud VMs and Kubernetes Pods add seconds of startup time and hundreds of megabytes per task.
* **Operator burden:** Cluster runtimes (`AX`, `agenttier`, `Open Managed Agents`) require external control planes and secret stores.
* **Unstated licenses across nine entries:** Nine of 13 repositories lack explicit SPDX licenses in harvest metadata. Audit before any integration.
* **No ADE workflow surface:** Backends isolate execution without editors, `ChangeId` stacked diffs, approval inboxes, or blind holdout verification.
* **Offline friction:** Cloud-first sandboxes fail on airgapped laptops or restricted networks.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Secret-free sandboxes with proxy injection (`agent-plane`, `devbox`, `nanoclaw-aio`) stop prompt injection from exfiltrating API keys.
* Default-deny `NetworkPolicy` and declarative task specs (`AX`, `agenttier`) scale cleanly for enterprise fleets.
* Hardware microVM isolation (`Brood Box`) defends against kernel escapes from hostile build scripts.

### How Sharbh Uses This as Interop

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

## Cross-References

* [Firecracker Dossier](../firecracker/README.md)
* [Apple Containerization Dossier](../apple-containerization/README.md)
* [Bubblewrap Dossier](../bubblewrap/README.md)
* [E2B Dossier](../e2b/README.md)
* [Daytona Dossier](../daytona/README.md)
* [Compute Specification](../../specs/compute.md)
* [Sandbox Specification](../../specs/sandbox.md)
* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
