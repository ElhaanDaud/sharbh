# Bubblewrap

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [containers/bubblewrap](https://github.com/containers/bubblewrap)
* **Access & License:** Open-source, **LGPL-2.1+** (`containers/bubblewrap`)
* **Language / Stack:** C CLI binary (`bwrap`) wrapping Linux namespaces (`mount`, `user`, `PID`, `net`, `IPC`, `UTS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bubblewrap (`bwrap`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containers/bubblewrap` | SPDX `NOASSERTION` | release `v0.13.1` | stars `9,952` | pushed `2026-11-25` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Bubblewrap (`bwrap`) is an unprivileged, daemonless C utility that constructs isolated Linux namespaces for individual subprocesses without requiring Docker or root daemons.

* **Namespace Construction:** Creates fresh `mount`, `user`, `PID`, `network` (`--unshare-net`), `IPC`, and `UTS` namespaces, drops capabilities, and sets `PR_SET_NO_NEW_PRIVS`.
* **Selective Bind Mounts:** Assembles a minimal root filesystem using explicit `--ro-bind`, `--bind`, `--tmpfs`, and `--proc` flags so untrusted build/agent processes see only the target worktree and required runtime libraries.
* **Fast Per-Command Startup:** Adds minimal fork/exec latency compared to container engines or microVMs.

---

## Architectural Trade-offs & Limitations

* **Ubuntu 23.10+ / 24.04+ AppArmor `userns` restriction:** Distros shipping default `kernel.apparmor_restrict_unprivileged_userns=1` block `bwrap` out of the box unless an administrator installs a root-owned AppArmor profile granting `userns` permission.
* **`LGPL-2.1+` licensing boundary:** Static linking or embedding `bwrap` source into Sharbh's `MIT` Rust core violates the clean-room permissive license posture; it must stay strictly out-of-process as an external CLI binary.
* **Linux-only and shared host kernel:** Offers zero macOS parity and shares the host Linux kernel (weaker than KVM microVMs against kernel exploits).
* **No built-in syscall/path LSM layering alone:** Usually paired with Landlock and `seccomp` BPF filters for defense in depth.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Battle-tested CLI for assembling minimal read-only/read-write mount namespaces and network-isolated (`--unshare-net`) subprocesses without a daemon.
* Used across Linux desktop sandboxes (Flatpak) and coding CLIs for fast local command isolation.

### How Sharbh Outperforms or Uses It
* **Out-of-process `Interop` only (zero LGPL linking):** Sharbh never links or vendors `bwrap` code. When present on Linux, `srx-sandbox` invokes the system `bwrap` binary strictly over `Command` arguments paired with native Rust `landlock` + `seccompiler` inside `srx-sandbox-sys` to supply mount/PID/network namespaces (enabling `netns` isolation for `Airgap-Local` even on Linux `<6.7`).
* **Fail-closed `userns` probing in `srx doctor`:** Sharbh checks `/proc/sys/kernel/apparmor_restrict_unprivileged_userns` and performs an actual unprivileged `userns` probe during `srx doctor` and session startup. On Ubuntu 24.04+ systems where `bwrap` is blocked, Sharbh fails closed with an actionable diagnostic (AppArmor profile instructions or fallback selection to Tier 1 `Firecracker` / Landlock-only downgraded badge)—never silently running commands unsandboxed.
* **Host credential-injecting egress proxy:** Networked commands pass through a local Unix-socket/loopback proxy inside `srx-sandbox` so API tokens never enter the `bwrap` namespace or `/proc/<pid>/environ`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Linking `LGPL-2.1+` C code inside Sharbh's `MIT` workspace.
* Assuming unprivileged user namespaces work universally on modern Ubuntu/hardened Linux distributions without runtime probing.
* Silently falling back to unconfined host execution when `bwrap` exits with AppArmor permission errors.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
