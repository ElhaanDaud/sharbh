# containerd / BuildKit / Kata Containers / gVisor

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [containerd/containerd](https://github.com/containerd/containerd)
* **Access & License:** CNCF Graduated / **Apache-2.0**
* **Language / Stack:** Go, Rust, and C (`containerd` CRI daemon, `BuildKit` DAG builder, `Kata Containers` microVM OCI runtime, `gVisor` `runsc` user-space kernel)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`containerd` / `BuildKit` / `Kata Containers` / `gVisor`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containerd/containerd` | SPDX `Apache-2.0` | release `v2.4.3` | stars `21,610` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

These four `Apache-2.0` CNCF/OCI projects form the standard Linux container lifecycle, image-build, and strong-isolation runtime layer supporting CI runners and Kubernetes clusters.

* **`containerd` (`v2.4.3`, CNCF Graduated):** High-level OCI container daemon managing image pulls, snapshotters, storage attachments, and shim supervision over Kubernetes `CRI`.
* **`BuildKit`:** Concurrent DAG-based image builder with content-addressed layer caching and reproducible graph execution behind Docker and `nerdctl`.
* **`Kata Containers`:** Lightweight hardware-virtualized microVM OCI runtime (via QEMU, Cloud Hypervisor, or Firecracker) delivering separate guest kernels per pod.
* **`gVisor` (`runsc`):** User-space application kernel intercepting Linux syscalls before they reach the host kernel, shrinking container-escape blast radius (also underpinning `Agent Substrate`).
* **OCI Image and Runtime Specs:** Decouples unpacked image bundles from shim selection so operators swap `runc`, `Kata`, or `runsc` without rebuilding workloads.
* **Plug-in shim architecture:** `containerd` invokes low-level sandbox runtimes cleanly per workload class depending on trust level.
* **Linux host anchor:** Targets Linux servers and CI clusters; macOS Apple Silicon `>=26` uses `apple/containerization` for Linux guests instead.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `ctr`, `nerdctl`, `buildctl`, `runsc`, and `kata-runtime` manage images, builds, and sandboxes on Linux. |
| TUI | None | Standard CLI diagnostics and JSON logs; no interactive TUI. |
| Desktop GUI | None | No native desktop app (external wrappers like Docker Desktop/OrbStack sit above). |
| IDE | None | Invoked indirectly via CI, devcontainers, or remote `SandboxProvider` plugins. |
| Web | None | Exposes gRPC/CRI APIs only. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **RuntimeClass selection:** Kubernetes pods switch from shared-kernel `runc` to `kata` or `gvisor` (`runsc`) via `runtimeClassName`.
* **BuildKit remote cache:** `buildctl` exports/imports content-addressed cache layers to OCI registries or local directories for fast CI rebuilds.
* **`gVisor` platform flag:** `runsc --platform=systrap` (or `kvm`) tunes syscall interception overhead versus hardware requirements.
* **Descriptor metadata:** Sharbh's `SandboxProvider` records `{target_os_arch, supports_suspend_resume, egress_enforcement, fs_mode, max_latency_class}` explicitly for every runtime backend.

---

## Architecture

```mermaid
flowchart LR
  Task["Untrusted / Cluster Task"] --> SB["SandboxProvider Trait (Capability Descriptor)"]
  SB --> Local["Local Default: Landlock + seccomp / Seatbelt"]
  SB --> CRI["Linux Cluster: containerd v2.4.3 + BuildKit"]
  CRI --> Kata["Kata Containers (MicroVM Kernel Isolation)"]
  CRI --> GVisor["gVisor runsc (User-Space Syscall Kernel)"]
```

* Explicit `SandboxProvider` capability descriptors stop silent downgrades from microVM isolation to plain shared-kernel containers.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `21,610` GitHub stars, release `v2.4.3`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`containerd/containerd`).
* **Governance tier:** `containerd` is CNCF Graduated; all four projects use permissive `Apache-2.0` terms.
* **Benchmark note:** Sharbh contains no local latency benchmark comparing `Kata` microVMs, `gVisor` `runsc`, and native Linux `Landlock` on Rust compilation workloads.

---

## Architectural Trade-offs, Security & User Pain Points

* **Linux-only host daemons:** Cannot run natively on macOS laptops without nested Linux virtualization.
* **Heavy compile syscall overhead:** `gVisor` (`runsc`) syscall interception slows I/O-heavy Rust/C++ builds relative to native `Landlock` or KVM microVMs.
* **`Kata` KVM prerequisite:** Hardware-virtualized microVMs require `/dev/kvm` or nested virtualization unavailable on many restricted cloud runners.
* **Shared-kernel `runc` risk:** Falling back silently from `Kata`/`gVisor` to plain `runc` exposes the host kernel to untrusted container escapes.
* **Daemon complexity:** Requiring `containerd` and `BuildKit` for solo local editing violates zero-daemon laptop ergonomics.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Standardizes reproducible OCI builds (`BuildKit`), lifecycle management (`containerd`), and strong isolation (`Kata`, `gVisor`) across Linux CI and cluster fleets.
* Fully permissive `Apache-2.0` / CNCF governance free of proprietary container lock-in.

### How Sharbh Outperforms or Uses It
* **Pluggable `SandboxProvider` backends:** Exposes `Kata` and `gVisor` with explicit capability descriptors for untrusted or cluster-burst workloads while keeping solo laptops daemonless.
* **Native OS-level local default:** Runs local tasks through `srx-sandbox-sys` (`Landlock`/`seccomp` on Linux, `Seatbelt` fallback on macOS) with zero `containerd` prerequisite.
* **Fail-closed downgrade checks:** Surfaces any sandbox capability downgrade loudly in `srx doctor` and blocks untrusted runs lacking kernel/VM isolation.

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
