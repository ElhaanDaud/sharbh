# macOS Seatbelt

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Apple Sandbox Guide](https://developer.apple.com/documentation/security/app_sandbox)
* **Access & License:** **Proprietary** macOS kernel facility (TrustedBSD MAC framework); **deprecated** by Apple with no un-entitled CLI replacement
* **Language / Stack:** Scheme-like Sandbox Profile Language (SBPL) executed via `/usr/bin/sandbox-exec`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **macOS Seatbelt (`sandbox-exec`)**

---

## Core Concepts & Technical Mechanisms

macOS Seatbelt (`sandbox-exec`) applies Mandatory Access Control (MAC) rules written in SBPL to child processes directly on the host XNU kernel, with near-zero startup latency and no VM boot overhead.

* **Native macOS Subprocess Coverage:** Because processes run directly on the host macOS kernel, Seatbelt can confine native Apple toolchains (`xcodebuild`, `codesign`, Metal compilers, local `cargo` builds) that cannot execute inside Linux-guest `apple/containerization` microVMs.
* **Filesystem & Socket Rules:** SBPL profiles restrict file reads/writes to explicit project/worktree subpaths and filter direct `network-outbound` socket calls.

---

## Architectural Trade-offs & Limitations

* **Indirect Mach/XPC egress gap:** Seatbelt SBPL profiles do **not** reliably prevent indirect network egress or data exfiltration performed via host Mach services, XPC helpers, or system daemons (`nsurlsessiond`, LaunchServices, etc.). Consequently, Seatbelt **cannot enforce strict `Airgap-Local` alone**.
* **Deprecation & removal risk:** Apple deprecated `sandbox-exec` and `sandbox_init` without providing a public un-entitled replacement CLI for third-party developer tools.
* **Shared XNU kernel & ambient env:** Does not scrub environment variables (API keys in inherited env remain readable), wraps only spawned subprocesses (not in-process code), and shares the host XNU kernel.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Zero-VM-overhead filesystem write confinement for native macOS builds (`Xcode`, `codesign`, Metal) where Linux microVMs cannot run.
* Remains the only widely available built-in subprocess guardrail on Intel Macs and `<=macOS 15` systems.

### How Sharbh Outperforms or Uses It
* **Explicitly badged best-effort Tier 2 `Interop`:** Sharbh wraps `/usr/bin/sandbox-exec` behind `SandboxProvider` with an explicit capability flag marking it **incapable of strict `Airgap-Local` alone**. On Apple Silicon macOS 26+ for Linux-compatible workloads, `srx-sandbox` directs strict isolation runs to `apple/containerization` Tier 1 microVMs.
* **Compensating layers inside `srx-sandbox`:** Before invoking `sandbox-exec`, Sharbh strips all long-lived bearer secrets from child environment variables, injects credentials only at the host-side egress proxy for pinned `(scheme, host, path_prefix)` allowlists, blocks IPC socket inheritance (`client`/`worker`/`admin` UDS sockets + per-launch capability tokens), and logs policy enforcement in `srx-audit.db`.
* **Runtime deprecation detection:** `srx doctor` probes `/usr/bin/sandbox-exec` usability on every OS upgrade and fails closed with clear user guidance if Apple removes or restricts the binary in a future macOS release.

### Structural Weaknesses Sharbh Refuses to Inherit
* Claiming Seatbelt enforces airgapped zero-egress privacy despite Mach/XPC indirect IPC paths.
* Inheriting host environment secrets into `sandbox-exec` child processes.
* Relying on a deprecated proprietary macOS CLI as the sole isolation strategy for untrusted `Dark Factory` automation.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
