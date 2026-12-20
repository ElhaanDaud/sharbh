# Apple Containerization

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [apple/containerization](https://github.com/apple/containerization)
* **Access & License:** Open-source, **Apache-2.0** (`apple/containerization` and companion `apple/container` CLI)
* **Language / Stack:** **Swift** framework over macOS `Virtualization.framework` (`VZVirtualMachine`), minimal static Linux `vminitd` (Swift/C, PID 1) speaking **gRPC over `vsock`**, `virtio-blk` (EXT4), and `virtiofs` host mounts
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apple Containerization (`apple/containerization`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apple/containerization` | SPDX `Apache-2.0` | release `0.61.0` | stars `9,065` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Apple's `apple/containerization` (`0.61.0`) executes OCI-compliant Linux container images using a **microVM-per-container** model natively atop macOS `Virtualization.framework` — eliminating traditional shared utility VMs.

* **Hardware-isolated microVM-per-container:** Boots every container inside its own lightweight `VZVirtualMachine` with a dedicated Linux kernel instead of sharing one large Linux utility VM across containers.
* **Minimal `vminitd` PID 1:** Compiles a tiny static Swift Linux binary (via Swift's Static Linux SDK) with zero dynamic desktop libraries to boot fast inside each microVM.
* **gRPC over `vsock` control channel:** Drives process spawning, stdio streaming, signals, and lifecycle events between macOS host and guest `vminitd` without network-stack overhead.
* **`virtio-blk` + `virtiofs` storage:** Backs container root filesystems with EXT4 `virtio-blk` images and mounts host project folders directly over low-latency `virtiofs`.
* **Companion `apple/container` CLI:** Adds port publishing (`-p` / `--publish`), IPv6 support, and `container machine` workflows for developer scripting.
* **Strict hardware/OS floor:** Requires **Apple Silicon** (`arm64`) and **macOS 26+** for full networking and runtime support; macOS 15 suffers severe networking gaps blocking strict-egress isolation.
* **Linux-guest scope only:** Cannot execute native macOS builds (`Xcode`, `xcodebuild`, `codesign`, SwiftUI previews, or Metal shaders) inside Linux microVMs.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Companion `apple/container` CLI (`container run`, `build`, `ls`, `machine`, `-p`/`--publish`). |
| TUI | None | Standard CLI output and container logs; no full-screen TUI. |
| Desktop GUI | None | Headless Swift framework and CLI; no standalone desktop app. |
| IDE | Indirect | Used as an underlying OCI/sandbox backend via `SandboxProvider` CLI IPC. |
| Web | None | No web dashboard. |
| Mobile | None | macOS host only. |
| Tablet | None | macOS host only. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Port publishing flags:** `-p` / `--publish` exposes guest ports selectively when strict egress mode permits.
* **Host probe gate:** `srx doctor` checks both `arm64` architecture and macOS version `>=26` before enabling strict Tier 1 `Airgap-Local` mode.
* **Cache placement optimization:** Keeping heavy Cargo `target/` or `node_modules` inside `virtio-blk` EXT4 scratch volumes avoids `virtiofs` metadata churn across deep trees.
* **Out-of-process Swift boundary:** Invoked strictly via CLI/helper IPC — zero Swift toolchains linked inside `srxd`.

---

## Architecture

```mermaid
flowchart LR
  Task["Untrusted Linux Agent Task (Apple Silicon macOS 26+)"] --> Probe["srx doctor (arm64 + macOS 26+ Probe)"]
  Probe --> SB["SandboxProvider Trait (Out-of-Process CLI IPC)"]
  SB --> VZ["apple/containerization (Virtualization.framework)"]
  VZ --> Init["vminitd PID 1 (gRPC over vsock)"]
  Init --> FS["virtio-blk (EXT4 Cache) + virtiofs (Worktree)"]
  Probe --> Fallback["Intel / macOS 15 / Xcode: Seatbelt or Remote Linux"]
```

* Explicit host-version probing ensures Sharbh never silently assumes macOS 15 or Intel Macs have Tier 1 `Airgap-Local` parity with macOS 26+ Apple Silicon.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `9,065` GitHub stars, release `0.61.0`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`apple/containerization`).
* **Boot speed note:** Upstream and Apple developer docs report sub-second lightweight Linux microVM startup via `Virtualization.framework` and static `vminitd`.
* **Benchmark note:** Sharbh contains no local `virtiofs` vs `virtio-blk` Cargo build timing comparison inside this workspace.

---

## Architectural Trade-offs, Security & User Pain Points

* **Narrow platform/OS floor:** Apple Silicon only (`arm64`); macOS 15 (Sequoia) lacks full networking parity required for strict-egress Tier 1 isolation; zero Linux host support.
* **No native macOS guest toolchain:** Cannot compile or sign Xcode, SwiftUI, Metal, or `codesign` artifacts inside Linux microVMs.
* **Per-VM RAM & `virtiofs` tax:** Separate kernels consume more RAM per container than Linux namespaces, and `virtiofs` adds metadata overhead on massive source trees.
* **Swift framework linkage gap:** Cannot link natively into Rust `srxd`; requires CLI/helper IPC.
* **Younger compose ecosystem:** Multi-container orchestration remains less mature than Docker Compose.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* True hardware-virtualized microVM-per-container isolation for OCI Linux workloads natively on Apple Silicon under permissive `Apache-2.0` terms.
* Clean `vminitd` gRPC-over-`vsock` control path and native `virtiofs` mounts without proprietary desktop VM daemons.

### How Sharbh Outperforms or Uses It
* **Opt-in Tier 1 `Interop` backend:** Wrapped behind `SandboxProvider` over CLI/helper IPC (zero Swift in `srxd`) for untrusted Linux tasks and `Dark Factory` runs on Apple Silicon macOS 26+.
* **Honest `srx doctor` capability probing:** Verifies `arm64` and macOS `>=26`; switches explicitly to labeled best-effort Tier 2 `Seatbelt` or remote Linux for Intel Macs, `<=macOS 15`, or Xcode/Metal builds.
* **Fast scratch caches and proxy secrets:** Stores heavy build caches in `virtio-blk` EXT4 scratch volumes, coordinates host worktrees via APFS `clonefile`, and keeps secrets strictly inside Sharbh's host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* No assuming macOS 15 or Intel Macs match macOS 26+ Apple Silicon virtualization networking.
* No claiming Linux-guest microVMs replace native Xcode/Metal/`codesign` build pipelines.
* No Swift framework dependencies inside Sharbh's pure-Rust control daemon.

---

## Primary Sources

* [apple/containerization GitHub repository](https://github.com/apple/containerization)
* [apple/container CLI repository](https://github.com/apple/container)
* [Apple Virtualization.framework documentation](https://developer.apple.com/documentation/virtualization)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
