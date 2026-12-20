# NVX

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** `https://github.com/microsoft/nvx` (`nvx-rs`, 919 GitHub stars)
* **Access & License:** **MIT** for the Rust VMM wrapper and tools. The Linux guest kernel stays under **GPL-2.0** and must stay externally provisioned.
* **Language / Stack:** **Rust** over Microsoft **OpenVMM** with **Linux** guest userlands
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/nvx` | SPDX `MIT` | release `v0.1.0-dev.7131135067d5` | stars `919` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs microVM workloads and guest utilities from the host command line. |
| **TUI** | None | No interactive terminal multiplexer or dashboard exists. |
| **Desktop GUI** | None | No desktop window or control panel exists. |
| **IDE** | None | No editor integration or LSP client exists. |
| **Web** | None | No browser client or `wasm32` build exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No wallboard or 10-foot interface exists. |

---

## Core Concepts and Technical Mechanisms

* **Hardware isolation:** NVX puts untrusted agent workloads inside a hardware-isolated microVM instead of a shared host kernel.
* **OpenVMM backend:** NVX builds on OpenVMM, a cross-platform virtual machine monitor written in Rust.
* **Hypervisor targets:** NVX supports Windows Hypervisor Platform (`WHP`), Linux `KVM` (`/dev/kvm`), and Linux `MSHV` (`/dev/mshv`).
* **Guest userlands:** NVX boots minimal Linux guests based on Alpine, Ubuntu, or Azure Linux images.
* **Research lineage:** Microsoft Research and Azure Research built NVX from Nanvix concepts for agent execution.
* **MXC role:** NVX acts as a microVM backend inside the Microsoft eXecution Container (`MXC`) stack.
* **Kernel boundary:** The host supplies a Linux guest kernel externally. Sharbh never bundles or redistributes a `GPL-2.0` kernel binary.

---

## Architectural Trade-offs and Limitations

* **External GPL-2.0 kernel:** MicroVM execution requires a Linux guest kernel. Projects under `MIT` must provision that kernel outside the repository.
* **No macOS backend:** NVX targets Windows `WHP` and Linux `KVM` or `MSHV`. It lacks Apple Silicon `Hypervisor.framework` support.
* **No ADE workflow:** NVX executes guest workloads only. It omits editors, diffs, worktrees, policy graphs, and human review interfaces.
* **Operational setup:** Host hypervisor device access requires local privilege setup on Linux and Windows.

---

## How Sharbh Surpasses or Uses This

### What Makes NVX Effective Today

* Uses a Rust virtual machine monitor (`OpenVMM`) for memory-safe host emulation.
* Gives hardware-level isolation for untrusted code across Windows `WHP` and Linux `KVM` or `MSHV`.
* Supports small Alpine, Ubuntu, and Azure Linux guest images tailored for agent tasks.

### How Sharbh Uses It as Interop

* **Optional tier-two sandbox:** `srx-sandbox` keeps OS-native isolation as the default path. It invokes NVX only as an optional `Interop` target per ADR-0008.
* **Strict license boundary:** Sharbh never vendors or bundles `GPL-2.0` Linux guest kernels or patches. Users supply an approved kernel path at runtime.
* **Unified policy layer:** `srx-policy` evaluates `Cedar` rules before Sharbh launches an NVX guest. The guest receives scoped mounts and network policies only.
* **Cross-surface control:** Sharbh exposes NVX session state across CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Lack of macOS Apple Silicon hypervisor coverage inside one runtime.
* Bundled `GPL-2.0` guest kernel blobs that violate Sharbh license boundaries.
* Sandbox-only scope without editors, stacked diffs, worktrees, or policy audit logs.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
