# Lima

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [lima-vm/lima](https://github.com/lima-vm/lima) *(`lima-vm.io`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Go** Linux VM launcher (`cmd/`, `pkg/`, `templates/`, `vz.entitlements`, Apple `Virtualization.framework` and QEMU backends)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Lima** (`lima-vm/lima`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `lima-vm/lima` | SPDX `Apache-2.0` | release `v2.3.1` | stars `22,695` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `limactl` lifecycle manager (`start`, `list`, template launcher) and `lima` command shim. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | Headless VM runtime; powers desktop adopters such as Rancher Desktop. |
| **IDE** | None | Editor-agnostic VM CLI. |
| **Web** | None | Documentation site at `lima-vm.io` only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Template catalog:** Ships built-in YAML templates (`template:docker`, `template:k8s`, plus `templates/` directory) for `containerd`/`nerdctl`, Docker, Podman, and Kubernetes.
* **Host-socket bridging:** `limactl list docker --format` exposes guest sockets like `sock/docker.sock` and `copied-from-guest/kubeconfig.yaml` directly to host CLIs.
* **CycloneDX SBOM artifacts:** Since `v2.3`, releases publish both `app` (compiled dependencies) and `mod` (full module aggregate) CycloneDX `*.bom.json` SBOMs.
* **Cross-platform hosts and adopters:** Supports macOS (via `vz.entitlements` / `Virtualization.framework` or QEMU), Linux, NetBSD, and Windows (`winget install Lima.Lima`); upstream base for Rancher Desktop, Colima, and Finch.

---

## Core Concepts and Technical Mechanisms

* **WSL2-style Linux guest VMs:** Launches isolated Linux virtual machines across macOS, Linux, NetBSD, and Windows (`winget install Lima.Lima`) with host file mounts and port tunnels.
* **Dual hypervisor backends:** Targets Apple `Virtualization.framework` (`vz`, signed with `vz.entitlements`) for low-overhead macOS guests or `QEMU` across broader host architectures.
* **CLI control and command shim:** Separates VM lifecycle administration in `limactl` (`limactl start`, `limactl list`) from transparent guest command execution through the `lima` shim.
* **YAML template provisioning:** Configures guest images, mounts, and runtimes declaratively with YAML specs under `templates/` such as `template:docker` and `template:k8s`.
* **Container and cluster hosts:** Boots `containerd` and `nerdctl` out of the box while it also runs `Docker`, `Podman`, and single-node `Kubernetes` clusters.
* **Host-socket and kubeconfig bridges:** Maps guest daemon endpoints such as `sock/docker.sock` and `copied-from-guest/kubeconfig.yaml` to host paths for `DOCKER_HOST` and `KUBECONFIG`.
* **Downstream desktop OEM foundation:** Serves as the core Linux VM engine underneath Rancher Desktop, Colima, and Finch without proprietary desktop licenses.
* **Go repository architecture:** Splits CLI entrypoints into `cmd/` and hypervisor, network, and guest-agent packages into `pkg/` under `Apache-2.0` licensing.
* **Static lint and binary hygiene:** Enforces Go, protobuf, and artifact rules via `.golangci.yml`, `.protolint.yaml`, `.nobin.yaml`, and `.oss-scanner`.
* **CycloneDX SBOM publication:** Generates dual `app` and `mod` CycloneDX `*.bom.json` manifests on releases since `v2.3` for downstream dependency verification.
* **Contributor and OpenSSF governance:** Requires Developer Certificate of Origin sign-off (`git commit -s`), runs OpenSSF Scorecard checks, and maintains `ADOPTERS.md` and `ROADMAP.md`.
* **Why Sharbh uses it as Interop:** Sharbh defaults to pure-Rust `srx-sandbox` (`Landlock`, `Seatbelt`, `AppContainer`) and `Tier1MicroVm` (`ADR-0008`), invoking `limactl` only as an optional `SandboxProvider`.

```mermaid
flowchart LR
    Srx["srx-sandbox (Pure Rust)"] --> Native["Default: Landlock / Seatbelt / AppContainer"]
    Srx -.->|"Optional Interop"| Lima["limactl / lima (Go CLI)"]
    Lima --> Vm["Linux VM (Apple vz / QEMU)"]
    Vm --> Engines["containerd / nerdctl / Docker / k8s"]
```

---

## Release Notes and Feature Evolution

* **`v2.3.1` (`2026-12-07`, pushed `2026-12-21`, `22,695` stars, `1,056` forks, `Apache-2.0`):** Mature CNCF-ecosystem Linux VM runtime adding CycloneDX `app` and `mod` SBOM downloads from `v2.3`, Windows `winget` installation support, and continued `Virtualization.framework`/QEMU refinements.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes CLI entrypoints in `cmd/`, runtime packages in `pkg/`, VM YAML specs in `templates/`, macOS signing rules in `vz.entitlements`, and lint policies (`.golangci.yml`, `.protolint.yaml`, `.nobin.yaml`, `.oss-scanner`).
* **Governance files:** Includes `ADOPTERS.md`, `MAINTAINERS.md`, `ROADMAP.md`, `AGENTS.md`, and `CLAUDE.md`.

---

## Developer Workflow Analysis

1. **Install runtime:** Developer installs Lima via Homebrew (`brew install lima`) on macOS or `winget install Lima.Lima` on Windows.
2. **Boot guest VM:** Operator executes `limactl start` or selects a template such as `template:docker` or `template:k8s`.
3. **Export socket or kubeconfig:** User wires `DOCKER_HOST` or `KUBECONFIG` to guest artifacts exposed by `limactl list`.
4. **Run Linux workloads:** Commands run via `lima uname -a`, `lima nerdctl run --rm hello-world`, or standard Docker/Kubernetes CLIs.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (full Linux guest VM footprint depends on allocated vCPU/RAM and QEMU vs `vz` backend).
* **GitHub traction:** `22,695` stars, `1,056` forks, and `556` open issues on `lima-vm/lima` (`Apache-2.0`), release `v2.3.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Automatic host file sharing:** Default writable/shared host mounts expand blast radius if an untrusted coding agent escapes a container inside the guest VM.
* **Host-guest socket forwarding:** Exporting `docker.sock` or `kubeconfig.yaml` bridges guest privileges toward host developer workflows if scoped loosely.
* **CVEs and advisories:** Full guest OS kernel patching and QEMU/vz host-boundary maintenance remain operator responsibilities; check NVD advisories for specific QEMU/Lima versions.
* **User pain points:** `556` open issues; higher RAM and boot latency than OS-level sandboxes or microVMs; Go/QEMU external toolchain dependency when installed outside native host hypervisors.

---

## SWOT Analysis

* **Strengths:** Battle-tested upstream base (`22,695` stars, Rancher Desktop/Colima/Finch adopter proof), permissive `Apache-2.0` license, cross-platform support, OpenSSF hygiene, and CycloneDX SBOMs.
* **Weaknesses:** Heavy guest-VM memory footprint for simple command confinement, automatic file-sharing blast radius if misconfigured, and non-Rust Go CLI dependency.
* **Opportunities:** Validates shipping CycloneDX SBOMs and clean template-driven VM provisioning for `Interop` Linux build targets.
* **Threats:** Lightweight single-purpose microVM sandboxes (`nvx`, `microsandbox`, `E2B`) and native OS confinement (`Landlock`, `Seatbelt`) outperform general-purpose Linux VMs for per-agent step isolation.

---

## Competitive Positioning and TCO

| Dimension | Lima (`v2.3.1`) | Sharbh `srx-sandbox` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Go CLI + `vz` / QEMU + full Linux VM | Pure-Rust OS confinement + `Tier1MicroVm` |
| Cold start | Seconds (full Linux VM boot) | Sub-millisecond OS sandbox / fast microVM |
| File isolation | Automatic host file sharing (configurable) | Explicit CoW worktree + deny-by-default mounts |
| SBOM posture | CycloneDX `app` + `mod` BOMs | Pure-Rust audited Cargo dependency graph |
| Container support | `containerd`/`nerdctl`, Docker, Podman, k8s | Optional external `SandboxProvider` target |

* **Operational TCO:** Defaulting to OS confinement in `srx-sandbox` eliminates permanent multi-GB Linux VM overhead on developer laptops while keeping Lima available for Linux-only integration suites.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **macOS platform engineer:** Wants `containerd`/`nerdctl`, Docker, or Kubernetes locally without proprietary desktop licensing.
* **Security operator:** Wants explicit VM isolation boundaries plus auditable CycloneDX SBOMs for host tooling.
* **Sharbh contributor:** Wants optional `Interop` execution inside an existing Lima VM for Linux-specific builds and tests.
* **Switching costs:** Low; Sharbh never forces migration away from an operator's existing Lima VMs and invokes `limactl` only as an optional target.

---

## STRIDE Threat Model

| Category | Risk in Lima (`v2.3.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Malicious guest service binds forwarded localhost port | Bind forwarded ports to authenticated IPC only |
| **Tampering** | Guest agent writes into shared host home directory | Restrict mounts to isolated CoW worktree copy |
| **Repudiation** | Commands run inside guest bypass host audit log | Capture stdout, exit code, and diff in `srx-audit.db` |
| **Information Disclosure** | Host SSH agent or keys exposed into guest VM | Deny SSH-agent forwarding and keep keys on host |
| **Denial of Service** | Unbounded guest VM RAM/CPU starves laptop host | Enforce explicit VM caps and idle auto-stop |
| **Elevation of Privilege** | Container escape + host mount hits host files | Prefer read-only mounts and `Tier1MicroVm` boundary |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Overbroad host mount shared into guest | Agent deletes or leaks host files | High | Mount policy check | Enforce explicit worktree-only mount profile |
| Guest VM fails to boot or lacks template | Linux build target unavailable | Medium | `limactl list` health check | Fall back cleanly or surface actionable diagnostic |
| Guest `docker.sock` left writable to host scripts | Privilege confusion | High | Socket permission audit | Isolate socket path per session inside `.srx/` |
| Guest kernel lags security patches | Guest exploitability | Medium | Version inventory | Alert operator on stale VM image digests |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS platform engineers, container-tooling maintainers, and security operators who need local Linux VMs for `containerd`/`nerdctl`, Docker, or Kubernetes without proprietary desktop licenses. |
| **Positioning & Messaging** | Frames `lima` (`v2.3.1`) as lightweight WSL2-style Linux VMs with zero-friction host file sharing, port forwarding, built-in `templates/`, and CycloneDX `app`/`mod` SBOMs. |
| **Distribution & Acquisition Channels** | Spreads via `22,695` GitHub stars on `lima-vm/lima`, Homebrew (`brew install lima`), Windows `winget install Lima.Lima`, and embedded OEM adoption inside Rancher Desktop, Colima, and Finch. |
| **Pricing, Packaging & Monetization** | Free open-source `Apache-2.0` CNCF-ecosystem Go CLI; commercial monetization sits indirectly within downstream desktop vendors (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Engineers install `limactl`, boot `template:docker` or `template:k8s`, export `DOCKER_HOST` or `KUBECONFIG`, and standardize team dev environments via YAML templates. |
| **Ecosystem, Partnerships & Moats** | Proven upstream infrastructure base for Rancher Desktop, Colima, and Finch, reinforced by OpenSSF Scorecard hygiene, DCO sign-offs, and dual CycloneDX SBOM releases. |
| **Retention, Expansion & Risks** | Multi-GB guest VM RAM overhead, seconds-scale cold boot, automatic writable host-home mount risk, and `556` open issues push per-step agent sandboxing toward lighter primitives. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Integrate `limactl` and `lima` as an optional external `SandboxProvider` target. Support operators who run Lima VMs for Linux-only build or `containerd`/`k8s` test suites.
* **Zero-lock-in land-and-expand path:** Default command confinement in `srx-sandbox` to `Landlock`, `Seatbelt`, `AppContainer`, and fast `Tier1MicroVm` providers (`nvx`, `microsandbox`) (`ADR-0008`). Restrict optional Lima mounts to CoW worktrees, deny SSH-agent forwarding, and log runs in `srx-audit.db`.
* **Boundary messaging:** Never bundle Go or QEMU inside Sharbh release archives. Keep multi-GB Linux VM overhead off solo laptop coding loops.

---

## How Sharbh Surpasses or Uses This

### What Makes Lima Effective Today

* Provides the trusted open-source Linux VM foundation (`22,695` stars, `Apache-2.0`, `v2.3.1`) powering Rancher Desktop, Colima, and Finch with automatic file sharing, port forwarding, `k8s`/`containerd` templates, and CycloneDX SBOMs.

### How Sharbh Outperforms or Uses It

* **Optional external `SandboxProvider`:** Lets engineers route Linux-specific build or container tasks into an existing Lima VM (`limactl` / `lima`) without bundling Go or QEMU into Sharbh.
* **Tighter default confinement:** Uses zero-VM `Landlock`, `Seatbelt`, and `AppContainer` plus fast `Tier1MicroVm` providers (`nvx`, `microsandbox`) by default with deny-by-default mounts.
* **No host-home exposure:** Rejects automatic writable home-directory sharing for untrusted agent steps, restricting execution strictly to isolated CoW worktrees.

### Structural Weaknesses Sharbh Refuses to Inherit

* Permanent multi-gigabyte guest-VM RAM overhead for everyday command execution.
* Permissive default host file sharing that widens agent blast radius.
* Coupling core ADE startup to an external Go/QEMU toolchain.

---

## Primary Sources

* [lima-vm/lima Repository (Apache-2.0)](https://github.com/lima-vm/lima)
* [lima-vm/lima Releases (v2.3.1)](https://github.com/lima-vm/lima/releases)
* [lima-vm/lima Issues](https://github.com/lima-vm/lima/issues)
* [Lima Official Documentation](https://lima-vm.io/docs/)

---

## Cross-References

* [nvx Dossier](../nvx/README.md)
* [microsandbox Dossier](../microsandbox/README.md)
* [E2B Dossier](../e2b/README.md)
* [Daytona Dossier](../daytona/README.md)
* [Cloud & Container Sandboxes Cluster](../cloud-sandboxes/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
