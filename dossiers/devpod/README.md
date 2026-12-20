# DevPod

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [loft-sh/devpod](https://github.com/loft-sh/devpod)
* **Access & License:** Open-source, **`MPL-2.0`** (file-level copyleft; largely stalled in maintenance mode since late 2025 after Loft Labs' rebrand to vCluster Labs)
* **Language / Stack:** **Go** client-only CLI/core + optional desktop wrapper + injected remote agent (`/tmp/devpod/agent`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **DevPod** (`loft-sh/devpod`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `loft-sh/devpod` | SPDX `MPL-2.0` | release `v0.6.15` | stars `15,378` | pushed `2025-11-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

DevPod implements client-only, server-free **`devcontainer.json`** workspace orchestration across Docker, SSH, Kubernetes, and cloud VMs without deploying a central control plane like Coder.

* **Client-only zero-server design:** Runs entirely on the developer's machine, wrapping `docker`, `kubectl`, SSH, and cloud CLIs with zero PostgreSQL or control-plane daemon.
* **Client-agent tunnel architecture:** Injects a temporary agent binary (`/tmp/devpod/agent`) into the remote host and inner container, bridging gRPC, SSH, logs, and forwarded ports over a tunnel.
* **Open `devcontainer.json` spec:** Parses standard `.devcontainer/devcontainer.json` files (packages, runtimes, IDE extensions, lifecycle hooks, Docker-in-Docker features).
* **Language auto-detection:** Falls back to stack-appropriate default devcontainers when a repository omits `.devcontainer/devcontainer.json`.
* **First-party provider plugins:** Ships built-in providers for `docker`, `kubernetes`, `ssh`, `aws`, `gcloud`, `azure`, and `digitalocean`.
* **Custom `provider.yaml` extensibility:** Supports community providers (Hetzner, Scaleway, Vultr, Multipass) declared via YAML manifests or GitHub references.
* **SSH transport toggle:** Offers `USE_BUILTIN_SSH=true` to bypass OS-specific SSH client quirks, especially on Windows hosts.
* **Multi-IDE launcher:** Opens provisioned workspaces directly inside VS Code, JetBrains IDEs, or arbitrary editors over generated SSH config entries.
* **Core CLI workflow:** Drives lifecycle operations through `devpod provider add <provider>` and `devpod up <repo>`.
* **`v0.6.15` stability focus:** Recent maintenance fixes targeted IDE port mapping (e.g., RStudio port `8787`) and provider URL parsing.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Go binary (`devpod up`, `devpod stop`, `devpod provider add`, `devpod ssh`). |
| TUI | Not shipped | Plain CLI output and log streaming. |
| Desktop GUI | Supported (wrapper) | Desktop app wrapping the Go CLI for workspace and provider management. |
| IDE | Launcher integration | Launches VS Code, JetBrains, or SSH-attached editors into containers. |
| Web | Not shipped | No central web server (by client-only design). |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **SSH provider variables:** `USE_BUILTIN_SSH=true` switches between Go's built-in SSH client and system `ssh`; remote agent installs into `/tmp/devpod/agent`.
* **CLI flags:** `devpod up --ide <name>`, `--dotfiles`, `--recreate`, and `--provider <name>` customize container provisioning.
* **Community providers:** Configured externally via `provider.yaml` manifests referencing provider CLI binaries.

---

## Architecture

```mermaid
flowchart LR
    Local["Local DevPod CLI / Desktop (Go, MPL-2.0)"] --> Prov["Provider Plugin (provider.yaml)"]
    Prov --> Target["Docker / SSH / K8s / Cloud VM"]
    Local --> Tunnel["SSH / gRPC Tunnel (USE_BUILTIN_SSH)"]
    Tunnel --> Agent["Injected /tmp/devpod/agent"]
    Agent --> DC["devcontainer.json Container"]
```

---

## Release Notes and Feature Evolution

* **`v0.6.15` (`pushed 2025-11-14`, `15,378` stars, `MPL-2.0`):** Maintenance-mode release after Loft Labs rebranded to vCluster Labs; fixed IDE port mapping (such as RStudio port `8787`) and provider URL parsing.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Flag / Env | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Workspace spec** | `.devcontainer/devcontainer.json` | Packages, extensions, hooks; auto-detects stack if absent | Typed `srx-sandbox` lifecycle |
| **Provider plugins** | `provider.yaml`, `devpod provider add` | Built-in `docker`, `kubernetes`, `ssh`, `aws`, `gcloud`, `azure`, `digitalocean` | `SandboxProvider` traits |
| **SSH transport** | `USE_BUILTIN_SSH=true` | Switches Go built-in SSH vs. host `ssh` client | `srx-pty` + `iroh` / SSH |
| **Remote agent** | `/tmp/devpod/agent` | Temporary injected helper bridging gRPC/SSH/ports | `sigstore`-verified worker |
| **CLI lifecycle** | `devpod up --ide <name> --dotfiles --recreate --provider <name>`, `stop`, `ssh` | Provisions and attaches VS Code/JetBrains/SSH editors | `srx sandbox up` |

---

## Developer Workflow Analysis

1. **Register provider:** Developer runs `devpod provider add` for Docker, SSH, Kubernetes, or a custom `provider.yaml` target.
2. **Launch container:** Developer runs `devpod up <repo> --ide <name>`; DevPod parses `devcontainer.json` or falls back to language auto-detection.
3. **Tunnel attach:** DevPod injects `/tmp/devpod/agent`, bridges ports and gRPC over SSH (`USE_BUILTIN_SSH=true` on Windows), and launches the chosen IDE.
4. **Teardown:** Developer calls `devpod stop` with zero central server or PostgreSQL control plane to maintain.

---

## Empirical Metrics & Benchmarks

* **Adoption & cadence baseline:** `v0.6.15` carries `15,378` GitHub stars, last pushed `2025-11-14` (over 13 months with minimal activity as of December 2026).
* **Measured runtime benchmarks:** Upstream publishes no reproducible container boot-latency, SSH tunnel throughput, or idle-RSS benchmarks (`unmeasured` parity vs. Apple microVMs).
* **Control-plane footprint:** Requires `0` persistent server databases or control-plane pods.

---

## Architectural Trade-offs, Security & User Pain Points

* **Stalled maintenance cadence:** Last push `2025-11-14` creates CVE and dependency lag risks across container, SSH, and cloud SDK tooling.
* **`MPL-2.0` file-level copyleft:** Modified Go source files remain `MPL-2.0`, conflicting with Sharbh's `MIT` license allowlist (`AGENTS.md` Section 1).
* **External Docker tax on macOS:** Demands Docker Desktop, OrbStack, or Colima locally instead of native Apple Silicon `apple/containerization` microVMs.
* **Unsigned `/tmp/devpod/agent` push:** Copying helper binaries into `/tmp` over SSH lacks `sigstore` verification, peer credential checks, or `Cedar` authorization gates.
* **Missing credential proxy & egress flags:** Lacks host-side secret injection or `Airgap-Local` egress policies required for safe coding-agent execution.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves reproducible `devcontainer.json` workflows need zero central server or PostgreSQL control plane.
* Clean `provider.yaml` abstraction spanning local Docker, SSH, Kubernetes, and cloud VMs.

### How Sharbh Outperforms or Uses It

* **Native pure-Rust `devcontainer.json` traits (`Supersede`):** Sharbh parses and runs `devcontainer.json` lifecycles inside its `MIT` Rust workspace behind `SandboxProvider`—targeting Linux (`Firecracker`, `Landlock`+`bwrap`), macOS Apple Silicon (`apple/containerization`), SSH, and optional `srx-cluster` K8s runners.
* **Zero `MPL-2.0` or stalled Go dependency:** Removes the maintenance-stalled Go binary and separate desktop wrapper completely.
* **Integrated `Cedar` + host egress proxy:** Adds secret-injecting egress proxies, `Airgap-Local` offline flags, and `srx doctor` preflight diagnostics absent from DevPod.

### Structural Weaknesses Sharbh Refuses to Inherit

* Relying on a stalled `MPL-2.0` Go codebase for core sandbox lifecycle plumbing.
* Pushing unverified helper binaries to `/tmp/devpod/agent` without `sigstore` or `Cedar` checks.
* Requiring Docker Desktop on Apple Silicon when native microVM APIs exist.

---

## Primary Sources

* [loft-sh/devpod GitHub repository](https://github.com/loft-sh/devpod)
* [DevPod official architecture documentation](https://devpod.sh/docs/what-is-devpod)
* [DevPod providers reference](https://devpod.sh/docs/managing-providers/what-are-providers)
* [DevContainer open specification](https://containers.dev)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
