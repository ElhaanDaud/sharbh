# Bubblewrap

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [containers/bubblewrap](https://github.com/containers/bubblewrap)
* **Access & License:** Open-source, **`LGPL-2.1+`** (strict out-of-process CLI invocation only; zero linking or vendoring into Sharbh's `MIT` core)
* **Language / Stack:** C CLI utility (`bwrap`) constructing Linux `mount`, `user`, `PID`, `net` (`--unshare-net`), `IPC`, and `UTS` namespaces without root daemons
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bubblewrap (`bwrap`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containers/bubblewrap` | SPDX `NOASSERTION` | release `v0.13.1` | stars `9,952` | pushed `2026-11-25` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Bubblewrap (`v0.13.1`) is an unprivileged, daemonless C CLI utility that builds isolated Linux namespaces for individual subprocesses without Docker or root daemons.

* **Full Linux namespace isolation:** Creates fresh `mount`, `user`, `PID`, `network` (`--unshare-net`), `IPC`, and `UTS` namespaces while dropping Linux capabilities and setting `PR_SET_NO_NEW_PRIVS`.
* **Minimal selective bind mounts:** Assembles tight root filesystems with explicit `--ro-bind`, `--bind`, `--tmpfs`, and `--proc` arguments so untrusted commands see only the active worktree and required shared libraries.
* **Sub-millisecond startup:** Avoids container-daemon IPC and microVM boot cost, fitting fast per-command agent execution.
* **Ubuntu 24.04+ AppArmor `userns` barrier:** Default `kernel.apparmor_restrict_unprivileged_userns=1` blocks `bwrap` (`uid map: Permission denied` / `RTM_NEWADDR: Operation not permitted`) unless an explicit `/etc/apparmor.d/bwrap` profile grants `userns,`.
* **Defense-in-depth pairing:** Combines cleanly with native Linux `Landlock` and `seccomp` BPF filters inside `srx-sandbox-sys` for path- and syscall-level restrictions.
* **`LGPL-2.1+` copyleft boundary:** Kept strictly out-of-process as a system `bwrap` binary invoked via `Command`, never linked into Sharbh's `MIT` Cargo workspace.
* **Battle-tested desktop lineage:** Underpins Flatpak desktop sandboxing and several Linux coding-agent CLIs.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `bwrap` C binary configured entirely via explicit namespace and mount flags. |
| TUI | None | Wrapper executable only; passes child TTY streams through transparently. |
| Desktop GUI | None | Headless Linux sandbox tool (used beneath Flatpak desktop apps). |
| IDE | Indirect | Invoked beneath `srx-sandbox` to isolate agent shell tools and builds on Linux. |
| Web | None | No web interface. |
| Mobile | None | Linux desktop/server only. |
| Tablet | None | Linux desktop/server only. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Network isolation flag:** `--unshare-net` disconnects the child completely from host network interfaces (enabling `Airgap-Local` even on Linux kernels `<6.7`).
* **Process cleanup:** `--die-with-parent` tears down sandboxed child process trees automatically when the parent worker exits.
* **AppArmor profile fix (Ubuntu 24.04+):** Targeted `/etc/apparmor.d/bwrap` granting `userns,` avoids globally disabling `kernel.apparmor_restrict_unprivileged_userns`.
* **Runtime probe:** `srx doctor` checks `/proc/sys/kernel/apparmor_restrict_unprivileged_userns` and runs a real unprivileged `userns` test before trusting `bwrap`.

---

## Architecture

```mermaid
flowchart LR
  Worker["srx-sandbox Worker (Linux)"] --> Probe["srx doctor (AppArmor userns Probe)"]
  Probe --> Pass["OK: Out-of-Process bwrap (LGPL-2.1+)"]
  Probe --> Fail["Blocked: Fail-Closed Diagnostic / Tier 1 Firecracker"]
  Pass --> NS["--unshare-net / --ro-bind / --die-with-parent"]
  NS --> LSM["Native Rust landlock + seccompiler (srx-sandbox-sys)"]
  LSM --> Proxy["Host Egress Proxy (Zero Tokens in Child env)"]
```

* Probing `userns` upfront guarantees Ubuntu 24.04+ hosts fail closed with clear remediation instead of silently dropping into unconfined execution.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `9,952` GitHub stars, release `v0.13.1`, pushed `2026-11-25`, SPDX `NOASSERTION` (`containers/bubblewrap`, `LGPL-2.1+`).
* **Startup overhead:** Lightweight fork/exec namespace setup runs markedly faster than Docker daemon containers or KVM microVMs.
* **Benchmark note:** Sharbh contains no local latency measurement comparing `bwrap` + `Landlock` + `seccomp` against `Firecracker` microVMs on Linux CI.

---

## Architectural Trade-offs, Security & User Pain Points

* **Ubuntu 24.04+ AppArmor breakage:** Fails out-of-the-box with `uid map: Permission denied` or `RTM_NEWADDR: Operation not permitted` under `kernel.apparmor_restrict_unprivileged_userns=1`.
* **`LGPL-2.1+` licensing boundary:** Static linking or source embedding violates Sharbh's `MIT` core posture; must remain an external CLI executable.
* **Linux-only and shared kernel:** Zero macOS parity; shares the host Linux kernel (weaker than hardware-isolated KVM microVMs against kernel vulnerabilities).
* **No built-in egress proxy:** `--unshare-net` blocks all networking; selective API access still needs a host-side credential-injecting proxy.
* **Silent-fallback hazard:** Naive wrappers that ignore `bwrap` exit errors accidentally execute untrusted commands directly on the host OS.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Daemonless, battle-tested Linux namespace builder enabling `--unshare-net`, minimal `--ro-bind` roots, and `--die-with-parent` cleanup at fork/exec speed.
* Standard primitive across Flatpak and Linux developer sandboxes.

### How Sharbh Outperforms or Uses It
* **Out-of-process `Interop` only:** Calls system `bwrap` strictly via `Command` arguments — zero `LGPL-2.1+` code linked or vendored into Sharbh's `MIT` workspace.
* **Defense-in-depth LSM stacking:** Pairs `bwrap` mount/PID/net namespaces with native Rust `landlock` and `seccompiler` inside `srx-sandbox-sys`.
* **Fail-closed `userns` probing:** Detects Ubuntu 24.04+ AppArmor blocks in `srx doctor` and emits explicit profile instructions or switches to Tier 1 `Firecracker` — never executing unsandboxed silently.
* **Proxy-only secrets:** Keeps API keys out of `/proc/<pid>/environ` inside the namespace via Sharbh's host credential-injecting egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `LGPL-2.1+` C code linked inside Sharbh's `MIT` Cargo workspace.
* No blind assumption that unprivileged `userns` works on Ubuntu 24.04+ without runtime probing.
* No silent fallback to unconfined host execution on AppArmor denial.

---

## Primary Sources

* [containers/bubblewrap GitHub repository](https://github.com/containers/bubblewrap)
* [Bubblewrap AppArmor Ubuntu 24.04 profile notes](https://github.com/containers/bubblewrap/issues)
* [Linux namespaces manual (`namespaces(7)`)](https://man7.org/linux/man-pages/man7/namespaces.7.html)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
