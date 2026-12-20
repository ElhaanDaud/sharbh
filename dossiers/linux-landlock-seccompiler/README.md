# Linux Landlock + seccompiler

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [landlock-lsm/linux](https://github.com/landlock-lsm/linux)
* **Access & License:** `landlock` **MIT OR Apache-2.0**; `seccompiler` **Apache-2.0 OR BSD-3-Clause**
* **Language / Stack:** **Rust** crates calling Linux LSM (Landlock) and BPF (`seccomp`) syscalls directly
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Linux Landlock + `seccompiler`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `landlock-lsm/linux` | SPDX `NOASSERTION` | release `v7.3-rc5` | stars `48` | pushed `2026-10-01` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Together, the `landlock` crate and `rust-vmm/seccompiler` provide unprivileged, daemonless, near-zero-startup process confinement on Linux without requiring root, container daemons, or kernel modules.

* **Landlock ABI Versioning (Kernel Constraints):**
  * **Linux `5.13+` (`ABI::V1`):** Introduces unprivileged filesystem access-control rulesets restricting read, write, execute, and directory traversal beneath explicit allowed paths.
  * **Linux `6.7+` (`ABI::V4`):** Adds network TCP bind/connect port restrictions. On kernels older than `6.7`, Landlock cannot block outbound TCP connections on its own.
  * **Best-Effort Degradation:** Applications probe the running kernel's supported Landlock ABI at startup. However, silent best-effort downgrade must not be allowed when strict isolation is requested.
* **`seccompiler` (BPF Syscall Filtering):** Compiles JSON or Rust rule definitions into static classic BPF (`cBPF`) programs installed via `prctl(PR_SET_NO_NEW_PRIVS)` and `seccomp(SECCOMP_SET_MODE_FILTER)` to allowlist exact syscalls and arguments.
* **Post-Fork Trampoline Constraint:** Applying Landlock and seccomp inside a spawning parent requires installing rules inside the child between `fork` and `exec` via `unsafe CommandExt::pre_exec` (an async-signal-safe leaf trampoline with zero heap allocation or lock acquisition after fork).

---

## Architectural Trade-offs & Limitations

* **Linux-only primitive:** Zero macOS parity; requires a separate `SandboxProvider` backend on Apple platforms.
* **Shared host kernel:** Protects against accidental path writes and unauthorized syscalls, but offers weaker containment than a hardware-virtualized microVM (`Firecracker`) against Linux kernel vulnerabilities.
* **Kernel `<6.7` egress gap:** On Linux `5.13–6.6`, Landlock lacks TCP rules; strict `Airgap-Local` requires pairing with Linux network namespaces (`netns`) plus a host egress proxy or a Tier 1 microVM.
* **Audit-sensitive `unsafe` block:** `CommandExt::pre_exec` requires isolating all `unsafe` syscall plumbing inside a tightly audited crate (`srx-sandbox-sys`) using pre-allocated BPF/FD state prepared before `fork`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Daemonless, unprivileged confinement with sub-millisecond startup overhead—ideal for wrapping high-frequency agent tool invocations and test commands.
* Permissive Rust crates (`MIT OR Apache-2.0` and `Apache-2.0 OR BSD-3-Clause`) compile directly into static Linux binaries with zero C CLI dependencies.
* Combines fine-grained filesystem/TCP LSM limits with syscall-level BPF allowlisting.

### How Sharbh Outperforms or Uses It
* **Core Tier 2 Linux `Foundation` inside `srx-sandbox-sys`:** Sharbh pre-compiles `seccompiler` BPF programs and opens/validates Landlock ruleset descriptors before `fork`, keeping the `unsafe CommandExt::pre_exec` trampoline minimal, async-signal-safe, and confined to one audited crate outside `srxd`.
* **Explicit ABI probing & fail-closed capability descriptors:** `srx doctor` and `SandboxProvider` probe exact kernel version (`>=5.13` FS vs `>=6.7` TCP), exposing `{target_os_arch, supports_suspend_resume, egress_enforcement, fs_mode, max_latency_class}`. On kernels `<6.7`, Sharbh visibly badges Landlock as **incapable of strict `Airgap-Local` alone** and refuses to silently downgrade policy requirements—requiring OS `netns` + host egress proxy or Tier 1 `Firecracker`.
* **Layered with `Cedar` and credential-injecting proxy:** Combines kernel enforcement with Z3-analyzable `cedar-policy` checks and keeps long-lived API/SSH secrets completely out of child environments and `/proc/<pid>/environ`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Silent best-effort Landlock downgrade when a user selects `Airgap-Local` on a Linux `<6.7` kernel.
* Spreading `unsafe pre_exec` calls or raw BPF assembly across unrelated worker crates.
* Treating shared-kernel Tier 2 confinement as equivalent to hardware-virtualized microVM isolation against untrusted kernel-exploit workloads.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
