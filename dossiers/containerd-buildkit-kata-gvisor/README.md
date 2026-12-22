# containerd / BuildKit / Kata Containers / gVisor

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [containerd/containerd](https://github.com/containerd/containerd)
* **Access & License:** CNCF Graduated / **Apache-2.0**
* **Language / Stack:** Go, Rust, and C (`containerd` CRI daemon, `BuildKit` DAG builder, `Kata Containers` microVM OCI runtime, `gVisor` `runsc` user-space kernel)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`containerd` / `BuildKit` / `Kata Containers` / `gVisor`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containerd/containerd` | SPDX `Apache-2.0` | release `v2.4.3` | stars `21,610` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ctr`, `nerdctl`, `buildctl`, `runsc`, and `kata-runtime` manage images, builds, and sandboxes on Linux. |
| **TUI** | None | Standard CLI diagnostics and JSON logs; no interactive TUI. |
| **Desktop GUI** | None | No native desktop app (external wrappers like Docker Desktop/OrbStack sit above). |
| **IDE** | None | Invoked indirectly via CI, devcontainers, or remote `SandboxProvider` plugins. |
| **Web** | None | Exposes gRPC/CRI APIs only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **RuntimeClass selection:** Kubernetes pods switch from shared-kernel `runc` to `kata` or `gvisor` (`runsc`) via `runtimeClassName`.
* **BuildKit remote cache:** `buildctl` exports/imports content-addressed cache layers to OCI registries or local directories for fast CI rebuilds.
* **`gVisor` platform flag:** `runsc --platform=systrap` (or `kvm`) tunes syscall interception overhead versus hardware requirements.
* **Descriptor metadata:** Sharbh's `SandboxProvider` records `{target_os_arch, supports_suspend_resume, egress_enforcement, fs_mode, max_latency_class}` explicitly for every runtime backend.

---

## Core Concepts & Technical Mechanisms

These four `Apache-2.0` `CNCF`/`OCI` projects form the standard `Linux` container lifecycle, image-build, and strong-isolation runtime layer supporting `CI` runners and `Kubernetes` clusters.

* **`containerd` (`v2.4.3`, `CNCF` Graduated):** High-level `OCI` container daemon managing image pulls, snapshotters, storage attachments, and shim supervision over `Kubernetes` `CRI`.
* **`BuildKit`:** Concurrent `DAG`-based image builder with content-addressed layer caching and reproducible graph execution behind `Docker` and `nerdctl`.
* **`Kata Containers`:** Lightweight hardware-virtualized `microVM` `OCI` runtime (via `QEMU`, `Cloud Hypervisor`, or `Firecracker`) delivering separate guest kernels per pod.
* **`gVisor` (`runsc`):** User-space application kernel intercepting `Linux` syscalls (`--platform=systrap` / `kvm`) before they reach the host kernel, shrinking escape blast radius.
* **`OCI` Image & Runtime Specs:** Decouples unpacked image bundles from shim selection so operators swap `runc`, `Kata`, or `runsc` without rebuilding workloads.
* **Plug-in shim architecture:** `containerd` invokes low-level sandbox runtimes cleanly per workload class depending on trust level.
* **`RuntimeClass` switching:** `Kubernetes` pods pick `kata` or `gvisor` via `runtimeClassName` instead of shared-kernel `runc`.
* **Remote layer caching (`buildctl`):** Exports content-addressed `BuildKit` layers to `OCI` registries for fast `CI` rebuilds.
* **Explicit `SandboxProvider` descriptors:** Sharbh tracks `{target_os_arch, supports_suspend_resume, egress_enforcement, fs_mode, max_latency_class}` to block silent downgrades.
* **`Linux` host anchor:** Targets `Linux` servers and `CI` clusters; `macOS` `Apple Silicon` uses `apple/containerization` for `Linux` guests instead.

```mermaid
flowchart LR
  Task["Untrusted / Cluster Task"] --> SB["SandboxProvider Trait (Capability Descriptor)"]
  SB --> Local["Local Default: Landlock + seccomp / Seatbelt"]
  SB --> CRI["Linux Cluster: containerd v2.4.3 + BuildKit"]
  CRI --> Kata["Kata Containers (MicroVM Kernel Isolation)"]
  CRI --> GVisor["gVisor runsc (User-Space Syscall Kernel)"]
```

---

## Release Notes and Feature Evolution

* **`containerd` `v2.4.3` (`21,610` stars, pushed `2026-12-20`):** Active `CNCF` Graduated `Apache-2.0` daemon powering modern `CRI` fleets, `BuildKit` caches, `Kata` microVMs, and `gVisor` `runsc`.
* **Companion stack maturity:** All four projects stay permissive `Apache-2.0` without proprietary container lock-in.
* **Sharbh intake status (verified `2026-12-20`):** Permanent optional `Linux`/cluster **`Interop`** behind `SandboxProvider` capability descriptors.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Flag / Resource | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `runtimeClassName` | K8s Pod | Selects `kata` or `gvisor` (`runsc`) | Fail-closed `SandboxProvider` check |
| `runsc --platform=systrap` | `gVisor` | Syscall interception mode (`systrap`/`kvm`) | Explicit `max_latency_class` |
| `buildctl` cache flags | `BuildKit` | Content-addressed `OCI` layer cache | Remote `CI` builder `Interop` |
| `ctr` / `nerdctl` | CLI | Local `Linux` image/container ops | Optional cluster/CI runner only |
| `SandboxProvider` descriptor | Sharbh | Tracks OS, egress, suspend, FS mode | Blocks silent downgrade to `runc` |

---

## Developer Workflow Analysis

1. **Solo laptop default:** `srx-sandbox-sys` runs native `Landlock`/`seccomp` (`Linux`) or `Seatbelt` fallback (`macOS`) with zero `containerd` daemon.
2. **Cluster/untrusted burst:** `srx-cluster` selects `Kata Containers` (`microVM`) or `gVisor` (`runsc`) via `runtimeClassName` and `SandboxProvider` descriptors.
3. **Verify capability:** `srx doctor` surfaces any missing `/dev/kvm` or downgrade and refuses untrusted tasks lacking kernel/VM isolation.
4. **Build `OCI` images:** `CI` runners use `BuildKit` content-addressed caches without requiring `BuildKit` on solo laptops.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `21,610` GitHub stars, release `v2.4.3`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`containerd/containerd`).
* **Governance tier:** `containerd` is `CNCF` Graduated; all four projects use permissive `Apache-2.0` terms.
* **Benchmark note:** Sharbh contains no local latency benchmark comparing `Kata` microVMs, `gVisor` `runsc`, and native `Linux` `Landlock` on `Rust` compilation workloads (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`Linux`-only host daemons:** Cannot run natively on `macOS` laptops without nested `Linux` virtualization.
* **Heavy compile syscall overhead (pain point):** `gVisor` (`runsc`) syscall interception slows I/O-heavy `Rust`/`C++` builds relative to native `Landlock` or `KVM` microVMs.
* **`Kata` `/dev/kvm` prerequisite (pain point):** Hardware-virtualized microVMs require `/dev/kvm` or nested virtualization unavailable on many restricted cloud runners.
* **Shared-kernel `runc` risk:** Falling back silently from `Kata`/`gVisor` to plain `runc` exposes the host kernel to untrusted container escapes.
* **Daemon complexity:** Requiring `containerd` and `BuildKit` for solo local editing violates zero-daemon laptop ergonomics.
* **CVEs and advisories:** Host `containerd`/`runc`/`BuildKit` fleets require active `OCI` patch cadence; Sharbh tracks no linked C/Go daemon inside `MIT` core.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Industry-standard `Apache-2.0` `CNCF`/`OCI` stack (`21,610` stars, `v2.4.3`); strong `Kata` microVM and `gVisor` `runsc` isolation; content-addressed `BuildKit`. |
| **Weaknesses** | `Linux`-only daemons; `gVisor` I/O compile overhead; `Kata` `/dev/kvm` prerequisite; daemon ops tax on solo laptops. |
| **Opportunities** | Exposing `Kata`/`gVisor` cleanly via `SandboxProvider` descriptors for untrusted/cluster tasks while keeping solo laptops daemonless (`Landlock`/`Seatbelt`). |
| **Threats** | Silent fallback from `Kata`/`gVisor` to shared-kernel `runc` exposing host kernels to container escapes. |

### Strategic Takeaways

* **SO:** Expose `Kata` and `gVisor` behind explicit `SandboxProvider` capability descriptors for untrusted/cluster bursts (`FF-SEC-002`).
* **WO:** Keep solo laptops daemonless via `srx-sandbox-sys` (`Landlock`/`seccomp` on `Linux`, `Seatbelt` fallback on `macOS`).
* **ST:** Fail closed in `srx doctor` and refuse silent downgrades to shared-kernel `runc` (`ADR-0001`, `ADR-0006`).
* **WT:** Never link `Go`/`C` container daemons into Sharbh's `MIT` pure-Rust `srxd`.

---

## Competitive Positioning and TCO

| Dimension | `containerd`/`Kata`/`gVisor` | Plain `runc` Container | `Sharbh` (`srx-sandbox-sys`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`CNCF`/`OCI`) | `Apache-2.0` | `MIT` core (`$0`) | Pure permissive |
| **Idle Footprint** | Daemon + `microVM`/kernel | Daemon + shared kernel | Zero extra daemon locally | Laptop-friendly |
| **Offline / Air-Gap** | Cached `OCI` images | Cached images | Full `AirgapLocal` default | Local-first |
| **Isolation Strength** | Guest kernel / user kernel | Shared host kernel | Tiered local + cluster | Fail-closed |
| **Sharbh Status** | Optional cluster `Interop` | Never downgrade silently | Built-in local default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Platform / SRE Lead** | Isolate untrusted cluster builds. | Silent `runc` fallback hazards. | Low; standard `runtimeClassName`. | Explicit `SandboxProvider` descriptors. |
| **Solo Laptop Dev** | Sandbox agents without daemons. | `containerd`/`BuildKit` RAM tax. | Zero; native OS primitives. | `srx-sandbox-sys` (`Landlock`/`Seatbelt`). |
| **CI Engineer** | Cache multi-stage `OCI` builds. | Slow cold rebuilds on runners. | Zero; standard `OCI` registries. | Remote `BuildKit` `Interop`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Poisoned `OCI` image mimics build base. | Content-addressed digests. | Pin image digests + `sigstore` check. |
| **Tampering** | Pod drops silently from `kata` to `runc`. | Explicit capability descriptor. | Fail-closed check in `srx-cluster`. |
| **Repudiation** | Disputed runtime used for untrusted job. | Pod `runtimeClassName` log. | Record descriptor in `srx-audit.db`. |
| **Information Disclosure** | Container escape reads host secrets. | `Kata` / `gVisor` isolation. | Host credential-injecting egress proxy. |
| **Denial of Service** | `gVisor` syscall overhead stalls builds. | Select `kvm`/`Kata` for builds. | Label `max_latency_class` per class. |
| **Elevation of Privilege** | Shared-kernel `runc` exploit hits host. | Separate guest/user kernel. | Reject `runc` on untrusted jobs. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Silent downgrade to shared-kernel `runc`** | Critical | Medium | Host kernel escape exposure | `srx doctor` check | Fail closed; abort untrusted task. |
| **Missing `/dev/kvm` blocks `Kata` pods** | High | High | Cluster burst job fails | Capability probe | Route to `gVisor` `systrap` or reject. |
| **`gVisor` slows `Rust`/`C++` builds** | Medium | High | High CI wall-clock cost | Timing metric | Prefer `Kata`/`Landlock` for compile jobs. |
| **Stale `BuildKit` remote cache poisoning** | High | Low | Compromised CI artifact | Digest mismatch | Require signed `OCI` cache provenance. |
| **`containerd` ops tax on developer laptop** | Low | High | Heavy disk/RAM overhead | RSS monitor | Keep local runs on `srx-sandbox-sys`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud infrastructure architects, `Kubernetes` platform teams, and CI/CD operators running untrusted multi-tenant Linux builds across four `CNCF`/`OCI` projects. |
| **Positioning & Messaging** | Establishes vendor-neutral `Apache-2.0` standards across `containerd` (`v2.4.3`, `21,610` stars, CNCF Graduated), `BuildKit`, `Kata Containers`, and `gVisor` (`runsc`). |
| **Distribution & Acquisition Channels** | Embeds natively across managed `Kubernetes` clouds, Linux distributions, `Docker`/`nerdctl` toolchains, and `buildctl` CI runners (`ctr`, `kata-runtime`, `runsc`). |
| **Pricing, Packaging & Monetization** | Pure `Apache-2.0` open-source infrastructure (`$0` software license); cloud providers monetize managed compute and `/dev/kvm` nodes separately. |
| **Sales Motion & Adoption Loop** | Top-down platform standardization: clusters adopt `containerd` + `BuildKit`, then add `Kata` or `gVisor` `runtimeClassName` profiles for untrusted workloads. |
| **Ecosystem, Partnerships & Moats** | Maintains broad `CNCF` and `OCI` spec governance across cloud vendors, preventing proprietary runtime lock-in through pluggable shims. |
| **Retention, Expansion & Risks** | Deeply entrenched in Linux clusters, yet brings heavy laptop daemon ops, `gVisor` compile overhead, `/dev/kvm` limits, and silent `runc` downgrade risks. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Expose `Kata Containers` and `gVisor` (`runsc`) cleanly behind `SandboxProvider` capability descriptors (`FF-SEC-002`, `ADR-0001`–`ADR-0008`) for untrusted Linux cluster bursts inside `srx-cluster`.
* **Zero-lock-in land-and-expand:** Keep solo developer laptops daemonless with native `srx-sandbox-sys` (`Landlock`/`seccomp` on Linux, `Seatbelt` on macOS) and fail closed via `srx doctor` so pods never downgrade silently to `runc`.
* **Boundary messaging:** Let Linux CI clusters keep standard `CNCF` `containerd`/`BuildKit`/`Kata`/`gVisor` fleets while Sharbh's `MIT` pure-Rust `srxd` stays free of Go/C daemon dependencies.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Standardizes reproducible `OCI` builds (`BuildKit`), lifecycle management (`containerd`), and strong isolation (`Kata`, `gVisor`) across `Linux` CI and cluster fleets.
* Fully permissive `Apache-2.0` / `CNCF` governance free of proprietary container lock-in.

### How Sharbh Outperforms or Uses It

* **Pluggable `SandboxProvider` backends:** Exposes `Kata` and `gVisor` with explicit capability descriptors for untrusted or cluster-burst workloads while keeping solo laptops daemonless (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-SEC-002`).
* **Native OS-level local default:** Runs local tasks through `srx-sandbox-sys` (`Landlock`/`seccomp` on `Linux`, `Seatbelt` fallback on `macOS`) with zero `containerd` prerequisite (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Fail-closed downgrade checks:** Surfaces any sandbox capability downgrade loudly in `srx doctor` and blocks untrusted runs lacking kernel/VM isolation (`ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No silent fallback from microVM or user-space kernel isolation to unconfined shared-kernel `runc`.
* No mandatory `containerd` or `BuildKit` daemon on solo developer laptops.
* No Go/C container daemon linked into Sharbh's `MIT` pure-Rust `srxd`.

---

## Primary Sources

* [containerd/containerd GitHub repository](https://github.com/containerd/containerd)
* [BuildKit GitHub repository](https://github.com/moby/buildkit)
* [Kata Containers](https://katacontainers.io/) and [gVisor](https://gvisor.dev/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16B, 18.1, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
