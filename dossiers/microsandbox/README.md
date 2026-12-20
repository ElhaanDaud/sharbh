# Microsandbox

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** `https://github.com/superradcompany/microsandbox` (`msb` CLI, Rust/Python/TypeScript/Go SDKs)
* **Access & License:** **Apache-2.0** for the runtime and SDKs. The `libkrunfw` guest kernel stays under **GPL-2.0** and must stay externally provisioned.
* **Language / Stack:** **Rust** runtime over **libkrun** with **OCI** image support
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `superradcompany/microsandbox` | SPDX `Apache-2.0` | release `v0.8.7` | stars `9,502` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Provides `msb` commands for `run`, `exec`, volumes, ports, and snapshots. |
| **TUI** | None | No interactive terminal multiplexer exists. |
| **Desktop GUI** | None | No desktop workspace exists. |
| **IDE** | None | No native editor or LSP client exists. |
| **Web** | None | No browser workspace or `wasm32` client exists. |
| **Mobile** | None | No iOS or Android app exists. |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot wallboard interface exists. |

---

## Core Concepts and Technical Mechanisms

* **MicroVM runtime:** Microsandbox boots hardware-isolated virtual machines through `libkrun` with a separate guest kernel and memory space.
* **Cross-platform hypervisors:** It targets Linux `KVM`, macOS Apple Silicon `Hypervisor.framework`, and Windows `WHP`.
* **Fast startup:** MicroVMs start in under 100 ms on tuned hosts for short agent tasks.
* **OCI workflow:** Users pull standard container images from Docker Hub, GHCR, or any OCI registry.
* **State snapshots:** The runtime saves, restores, and forks live sandbox state across runs.
* **Rootfs customization:** Microsandbox patches root filesystems before boot and mounts named host volumes.
* **Agent integration:** Companion `MCP` servers and agent skills let coding agents request isolated sandboxes.
* **External firmware kernel:** `libkrunfw` packages the `GPL-2.0` Linux kernel image separately from the `Apache-2.0` runtime.

---

## Architectural Trade-offs and Limitations

* **External GPL-2.0 firmware:** `libkrunfw` carries `GPL-2.0` terms. Sharbh must keep `libkrunfw` as an external host dependency.
* **C library boundary:** `libkrun` introduces native dynamic library installation and ABI maintenance across three operating systems.
* **Container image drift:** Pulled OCI images bring large attack surfaces unless teams pin digests and scan layers.
* **Narrow product scope:** Microsandbox handles VM execution only. It omits editors, diffs, worktrees, and human review flows.

---

## How Sharbh Surpasses or Uses This

### What Makes Microsandbox Effective Today

* Combines Docker-style OCI workflows with true microVM hardware isolation.
* Supports Linux, macOS Apple Silicon, and Windows from one Rust runtime.
* Adds snapshot fork flows and `MCP` tool bindings for agent-driven execution.

### How Sharbh Uses It as Interop

* **Optional microVM backend:** `srx-sandbox` keeps native OS sandboxes as the default tier. Users can enable Microsandbox as an optional `Interop` provider for untrusted OCI tasks.
* **Zero bundled GPL-2.0 artifacts:** Sharbh never ships `libkrunfw` binaries or kernel source inside Sharbh packages.
* **Policy-gated mounts:** `srx-policy` checks `Cedar` rules before Sharbh binds any host volume or network egress route.
* **Digest-pinned images:** Sharbh rejects unpinned OCI tags in default fail-closed mode.

### Structural Weaknesses Sharbh Refuses to Inherit

* Distribution of `GPL-2.0` guest kernel blobs inside permissive release artifacts.
* Unverified mutable OCI tags that break reproducible agent runs.
* Runtime-only scope without native terminal persistence, editors, or review workflows.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
