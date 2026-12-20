# ToolHive

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [stacklok/toolhive](https://github.com/stacklok/toolhive)
* **Access & License:** **Apache-2.0** (`stacklok/toolhive`, `stacklok/toolhive-core`)
* **Language / Stack:** Go (`thv` CLI, desktop app, gateway/proxy, registry server, Kubernetes operator with `MCPServer`/`VirtualMCPServer` CRDs); shared packages in `toolhive-core` (OCI image/skill handling, CEL policy evaluation, OTel metrics)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ToolHive** (`stacklok/toolhive`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stacklok/toolhive` | SPDX `Apache-2.0` | release `v0.81.0` | stars `2,401` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

ToolHive runs each MCP server inside an isolated container and wraps lifecycle, secret storage, and policy checks around it.

* **Container-per-MCP isolation:** Orchestrates local containers over Docker, Podman, Colima, or Rancher Desktop (experimental) Unix sockets so MCP server processes cannot read host files directly.
* **Secret encryption and injection:** Encrypts stored secrets locally using Argon2id key derivation, keeps the master key in the OS keyring (macOS Keychain, Linux Secret Service/GNOME Keyring/KWallet), and injects credentials into containers only as runtime environment variables.
* **Cluster integration:** Includes a Kubernetes operator defining `MCPServer` and `VirtualMCPServer` CRDs alongside shared CEL policy evaluation and OTel metric packages in `toolhive-core`.

---

## Architectural Trade-offs & Limitations

* **Container daemon requirement:** Local sandboxing requires Docker, Podman, Colima, or Rancher Desktop running on the developer machine, adding startup latency, memory overhead, and setup friction.
* **Go binary boundary:** Cannot be linked natively into a pure-Rust crate graph; requires out-of-process invocation via `thv` CLI or HTTP/MCP endpoints.
* **Environment-variable secret exposure:** Passing plaintext credentials into container `/proc/<pid>/environ` exposes secrets to any process or compromised MCP server code running inside that container (and to debug/crash dumps of the child).
* **CEL vs. Cedar policy divergence:** Using CEL inside ToolHive alongside Z3-analyzable `Cedar` policies inside Sharbh introduces policy drift if both evaluate overlapping rules independently.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Practical container-per-server isolation model for teams already standardized on Docker/Podman or Kubernetes `MCPServer` CRDs.
* OS-keyring master key paired with Argon2id key derivation prevents storing raw plaintext secret files on disk.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Users who already operate `thv` or Kubernetes `MCPServer` fleets can attach ToolHive over explicit MCP/HTTP endpoints behind Sharbh's single `AgentPolicyGate` hop, `Cedar` authorization, and host egress proxy.
* **Native local isolation without a container daemon:** For solo macOS/Linux workflows, Sharbh replaces mandatory Docker daemons with lightweight OS-native sandboxing (`Landlock`/microVM) and disposable Rust workers, keeping cold starts fast and offline operation intact.
* **No plaintext secrets in child environments:** Sharbh adapts the OS-keyring + Argon2id pattern using a short-lived Rust Argon2id helper and injects credentials strictly at the host credential-injecting egress proxy — never placing plaintext API keys inside child `/proc/<pid>/environ`.
* **Cluster isolation:** Any Kubernetes CRD bridge stays outside `srxd` inside lazily spawned `srx-cluster` (no Go or Kubernetes dependencies in core).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never requires Docker, Podman, or Colima as a prerequisite to run local MCP tools.
* Never passes plaintext provider secrets into child process environments where compromised MCP servers can exfiltrate them.
* Never duplicates policy enforcement with competing CEL and `Cedar` engines; `srx.policy_applied=true` marks Sharbh's single `AgentPolicyGate` boundary.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
