# Colima

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [abiosoft/colima](https://github.com/abiosoft/colima) *(`colima.run`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Go** CLI wrapping `Lima` (`Docker`, `containerd`/`nerdctl`, `Kubernetes`, `Incus`, macOS Intel/Apple Silicon & Linux)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Colima** (`abiosoft/colima`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `abiosoft/colima` | SPDX `MIT` | release `v0.10.3` | stars `32,123` | pushed `2026-10-13` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `colima` (`start`, `--edit`, `--runtime containerd`, `--kubernetes`, `nerdctl install`) via Homebrew, MacPorts, Nix, and `mise`. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | Deliberately headless CLI alternative to Docker Desktop. |
| **IDE** | None | Editor-agnostic container runtime backend. |
| **Web** | None | Documentation site at `colima.run` only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Built on top of `Lima`:** Automates VM lifecycle, port forwarding, volume mounts, and multiple named instances over `lima-vm/lima`.
* **Four runtime modes:** Supports **Docker** (default), **containerd** (`--runtime containerd`, plus `colima nerdctl install` PATH shim), **Kubernetes** (`--kubernetes`), and **Incus** (`v0.7.0+`, containers and VMs).
* **AI GPU acceleration:** Root README explicitly highlights GPU-accelerated containers for AI workloads alongside Intel and Apple Silicon macOS and Linux support.
* **Nix and agent-friendly packaging:** Repository ships `flake.nix`, `colima.nix`, `default.nix`, `shell.nix`, and a `skills/` directory.

---

## Core Concepts and Technical Mechanisms

* **Zero-GUI Docker Desktop replacement:** Gives macOS and Linux engineers standard `docker`, `nerdctl`, `kubectl`, and `incus` endpoints via `colima start`.
* **Lima VM orchestration layer:** Wraps `lima-vm/lima` inside `core/`, `daemon/`, and `environment/` to manage guest Linux VM lifecycles, port forwards, and mounts.
* **Four selectable container runtimes:** Supports `Docker`, `containerd` via `--runtime containerd`, `Kubernetes` via `--kubernetes`, and `Incus` containers and VMs.
* **Unified image-registry sharing:** Exposes images built in `Docker` to `Kubernetes`, while `containerd` shares images in the `k8s.io` namespace.
* **Profiled multi-instance YAML configuration:** Stores isolated VM specs inside `config/` and `store/` so operators tune CPU, memory, and mounts via `colima start --edit`.
* **PATH shim for nerdctl:** Ships `colima nerdctl install` to expose a host `nerdctl` wrapper that routes commands to the guest `containerd` socket.
* **GPU-accelerated AI containers:** Configures GPU passthrough support for AI workloads across Intel macOS, Apple Silicon, and Linux hosts.
* **Modular Go CLI architecture:** Separates Cobra commands in `cli/` and `cmd/` from embedded scripts in `embedded/`, models in `model/`, and helpers in `util/`.
* **Declarative Nix and mise packaging:** Ships `flake.nix`, `colima.nix`, `default.nix`, `shell.nix`, and `skills/` alongside `nixpkgs.colima` and `mise`.
* **Host-to-guest socket boundary:** Forwards guest ports and `docker.sock` over host mounts, which expands blast radius if agents run privileged containers.
* **Why Sharbh uses it as Interop:** Defaults to pure-Rust `srx-sandbox` (`Landlock`, `Seatbelt`, `AppContainer`) and `Tier1MicroVm`, while `colima` serves as an optional `SandboxProvider` (`ADR-0008`).

```mermaid
flowchart LR
    Srx["srx-sandbox (Pure Rust)"] --> Native["Default: Landlock / Seatbelt / AppContainer"]
    Srx -.->|"Optional Interop"| Col["colima v0.10.3 (Go CLI)"]
    Col --> Lima["Lima VM Layer"]
    Lima --> Rt["Docker / containerd / k8s / Incus"]
```

---

## Release Notes and Feature Evolution

* **`v0.10.3` (`2026-06-04`, pushed `2026-10-13`, `32,123` stars, `666` forks, `MIT`):** Mature headless container-runtime manager supporting Docker, `containerd`/`nerdctl`, Kubernetes, Incus (`v0.7.0+`), GPU-accelerated AI containers, Nix flakes, and `mise` installation.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `app/`, `cli/`, `cmd/`, `config/`, `core/`, `daemon/`, `environment/`, `embedded/`, `integration/`, `model/`, `skills/`, `store/`, `util/`, `flake.nix`, `go.mod`, and `.golangci.yml`.
* **Runtime setup:** Supports Homebrew, MacPorts, Nix (`nixpkgs.colima`), and `mise use -g colima@latest`.

---

## Developer Workflow Analysis

1. **Install CLI:** Developer installs `colima` (plus client CLIs such as `docker` or `kubectl`) via Homebrew, MacPorts, Nix, or `mise`.
2. **Start profile:** User runs `colima start`, `colima start --runtime containerd`, or `colima start --kubernetes`.
3. **Customize VM:** Operator tunes CPU, memory, mounts, or multiple instances with `colima start --edit`.
4. **Run workloads:** Standard `docker`, `nerdctl`, `kubectl`, or `incus` clients talk transparently to the VM socket.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (underlying Linux VM footprint tracks allocated vCPU/RAM via `Lima`).
* **GitHub traction:** `32,123` stars, `666` forks, and `429` open issues on `abiosoft/colima` (`MIT`), release `v0.10.3`.

---

## Security Posture, CVEs, and User Pain Points

* **Inherited `Lima` mount/socket boundary:** Automatic port forwarding and writable volume mounts expose host files if an untrusted coding agent runs privileged containers inside the VM.
* **Docker socket equivalence:** Granting agent processes access to the Colima Docker socket effectively grants root inside the guest VM and access to mounted host directories.
* **CVEs and advisories:** Operator must maintain both `colima`, underlying `lima`, and guest container runtime patch levels; check NVD advisories for component versions.
* **User pain points:** `429` open issues; persistent multi-GB RAM reservation on laptops; requires installing client binaries (`docker`, `kubectl`, `incus`) separately.

---

## SWOT Analysis

* **Strengths:** Loved headless `MIT` alternative to Docker Desktop (`32,123` stars, `v0.10.3`), clean UX (`colima start`), four runtimes (Docker, `containerd`, `k8s`, `Incus`), GPU container support, and Nix/`mise` packaging.
* **Weaknesses:** Inherits full Linux VM RAM overhead from `Lima`, requires external client CLIs, and relies on Go rather than Rust.
* **Opportunities:** Cleanly integrates as an optional `SandboxProvider` target for teams running `colima`-backed integration tests on macOS.
* **Threats:** Fast single-purpose microVM sandboxes (`nvx`, `microsandbox`, `E2B`) and native OS confinement (`Landlock`, `Seatbelt`) beat general-purpose container VMs for per-step agent isolation.

---

## Competitive Positioning and TCO

| Dimension | Colima (`v0.10.3`) | Sharbh `srx-sandbox` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Go CLI over `Lima` + full Linux VM | Pure-Rust OS confinement + `Tier1MicroVm` |
| Cold start | Seconds (VM boot / resume) | Sub-millisecond OS sandbox / fast microVM |
| Container runtimes | Docker, `containerd`, `k8s`, `Incus` | Optional external `SandboxProvider` target |
| File isolation | Configurable VM volume mounts | Explicit CoW worktree + deny-by-default mounts |
| Client tooling | Separate `docker`/`kubectl`/`incus` CLIs | Single pure-Rust `srx` binary |

* **Operational TCO:** Keeping `colima` optional avoids reserving gigabytes of laptop RAM for everyday editing while letting macOS teams keep their existing free `MIT` container stack.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **macOS engineer:** Wants free `MIT` Docker, `containerd`, `k8s`, or `Incus` locally without proprietary desktop licensing.
* **AI systems developer:** Wants GPU-accelerated container profiles and multi-instance isolation managed from one CLI.
* **Sharbh operator:** Wants optional `Interop` execution inside an existing `colima` profile for Linux container test suites.
* **Switching costs:** Low; Sharbh invokes existing `colima` sockets optionally without replacing or migrating the user's container workflows.

---

## STRIDE Threat Model

| Category | Risk in Colima (`v0.10.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forwarded guest port impersonates local service | Bind forwarded ports to scoped IPC endpoints |
| **Tampering** | Writable host mount altered by guest container | Mount only isolated CoW worktree copy |
| **Repudiation** | Commands run inside containers bypass ADE log | Record invocations and diffs in `srx-audit.db` |
| **Information Disclosure** | Host keys/env vars forwarded into guest VM | Deny SSH-agent forwarding and keep keys on host |
| **Denial of Service** | Container VM RAM/CPU starves laptop | Enforce VM caps and idle stop policies |
| **Elevation of Privilege** | Privileged container hits host mount via `docker.sock` | Never expose guest `docker.sock` to untrusted agents |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Overbroad volume mount shared into VM | Host file loss or leak | High | Mount policy check | Enforce worktree-only mount profile |
| `colima` VM stopped when test runs | Container step fails | Low | Profile status probe | Surface clear diagnostic or fallback target |
| Guest runtime (`lima`/QEMU) out of date | Known guest vulnerability | Medium | Version inventory | Alert operator on stale host/guest components |
| Privileged container given Docker socket | Guest root escape | High | Socket policy gate | Deny socket mounting inside agent containers |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS (`Intel` and `Apple Silicon`) and Linux engineers replacing licensed `Docker Desktop` GUIs with a lightweight headless CLI container runtime. |
| **Positioning & Messaging** | Positions `Colima` (`v0.10.3`, `32,123` stars) as a zero-GUI, free `MIT` runtime unifying `Docker`, `containerd`/`nerdctl`, `Kubernetes`, and `Incus` over `Lima`. |
| **Distribution & Acquisition Channels** | Spreads via GitHub (`abiosoft/colima`), `colima.run`, `Homebrew`, `MacPorts`, `Nix` flakes (`flake.nix`), `mise`, and a built-in `skills/` folder. |
| **Pricing, Packaging & Monetization** | Completely free `MIT` open-source CLI (`$0`); zero commercial SaaS, paid enterprise tier, or seat licensing exists. |
| **Sales Motion & Adoption Loop** | Instant developer adoption: run `colima start` (`--runtime containerd` or `--kubernetes`), keep existing `docker`/`kubectl` workflows, and avoid proprietary desktop licenses. |
| **Ecosystem, Partnerships & Moats** | Anchors adoption on `lima-vm/lima`, shared `Docker`/`k8s.io` image caches, GPU-accelerated AI container support, and package-manager ubiquity. |
| **Retention, Expansion & Risks** | Retains macOS fleets via simplicity, but inherits `Lima` multi-GB RAM reservations, `429` open issues, and broad volume-mount/`docker.sock` risks. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Wire `Colima` profiles cleanly as an optional `SandboxProvider` target (`ADR-0008`) for teams running `Docker`, `containerd`, or `Kubernetes` integration tests on macOS.
* **Zero-lock-in land-and-expand:** Default everyday agent tasks to zero-VM pure-Rust `srx-sandbox` (`Landlock`, `Seatbelt`, `AppContainer`) and fast `Tier1MicroVm` backends with CoW worktrees and deny-by-default mounts.
* **Boundary messaging:** Keep `Colima` free and optional for heavy container suites without reserving gigabytes of laptop RAM or exposing `docker.sock` during routine coding edits.

---

## How Sharbh Surpasses or Uses This

### What Makes Colima Effective Today

* Delivers the cleanest `MIT`-licensed headless container UX on macOS and Linux (`32,123` stars, `v0.10.3`), unifying Docker, `containerd`/`nerdctl`, Kubernetes, and `Incus` over `Lima` with zero GUI bloat.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` `SandboxProvider`:** Allows operators to dispatch Linux container or `k8s` integration suites to an existing `colima` profile without bundling Go or `Lima` inside Sharbh.
* **Lightweight default confinement:** Uses zero-VM `Landlock`, `Seatbelt`, and `AppContainer` plus fast `Tier1MicroVm` providers by default for instant agent step isolation.
* **Deny-by-default mount discipline:** Refuses automatic writable home-directory mounts and blocks exposing `docker.sock` to untrusted agent commands.

### Structural Weaknesses Sharbh Refuses to Inherit

* Permanent multi-gigabyte Linux VM overhead for routine local code editing.
* Requiring separate external `docker`/`kubectl`/`incus` CLIs just to run sandboxed steps.
* Overbroad default volume-mount or socket sharing with untrusted agents.

---

## Primary Sources

* [abiosoft/colima Repository (MIT)](https://github.com/abiosoft/colima)
* [abiosoft/colima Releases](https://github.com/abiosoft/colima/releases)
* [abiosoft/colima README](https://github.com/abiosoft/colima/blob/main/README.md)
* [Colima Official Documentation](https://colima.run/docs/)

---

## Cross-References

* [Lima Dossier](../lima/README.md)
* [nvx Dossier](../nvx/README.md)
* [microsandbox Dossier](../microsandbox/README.md)
* [E2B Dossier](../e2b/README.md)
* [Cloud & Container Sandboxes Cluster](../cloud-sandboxes/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
