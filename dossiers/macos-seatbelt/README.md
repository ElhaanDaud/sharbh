# macOS Seatbelt

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Apple App Sandbox Docs](https://developer.apple.com/documentation/security/app_sandbox) | [apple/containerization](https://github.com/apple/containerization)
* **Access & License:** **Proprietary** macOS kernel facility (TrustedBSD MAC framework); `sandbox-exec` and `sandbox_init` **deprecated** by Apple with no public un-entitled CLI replacement
* **Language / Stack:** Scheme-like Sandbox Profile Language (`SBPL`) executed via `/usr/bin/sandbox-exec` on the host XNU kernel
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **macOS Seatbelt (`sandbox-exec`)**
<!-- srx:research:start -->
* **Verified Snapshot:** OS facility `macOS TrustedBSD MAC / sandbox-exec` (deprecated) + `apple/containerization` v1.0+ companion | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `/usr/bin/sandbox-exec -f profile.sb <cmd>` confines child CLI subprocesses directly. |
| **TUI** | Indirect | Wraps terminal tools and agent loops spawned from shells or daemons. |
| **Desktop GUI** | Indirect | Native Mac App Store GUIs use entitled App Sandbox rather than `sandbox-exec`. |
| **IDE** | Indirect | Used internally by CLI coding agents (Claude Code, Codex) for macOS subprocess confinement. |
| **Web** | None | Kernel-local macOS facility only. |
| **Mobile** | None | iOS uses separate platform-enforced sandboxes outside CLI control. |
| **Tablet** | None | Same iPadOS platform restriction. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Deprecation gap:** Apple deprecated `sandbox-exec` and `sandbox_init` in favor of entitled App Sandbox (GUI apps only), leaving CLI/daemon runtimes with no official non-deprecated replacement for host-native macOS binaries.
* **Apple `containerization` boundary (`v1.0.0+`):** Apple's Swift container CLI spawns one lightweight VM per Linux container via Virtualization framework — it does **not** sandbox native macOS host binaries such as `xcodebuild`, `codesign`, or Metal compilers.
* **SBPL rule scopes:** Supports `(deny default)`, `(allow file-read* ...)`, `(allow file-write* (subpath ...))`, and direct `(deny network-outbound)` socket rules.
* **Known Mach/XPC gap:** SBPL cannot reliably block indirect network egress relayed through host Mach services or system daemons (`nsurlsessiond`, LaunchServices).

---

## Core Concepts and Technical Mechanisms

* **Zero-VM-overhead MAC confinement:** Attaches SBPL policies to child processes directly on the XNU kernel with sub-millisecond startup latency.
* **Native Apple toolchain support:** Confines host-only tools (`xcodebuild`, `codesign`, Metal, local `cargo` builds) that cannot execute inside Linux-guest microVMs.
* **Path-scoped filesystem isolation:** Restricts read/write access to explicit project worktree and temp subpaths while blocking `~/.ssh` and `~/.aws`.
* **Best-effort Tier 2 fallback:** Serves Intel Macs and `<=macOS 15` systems where hardware containerization microVMs are unavailable.

```mermaid
flowchart LR
    Daemon["srx-sandbox (macOS Host)"] --> Scrub["Scrub Env Secrets + Block UDS Inheritance"]
    Scrub --> Sb["/usr/bin/sandbox-exec (SBPL Profile)"]
    Sb --> Tool["Native Toolchain (cargo / xcodebuild / codesign)"]
    Tool --> Proxy["Host Egress Proxy (Pinned Allowlist)"]
    Tool -. "Indirect Mach/XPC Gap" .-> Sys["System Daemons (nsurlsessiond)"]
```

---

## Empirical Metrics and Benchmarks

* **Startup latency:** Sub-millisecond kernel profile attach compared to seconds for VM boot (`Unmeasured` exact p95 delta inside Sharbh CI).
* **Airgap completeness:** **Incomplete standalone** — Mach/XPC indirect IPC paths allow host-mediated egress unless paired with proxy/network controls.
* **Binary availability:** Present on current macOS releases; future removal risk requires runtime probing on every OS upgrade (`srx doctor`).

---

## Security Posture, CVEs, and User Pain Points

* **Indirect Mach/XPC egress bypass:** Cannot enforce strict `Airgap-Local` isolation alone because system daemons proxy requests outside direct socket rules.
* **Deprecation and removal risk:** Relying solely on deprecated `/usr/bin/sandbox-exec` risks abrupt breakage on future macOS major releases.
* **Ambient environment secret leak:** Seatbelt does not scrub inherited env vars, leaving API keys visible unless cleared explicitly prior to spawn.
* **`posix_spawn` and MAC edge cases:** Public security writeups highlight ongoing fragility in macOS CLI sandboxing relative to Linux `Landlock` + `seccomp` + user namespaces.

---

## Architectural Trade-offs and Limitations

* **macOS-only proprietary API:** Zero parity on Linux (`Landlock`/`seccomp`) or Windows.
* **Subprocess-only scope:** Confines spawned commands rather than in-process library code.
* **Shared XNU kernel:** Weaker isolation boundary than hardware-virtualized microVMs for untrusted `Dark Factory` automation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Near-zero startup overhead for constraining native macOS builds (`Xcode`, `codesign`, Metal) where Linux microVMs cannot execute.
* Remains the only widely available built-in subprocess guardrail on Intel Macs and older macOS releases.

### How Sharbh Outperforms or Uses It

* **Explicitly badged Tier 2 `Interop` (`srx-sandbox`):** Wraps `/usr/bin/sandbox-exec` behind `SandboxProvider` with a clear capability badge marking it **incapable of strict `Airgap-Local` alone** (`ADR-0001`, `ADR-0004`, `FF-SEC-001`).
* **Compensating host hardening:** Strips long-lived bearer secrets before spawn, injects credentials solely inside the host egress proxy pinned to `(scheme, host, path_prefix)`, blocks UDS socket inheritance, and logs enforcement in `srx-audit.db` (`ADR-0005`, `ADR-0007`).
* **Tier 1 escalation + `srx doctor` probe:** Routes Linux-compatible strict runs to `apple/containerization` microVMs on Apple Silicon and probes `sandbox-exec` availability on every OS upgrade (`ADR-0002`, `ADR-0003`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never claim Seatbelt enforces airgapped zero-egress privacy alone despite Mach/XPC indirect paths.
* Never inherit host API keys into `sandbox-exec` child environments.
* Never rely on a deprecated proprietary macOS CLI as the sole isolation gate for untrusted automation.

---

## Primary Sources

* [Apple App Sandbox Documentation](https://developer.apple.com/documentation/security/app_sandbox)
* [apple/containerization Repository](https://github.com/apple/containerization)
* [Sandbox Runtime Dossier](../sandbox-runtime/README.md)

---

## Cross-References

* [Sandbox Runtime Dossier](../sandbox-runtime/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
