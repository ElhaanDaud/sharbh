# Coder

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [coder/coder](https://github.com/coder/coder)
* **Access & License:** Strong network copyleft self-hosted core, **AGPL-3.0** (`coder/coder`); enterprise RBAC/governance features **Commercial** (JWT license key)
* **Language / Stack:** Go (`coderd` control plane, `provisionerd` `Terraform` runner, in-workspace agent daemon), `PostgreSQL`, `Terraform` templates, `WireGuard` tunneling
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Coder** (`coder/coder`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `coder/coder` | SPDX `AGPL-3.0` | release `v2.39.7` | stars `17,684` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Coder (`v2.39.7`) is a self-hosted `AGPL-3.0` platform that provisions remote Cloud Development Environments (`CDEs`) and isolated AI coding-agent workspaces from version-controlled `Terraform` templates across `Docker`, `Kubernetes`, `Nomad`, and cloud VMs.

* **`Terraform`-defined workspaces:** Uses standard `Terraform` templates as single source of truth so platform teams codify base images, CPU/RAM limits, and security baselines.
* **Infrastructure-agnostic runners:** Provisions containers, Kubernetes pods, or full cloud VMs (such as AWS EC2) across on-premise or multi-cloud infrastructure.
* **`WireGuard` encrypted tunnels:** Connects developers to remote workspaces over `Tailscale`-derived `WireGuard` tunnels without exposing raw public SSH ports.
* **Flexible IDE attachment:** Attaches via `VS Code` (desktop or browser), `JetBrains` IDEs, or standard `SSH`/CLI—avoiding browser-only lock-in.
* **Autostop and lifecycle schedules:** Suspends or stops idle workspaces automatically based on inactivity timers to curb cloud compute bills.
* **Prebuilt workspace pools:** Pre-clones repos, dependencies, and build artifacts ahead of developer requests for fast boot times.
* **Control-plane agent loop (`Coder Tasks` / `Coder Agents`):** Runs AI agent loops inside `coderd` rather than developer containers so LLM API keys never enter untrusted workspaces.
* **Centralized AI gateway and firewall:** Routes workspace model traffic through governed gateways with process-level outbound egress controls.
* **Input parameters and secret injection:** Prompts developers for branch/size parameters at launch and scopes per-user secrets cleanly.
* **Enterprise tier split:** Commercial JWT licenses unlock advanced RBAC, audit compliance, and multi-org governance atop the `AGPL-3.0` core.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `coder` Go CLI manages logins, workspace creation, `ssh`, port forwarding, templates, and AI tasks. |
| TUI | Partial | Interactive CLI prompts and log streams; primary UI runs in web portal. |
| Desktop GUI | None | Connects desktop IDEs (`VS Code`, `JetBrains`) over `SSH`/`WireGuard` rather than shipping a standalone editor GUI. |
| IDE | Full | First-class remote extensions for `VS Code`, `JetBrains` Gateway, and browser IDEs. |
| Web | Full | Self-hosted `coderd` web portal for workspace templates, dashboards, web terminals, and `Coder Agents`. |
| Mobile | None | No dedicated native mobile client. |
| Tablet | Partial | Browser web terminal/portal reachable on tablets without native touch IDE UX. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Auth and server vars:** `CODER_URL` and `CODER_SESSION_TOKEN` authenticate CLI/SSH clients; `CODER_PG_CONNECTION_URL` points `coderd` at `PostgreSQL`.
* **Autostop policies:** Template parameters control max TTL, schedule windows, and idle shutdown hooks reducing cloud waste.
* **SSH config generator:** `coder config-ssh` writes standard `~/.ssh/config` `ProxyCommand` entries so any local terminal or IDE connects transparently.
* **`AGPL-3.0` compliance boundary:** Modifying Coder and offering it over a network to third parties triggers full source-disclosure obligations under `AGPL-3.0`.

---

## Architecture

```mermaid
flowchart LR
  Dev["Developer / Sharbh Client (SSH / CLI / IDE)"] --> WG["WireGuard Encrypted Tunnel"]
  WG --> Ctrl["coderd Control Plane (Go, AGPL-3.0)"]
  Ctrl --> PG["PostgreSQL State Store"]
  Ctrl --> Keys["Control-Plane LLM Keys + AI Gateway"]
  Ctrl --> Prov["provisionerd (Terraform Templates)"]
  Prov --> WS["Remote Workspace (Docker / K8s / EC2)"]
  Ctrl --> WS
```

* Moving LLM credentials into `coderd` isolates API keys from untrusted workspaces effectively, though carrying `PostgreSQL`, `Terraform`, and `Go` is heavy for solo local laptops.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `17,684` GitHub stars, release `v2.39.7`, pushed `2026-12-20`, license `AGPL-3.0`.
* **Solo vs enterprise footprint:** Deploying `coderd`, `provisionerd`, `Terraform`, and `PostgreSQL` targets shared enterprise clusters rather than single-user `<50 MB` local daemons.
* **Benchmark note:** Sharbh contains no measured workspace boot-time or RSS benchmark run against Coder `v2.39.7`.

---

## Architectural Trade-offs, Security & User Pain Points

* **`AGPL-3.0` strong network copyleft:** Blocks embedding `coderd` or its Go modules inside Sharbh's `MIT` pure-Rust core.
* **Heavy infrastructure footprint:** Running `PostgreSQL`, `Terraform`, and Go control planes is excessive for solo offline laptop workflows.
* **Linux/cloud host anchor:** Remote workspaces target Linux containers/VMs; macOS serves mainly as a client machine.
* **Commercial feature gating:** Enterprise RBAC, audit exports, and governance controls sit behind paid JWT license keys.
* **Offline break:** Cloud-hosted workspaces cannot operate offline when disconnected from the corporate VPN or internet.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature self-hosted enterprise `CDE` platform with reproducible `Terraform` templates and `WireGuard` tunneling.
* Smart security pattern inside `Coder Agents` keeping LLM API keys strictly inside the control plane outside untrusted containers.
* Clean autostop scheduling and prebuilds curb cloud compute waste.

### How Sharbh Outperforms or Uses It
* **Optional enterprise `Interop` only:** Teams operating Coder connect Sharbh as a remote client via CLI, API, or `SSH` (`coder config-ssh`)—never embedding `AGPL-3.0` `coderd` or requiring `PostgreSQL`/`Terraform` locally.
* **Same credential separation in `<50 MB` Rust:** Reimplements control-plane credential isolation natively on solo laptops via `srx-sandbox` and the host credential-injecting egress proxy (`srxd` keeps tokens completely outside Tier 1/2 sandboxes).
* **Offline-first local mode:** Developers work full-speed offline on local CoW worktrees with zero cloud dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `AGPL-3.0` network copyleft or commercial JWT license gates inside core code.
* No mandatory `PostgreSQL` + `Terraform` infrastructure for solo local development.
* No LLM API keys or long-lived Git tokens injected into untrusted workspace environments.

---

## Primary Sources

* [coder/coder GitHub repository](https://github.com/coder/coder)
* [Coder official documentation](https://coder.com/docs)
* [coder/coder releases (v2.39.7)](https://github.com/coder/coder/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
