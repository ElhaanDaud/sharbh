# ToolHive

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [stacklok/toolhive](https://github.com/stacklok/toolhive)
* **Access & License:** Open-source, **Apache-2.0** (`stacklok/toolhive` and `stacklok/toolhive-core`)
* **Language / Stack:** Go (`thv` CLI, desktop UI, gateway proxy, registry server, and Kubernetes operator) with shared `toolhive-core` packages (OCI handling, CEL policies, OTel metrics)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ToolHive** (`stacklok/toolhive`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stacklok/toolhive` | SPDX `Apache-2.0` | release `v0.81.0` | stars `2,401` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

ToolHive (`v0.81.0`) isolates each MCP server inside a container and centralizes lifecycle management, secret storage, policy checks, and telemetry.

* **Container-per-MCP isolation:** Runs servers over Docker, Podman, Colima, or Rancher Desktop sockets so MCP code cannot read host files directly.
* **Kubernetes operator CRDs:** Defines `MCPServer`, `MCPRemoteProxy`, and `VirtualMCPServer` (`vMCP`) custom resources for fleet management and unified MCP aggregation.
* **Semantic tool search:** Indexes registered MCP tool catalogs to return only relevant tool definitions per prompt (project docs claim up to roughly 85% token reduction).
* **Encrypted secret store:** Derives encryption keys with `Argon2id`, stores master keys in the OS keyring (`Keychain`, `Secret Service`, `KWallet`), and injects secrets at runtime.
* **Registry server:** Publishes curated, vetted MCP server definitions with pinned container images and default permission profiles.
* **Telemetry emission:** Exports OpenTelemetry traces and Prometheus metrics via shared packages in `toolhive-core`.
* **CEL policy evaluation:** Evaluates authorization expressions using Common Expression Language inside `toolhive-core`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `thv` Go CLI manages `run`, `list`, `stop`, `rm`, `secret`, `registry`, and proxy lifecycle. |
| TUI | None | Standard CLI output; desktop UI serves graphical workflows. |
| Desktop GUI | Full | ToolHive desktop application provides visual server catalog, container status, and secret controls. |
| IDE | Partial | Configures MCP client endpoints for VS Code, Cursor, Claude, and compatible editors. |
| Web | Partial | Registry and proxy admin endpoints expose status and metrics over HTTP. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Custom container socket:** `thv` auto-detects Docker, Podman, Colima, or Rancher Desktop sockets and honors `DOCKER_HOST`.
* **Permission profile flag:** `--permission-profile` restricts mounted host paths and outbound network access for each container.
* **Virtual aggregation (`vMCP`):** `VirtualMCPServer` CRD merges multiple downstream MCP servers behind one authenticated endpoint.
* **Secret CLI scope:** `thv secret set` stores encrypted credentials in the OS-keyring-backed vault instead of plaintext config files.

---

## Architecture

```mermaid
flowchart LR
  Agent["srx-agent"] --> Gate["AgentPolicyGate + Cedar (srx.policy_applied=true)"]
  Gate --> Proxy["Host Egress Proxy (Secret Injection)"]
  Proxy --> THV["thv CLI / VirtualMCPServer (Out-of-Process)"]
  THV --> Cont["Container Runtime (Docker / Podman / Colima)"]
  THV --> OTel["OTel Traces and Prometheus Metrics"]
```

* Out-of-process integration preserves teams' existing `thv` or `VirtualMCPServer` fleets while keeping Sharbh free of mandatory Docker daemons.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,401` GitHub stars, release `v0.81.0`, pushed `2026-12-19`, SPDX license `Apache-2.0` (`stacklok/toolhive`).
* **Token savings claim:** ToolHive documentation reports semantic tool search cuts prompt tool-definition tokens by up to roughly 85% on large registries.
* **Benchmark note:** Sharbh contains no measured cold-start latency comparison between `thv` container isolation and native `Landlock`/microVM worker isolation.

---

## Architectural Trade-offs, Security & User Pain Points

* **Mandatory container daemon:** Local isolation requires Docker, Podman, Colima, or Rancher Desktop, adding RAM footprint and cold-start delay.
* **Go binary boundary:** Cannot link directly inside Sharbh's pure-Rust Cargo graph; requires external `thv` CLI or HTTP/MCP transport.
* **Env-var secret exposure:** Injecting plaintext secrets into container `/proc/<pid>/environ` exposes credentials to compromised MCP server code and debug dumps.
* **Policy engine drift:** Running ToolHive CEL expressions alongside Sharbh `Cedar` policies creates divergent authorization behavior if both apply independently.
* **Double-hop latency:** Chaining `VirtualMCPServer` behind local proxies adds extra serialization and network hops unless explicitly demarcated.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean container-per-server isolation model for teams standardized on Docker, Podman, or Kubernetes `MCPServer` and `VirtualMCPServer` CRDs.
* OS-keyring master key paired with `Argon2id` derivation keeps encrypted secret stores off disk in plaintext.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** Attaches existing `thv` or `vMCP` endpoints behind Sharbh's single `AgentPolicyGate` hop, `Cedar` rules, and host egress proxy.
* **Daemonless local isolation:** Solo macOS and Linux laptops use native OS sandboxing (`Landlock`/microVM) and disposable Rust workers with zero Docker prerequisite.
* **Proxy-only secret injection:** Adapts `Argon2id` plus OS-keyring storage inside a short-lived Rust helper and injects credentials only at the host egress proxy — never into child `/proc/<pid>/environ`.
* **Cluster boundary:** Kubernetes CRD bridges remain strictly inside lazily spawned `srx-cluster`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory Docker, Podman, or Colima daemon for local MCP execution.
* No plaintext API keys injected into child process environments.
* No competing CEL and `Cedar` policy passes; `srx.policy_applied=true` marks Sharbh's single `AgentPolicyGate` decision.

---

## Primary Sources

* [stacklok/toolhive GitHub repository](https://github.com/stacklok/toolhive)
* [stacklok/toolhive-core GitHub repository](https://github.com/stacklok/toolhive-core)
* [ToolHive official documentation](https://docs.stacklok.com/toolhive)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
