# containerd / BuildKit / Kata Containers / gVisor

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [containerd/containerd](https://github.com/containerd/containerd)
* **Access & License:** CNCF Graduated / **Apache-2.0**
* **Language / Stack:** Go / Rust / C
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`containerd` / `BuildKit` / `Kata Containers` / `gVisor`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containerd/containerd` | SPDX `Apache-2.0` | release `v2.4.3` | stars `21,610` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

These four `Apache-2.0` / CNCF projects form the standard OCI execution, build-caching, and strong-isolation runtime layer on Linux hosts and Kubernetes clusters:

* **`containerd` (CNCF Graduated):** Industry-standard OCI container runtime daemon managing image pulls, snapshots, and lifecycle supervision.
* **`BuildKit`:** Concurrent DAG-based container build engine with content-addressed layer caching and reproducible build graphs.
* **`Kata Containers`:** Lightweight hardware-virtualized microVM OCI runtime (strong VM kernel boundary for untrusted agent execution).
* **`gVisor`:** User-space application kernel (`runsc`) intercepting Linux syscalls before they reach the host kernel, narrowing container-escape blast radius (also underpins `Agent Substrate`).

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** External **Go / Rust / C** daemons and kernel/VM shims managed by the Linux host or Kubernetes node, not linked into Sharbh.
* **Licensing & supply-chain posture:** CNCF Graduated / **`Apache-2.0`**; discovered out-of-process, never bundled into desktop installers.
* **Platform asymmetry:** Linux-only host runtimes (`Kata` needs KVM/nested-virt; `gVisor` adds syscall interception overhead for heavy compiler workloads; macOS Apple Silicon `>=26` uses `apple/containerization` for Linux guests instead).
* **Verdict rationale:** Standard OCI/sandbox runtime layer for Linux container and cluster backends.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Standardizes reproducible OCI execution (`containerd`/`BuildKit`) and stronger-than-container isolation (`Kata` microVMs, `gVisor` user-space kernel) across existing Linux CI and cluster infrastructure.
* Avoids vendor-locked proprietary container engines.

### How Sharbh Outperforms or Uses It
* **Pluggable `SandboxProvider` backends:** Maps `Kata` and `gVisor` to Tier 1 / hardened Tier 2 `SandboxProvider` descriptors carrying explicit `{target_os_arch, supports_suspend_resume, egress_enforcement, fs_mode, max_latency_class}` metadata — letting Sharbh choose OS-native Landlock/seccomp locally on Linux or burst into `Kata`/`gVisor` when running untrusted code at cluster scale.
* **Zero host-daemon prerequisite for solo editing:** Local developer workflows run natively with `srx-sandbox-sys` (Landlock/seccomp on Linux, Seatbelt fallback on native macOS) without requiring `containerd` or `BuildKit` on every task.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No silent fallback from microVM to unconfined container:** Fail-closed `SandboxProvider` selection reports capability downgrades explicitly via `srx doctor`.
* **No shared-kernel complacency for untrusted execution:** Isolates hostile or untrusted targets inside `Kata` / `gVisor` / microVM tiers with OS netns egress locks rather than plain Docker flags.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B, Section 18.1, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
