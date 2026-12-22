# Coder

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [coder/coder](https://github.com/coder/coder)
* **Access & License:** Strong network copyleft self-hosted core, **AGPL-3.0** (`coder/coder`); enterprise RBAC/governance features **Commercial** (JWT license key)
* **Language / Stack:** Go (`coderd` control plane, `provisionerd` `Terraform` runner, in-workspace agent daemon), `PostgreSQL`, `Terraform` templates, `WireGuard` tunneling
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Coder** (`coder/coder`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `coder/coder` | SPDX `AGPL-3.0` | release `v2.39.7` | stars `17,692` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v2.39.7`, pushed `2026-12-20`):** Upstream maintains `17,684` GitHub stars under strong network copyleft `AGPL-3.0` (enterprise RBAC/governance commercial via JWT).
* **`Terraform` workspace templates:** Standardizes base images, CPU/RAM limits, and security baselines across `Docker`, `Kubernetes`, `Nomad`, and cloud VMs.
* **`WireGuard` zero-port access:** Connects desktop IDEs (`VS Code`, `JetBrains`) and `SSH`/CLI clients without exposing public SSH ports.
* **Control-plane `Coder Agents`:** Moves agent loops into `coderd` so LLM API keys never enter untrusted developer containers, paired with governed AI gateways.
* **Prebuilds and autostop:** Pre-clones repos for fast startup and shuts down idle workspaces automatically on TTL schedules to curb cloud spend.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `CODER_URL` / `CODER_SESSION_TOKEN` | Auth env | Authenticates CLI and SSH clients against `coderd`. | Stored in OS keyring; zero `coderd` bundled in `srxd`. |
| `CODER_PG_CONNECTION_URL` | Server env | Connects `coderd` control plane to `PostgreSQL`. | Enterprise cluster infra only; never required on laptops. |
| `coder config-ssh` | SSH bridge | Writes `~/.ssh/config` `ProxyCommand` entries for IDEs. | Primary clean `Interop` attach path from Sharbh clients. |
| Autostop TTL / prebuilds | Template | Suspends idle workspaces and warms repo pools. | Configured externally in team `Terraform` templates. |
| Commercial JWT key | Enterprise | Unlocks advanced RBAC, audit compliance, and org governance. | Out-of-scope commercial tier; Sharbh stays `MIT`. |

---

## Developer Workflow Analysis

1. **Provision remote workspace:** Platform teams author `Terraform` templates for `Docker`, `Kubernetes`, or EC2 and deploy `coderd` + `PostgreSQL`.
2. **Generate SSH config:** The developer runs `coder config-ssh` so local terminals and IDEs connect transparently over `WireGuard`.
3. **Run isolated agent loop:** `Coder Agents` execute LLM calls inside `coderd` so API keys never enter untrusted workspace containers.
4. **Mirror key isolation locally in Sharbh:** Sharbh connects to existing Coder workspaces over `SSH`/CLI as `Interop`, while delivering identical control-plane key isolation natively on solo laptops via `srx-sandbox` and host egress proxies (`<50 MB` `srxd`).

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

## SWOT Analysis

* **Strengths:** Mature `AGPL-3.0` enterprise `CDE` (`17,684` stars at `v2.39.7`), `Terraform` templates, `WireGuard` tunnels, autostop savings, and control-plane key isolation in `Coder Agents`.
* **Weaknesses:** Strong network copyleft `AGPL-3.0`, heavy `PostgreSQL` + `Terraform` + Go stack, commercial JWT feature gating, Linux-anchored workspaces, and offline breakage.
* **Opportunities:** Reinforces Sharbh's host credential-injecting egress proxy pattern while offering clean `SSH`/API `Interop` for enterprises running Coder.
* **Threats:** Modifying and hosting `AGPL-3.0` code triggers source-disclosure rules, and cloud-only workflows halt completely during VPN or internet outages.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Stolen `CODER_SESSION_TOKEN` grants access to remote team workspaces. | Store tokens in OS keyrings and scope SSH keys per session. |
| Tampering | Misconfigured `Terraform` templates weaken workspace egress or limits. | Review templates via Git PRs; enforce local `Cedar` policies in Sharbh. |
| Repudiation | Enterprise audit exports sit behind paid commercial JWT licenses. | Keep full local tamper-evident audit trails inside `srx-audit.db`. |
| Information Disclosure | Injected workspace secrets risk leakage from compromised build scripts. | Mirror `Coder Agents` separation: keep keys strictly inside host proxy. |
| Denial of Service | VPN/network loss or exhausted cloud quotas halt remote coding. | Provide full offline-first local CoW worktrees inside Sharbh. |
| Elevation of Privilege | Embedding `AGPL-3.0` modules or overly permissive container templates. | Connect strictly via `SSH`/CLI `Interop`; zero `coderd` code in `MIT`. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Coder (`v2.39.7`) | Cloud Hosted SaaS CDEs | Sharbh (`srx-sandbox` + `Coder` `Interop`) |
| --- | --- | --- | --- |
| License | `AGPL-3.0` (enterprise JWT) | Proprietary SaaS | Core `MIT` (SSH/API `Interop` only) |
| Control-plane stack | Go `coderd` + `Terraform` + `PostgreSQL` | Closed vendor cloud | `<50 MB` pure-Rust `srxd` daemon |
| Air-gap / offline mode | Breaks offline from cloud/VPN | Breaks offline | Full offline local CoW worktrees |
| Key isolation pattern | Control-plane `Coder Agents` | Vendor-managed proxy | Native host credential-injecting proxy |
| OS workspace target | Primarily Linux containers/VMs | Linux cloud containers | Native macOS + Linux + remote SSH |
| Operating cost / TCO | Infra + `PostgreSQL` + JWT pricing | Per-seat + compute pricing | Zero DB/Terraform ops for solo work |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise platform engineer:** Needs reproducible `Terraform`-defined Linux workspaces with autostop scheduling and governed AI gateways.
* **Security team:** Needs LLM API keys kept completely outside untrusted developer containers and build scripts.
* **Solo / traveling developer:** Needs full offline coding speed on local CoW worktrees without running `PostgreSQL` or `Terraform`.
* **Switching friction and migration:** Attaching Sharbh via `coder config-ssh` works alongside existing Coder deployments with zero template rewrite.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| `AGPL-3.0` disclosure trigger | Embedding or modifying `coderd` in hosted service | Source-disclosure compliance obligation | Critical | Strictly external `SSH`/CLI `Interop`; zero `AGPL-3.0` linkage. |
| Offline workflow halt | Corporate VPN or internet disconnects | Remote workspace becomes unreachable | High | Keep local CoW worktrees and `srx-llm` ready offline on laptop. |
| Secret leak into container | Long-lived API keys placed in template env | Compromised credentials via build scripts | Critical | Hold keys strictly inside `srxd` host egress proxy outside sandboxes. |
| Runaway cloud VM bill | Idle autostop timers misconfigured on templates | High wasted EC2/K8s spend | Medium | Rely on local laptop compute for routine solo coding tasks. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform engineering teams and CISOs requiring centralized `Terraform`-defined remote `CDEs` across `Docker`, `Kubernetes`, `Nomad`, or cloud VMs. |
| **Positioning & Messaging** | Positions `Coder` (`v2.39.7`, `17,692` stars) as self-hosted cloud workspace infrastructure keeping source code and `Coder Agents` LLM keys off laptops. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`coder/coder`, `AGPL-3.0`), `Terraform` registry templates, `VS Code`/`JetBrains` Gateway plugins, and `coder config-ssh`. |
| **Pricing, Packaging & Monetization** | Open-core `AGPL-3.0` core (`$0`) paired with commercial JWT license keys unlocking enterprise RBAC, audit exports, and multi-org governance (`Undisclosed` exact seat price). |
| **Sales Motion & Adoption Loop** | Platform teams pilot self-hosted `coderd` + `PostgreSQL` via community templates, then buy commercial JWT licenses for compliance and org scale. |
| **Ecosystem, Partnerships & Moats** | Builds stickiness around versioned `Terraform` workspace templates, `WireGuard` zero-port tunnels, and control-plane AI gateways. |
| **Retention, Expansion & Risks** | Retains enterprise infra via `coder config-ssh` IDE neutrality, but risks offline outages, `PostgreSQL` ops burden, and `AGPL-3.0` network obligations. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position Sharbh as a zero-overhead `SSH`/CLI client for existing `coderd` fleets via `coder config-ssh`, never requiring `AGPL-3.0` code inside `srxd`.
* **Zero-lock-in land-and-expand:** Let engineers attach Sharbh to team `Coder` workspaces today, then adopt `<50 MB` `srx-sandbox` host-proxy isolation (`ADR-0007`, `ADR-0008`) and offline CoW worktrees on solo laptops.
* **Boundary messaging:** Keep `Coder` strictly optional for centralized `Terraform` cloud fleets while solo developers work offline with zero `PostgreSQL` or commercial JWT dependencies.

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
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [MicroVM ADR](../../adr/0008-microvm.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
