# Apple Containerization

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [apple/containerization](https://github.com/apple/containerization)
* **Access & License:** Open-source, **Apache-2.0** (`apple/containerization` and companion `apple/container` CLI)
* **Language / Stack:** **Swift** framework on macOS `Virtualization.framework`; minimal `vminitd` (Swift/C) speaking gRPC-over-vsock; `virtio-blk` (EXT4) and `virtiofs` host mounts
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apple Containerization (`apple/containerization`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apple/containerization` | SPDX `Apache-2.0` | release `0.61.0` | stars `9,065` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Apple's `apple/containerization` framework executes standard OCI Linux container images using a **microVM-per-container** model natively atop macOS `Virtualization.framework`.

* **Hardware-Isolated Linux MicroVMs:** Each container boots inside its own lightweight VM managed by `vminitd` over `gRPC`-via-`vsock`, eliminating the single shared Linux utility VM used by traditional macOS Docker Desktop setups.
* **Storage & Filesystem Integration:** Uses `virtio-blk` backed by EXT4 images for container root filesystems and `virtiofs` for bind-mounted host project directories.
* **v1.0 Networking & CLI Features:** Adds port publishing (`-p`/`--publish`), IPv6 support, and `container machine` tooling via the companion `apple/container` CLI.

---

## Architectural Trade-offs & Limitations

* **Strict platform & OS floor:** **Apple Silicon only** (no Intel Mac, no Linux). Optimized networking and runtime support requires **macOS 26+**; macOS 15 (Sequoia) suffers severe networking limitations that block full strict-egress workflows.
* **Linux guests only:** Cannot execute native macOS builds (Xcode, `xcodebuild`, `codesign`, SwiftUI previews, or Metal shaders) inside the guest microVM.
* **Per-VM memory & `virtiofs` overhead:** Higher RAM footprint per running container than shared-kernel Linux namespaces; `virtiofs` introduces metadata/I/O overhead across deep source trees (`node_modules`, Cargo `target/`).
* **Swift framework boundary:** Native Swift API requires CLI/helper interop rather than direct Rust crate linking; multi-container compose tooling remains younger than Docker Compose.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Delivers true hardware-virtualized microVM-per-container isolation for OCI Linux workloads natively on Apple Silicon without proprietary desktop VM daemons.
* Permissive `Apache-2.0` licensing aligns cleanly with Sharbh's supply-chain requirements.
* Speaks standard OCI images with `virtiofs` worktree mounts and `vsock` guest control.

### How Sharbh Outperforms or Uses It
* **Optional Tier 1 macOS Linux-guest `Interop`:** Wrapped out-of-process behind Sharbh's `SandboxProvider` trait via CLI/helper IPC (never linking Swift into `srxd`). Used for untrusted Linux/containerized agent tasks and `Dark Factory` runs on Apple Silicon macOS 26+.
* **Host-version probing in `srx doctor`:** Verifies both CPU architecture (`arm64`) and macOS version (`>=26`) before advertising strict Tier 1 `Airgap-Local` support. On Intel Macs, `<=macOS 15`, or native macOS toolchain builds (Xcode/Metal/`codesign`), Sharbh explicitly switches to labeled best-effort Tier 2 Seatbelt or remote Linux execution rather than failing silently.
* **Mitigating `virtiofs` churn:** Keeps large ephemeral build caches inside `virtio-blk` EXT4 scratch volumes and coordinates agent worktrees via APFS `clonefile` on the host, while keeping long-lived secrets in Sharbh's host-side credential-injecting egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* Assuming macOS 15 or Intel Macs have feature parity with macOS 26+ Apple Silicon networking and virtualization APIs.
* Pretending a Linux-guest microVM replaces native macOS Xcode/Metal/`codesign` build pipelines.
* Linking Swift framework toolchains directly into Sharbh's pure-Rust control daemon.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
