# macOS Seatbelt

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Apple App Sandbox Docs](https://developer.apple.com/documentation/security/app_sandbox) *(VM companion tracked separately in [Apple Containerization Dossier](../apple-containerization/README.md))*
* **Access & License:** **Proprietary** macOS kernel facility (TrustedBSD MAC framework); `sandbox-exec` and `sandbox_init` **deprecated** by Apple with no public un-entitled CLI replacement
* **Language / Stack:** Scheme-like Sandbox Profile Language (`SBPL`) executed via `/usr/bin/sandbox-exec` on the host XNU kernel
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **macOS Seatbelt (`sandbox-exec`)**
<!-- srx:research:start -->
* **Verified Snapshot:** source `developer.apple.com/documentation/security/app_sandbox` | license `Proprietary` (XNU TrustedBSD MAC; `sandbox-exec` deprecated) | verified `2026-12-21` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `/usr/bin/sandbox-exec -f profile.sb <cmd>` confines child CLI subprocesses directly. |
| **TUI** | Partial | Wraps terminal tools and agent loops spawned from shells or daemons. |
| **Desktop GUI** | Partial | Native Mac App Store GUIs use entitled App Sandbox rather than `sandbox-exec`. |
| **IDE** | Partial | Used internally by CLI coding agents (Claude Code, Codex) for macOS subprocess confinement. |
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

## Core Concepts & Technical Mechanisms

`macOS Seatbelt` (`/usr/bin/sandbox-exec`) attaches `Scheme`-like `SBPL` profiles directly to child processes on the `XNU` `TrustedBSD MAC` framework, providing sub-millisecond best-effort confinement for native `macOS` toolchains.

* **Zero-VM-overhead `MAC` confinement:** Attaches `SBPL` profiles directly on the `XNU` kernel with sub-millisecond startup latency.
* **Native Apple toolchain support:** Confines host-only tools (`xcodebuild`, `codesign`, `Metal`, local `cargo`) that cannot run inside `Linux`-guest microVMs.
* **Path-scoped filesystem rules:** Uses `(deny default)`, `(allow file-read* ...)`, and `(allow file-write* (subpath ...))` to block `~/.ssh` and `~/.aws`.
* **Socket egress rule:** Supports direct `(deny network-outbound)` rules on raw child sockets.
* **Known `Mach`/`XPC` indirect egress gap:** Cannot reliably block network egress relayed through `nsurlsessiond` or `LaunchServices`.
* **Deprecation status:** Apple deprecated `sandbox-exec` and `sandbox_init` in favor of entitled `App Sandbox` (`GUI` apps only).
* **Companion `apple/containerization` (`v1.0.0+`):** Runs `Linux` containers in lightweight VMs via `Virtualization` framework—never sandboxes native `macOS` host binaries.
* **Best-effort `Tier 2` fallback:** Serves `Intel` Macs and `<=macOS 15` systems lacking `containerization` microVMs.
* **No env-var scrubbing built in:** Child processes inherit ambient API keys unless stripped explicitly before spawn.
* **`srx doctor` upgrade probe:** Probes `/usr/bin/sandbox-exec` availability on every `macOS` major OS upgrade.

```mermaid
flowchart LR
    Daemon["srx-sandbox (macOS Host)"] --> Scrub["Scrub Env Secrets + Block UDS Inheritance"]
    Scrub --> Sb["/usr/bin/sandbox-exec (SBPL Profile)"]
    Sb --> Tool["Native Toolchain (cargo / xcodebuild / codesign)"]
    Tool --> Proxy["Host Egress Proxy (Pinned Allowlist)"]
    Tool -. "Indirect Mach/XPC Gap" .-> Sys["System Daemons (nsurlsessiond)"]
```

---

## Release Notes and Feature Evolution

* **Long-term deprecation:** Apple deprecated `sandbox-exec` and `sandbox_init` without publishing an un-entitled `CLI` replacement for host-native `macOS` binaries.
* **`apple/containerization` `v1.0.0+` companion:** Added `Virtualization`-framework lightweight `Linux` VMs on `Apple Silicon`, leaving `xcodebuild`/`codesign` on `Seatbelt` `Tier 2`.
* **Sharbh intake status (verified `2026-12-20`):** Explicitly badged **`Tier 2` `Interop`** — incapable of strict `Airgap-Local` alone.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Rule | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `/usr/bin/sandbox-exec -f profile.sb` | CLI | Attaches `SBPL` profile on `XNU` | Wrapped by `srx-sandbox` (`Tier 2`) |
| `(deny default)` | `SBPL` | Fail-closed baseline policy | Default profile template |
| `(allow file-write* (subpath ...))` | `SBPL` | Restricts writes to worktree/tmp | Blocks `~/.ssh` and `~/.aws` |
| `(deny network-outbound)` | `SBPL` | Blocks direct sockets (not `Mach`/`XPC`) | Paired with pinned host egress proxy |
| `srx doctor` probe | Health | Checks binary presence per OS bump | Flags removal / downgrade loudly |

---

## Developer Workflow Analysis

1. **Scrub environment:** `srx-sandbox` strips long-lived bearer secrets and blocks `UDS` socket inheritance before spawn.
2. **Apply `SBPL` profile:** Runs `/usr/bin/sandbox-exec -f profile.sb <cmd>` for native `macOS` tools (`cargo`, `xcodebuild`, `codesign`).
3. **Proxy egress:** Routes authorized traffic through the host credential-injecting egress proxy pinned to `(scheme, host, path_prefix)` and logs events in `srx-audit.db`.
4. **Escalate strict runs:** Routes `Linux`-compatible strict `Airgap-Local` tasks to `apple/containerization` microVMs on `Apple Silicon`.

---

## Empirical Metrics and Benchmarks

* **Startup latency:** Sub-millisecond kernel profile attach compared to seconds for VM boot (`Unmeasured` exact p95 delta inside Sharbh CI).
* **Airgap completeness:** **Incomplete standalone** — `Mach`/`XPC` indirect IPC paths allow host-mediated egress unless paired with proxy/network controls.
* **Binary availability:** Present on current `macOS` releases; future removal risk requires runtime probing on every OS upgrade (`srx doctor`).

---

## Security Posture, CVEs, and User Pain Points

* **Indirect `Mach`/`XPC` egress bypass (pain point):** Cannot enforce strict `Airgap-Local` isolation alone because system daemons proxy requests outside direct socket rules.
* **Deprecation and removal risk (pain point):** Relying solely on deprecated `/usr/bin/sandbox-exec` risks abrupt breakage on future `macOS` major releases.
* **Ambient environment secret leak:** Seatbelt does not scrub inherited env vars, leaving API keys visible unless cleared explicitly before spawn.
* **`posix_spawn` and `MAC` edge cases:** Public security writeups highlight ongoing fragility in `macOS` CLI sandboxing relative to `Linux` `Landlock` + `seccomp` + user namespaces.
* **CVEs and advisories:** Proprietary `XNU` kernel facility; Apple ships fixes via `macOS` updates (`Undisclosed` internal profile changes).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Sub-millisecond `XNU` profile attach; confines native `macOS` tools (`xcodebuild`, `codesign`, `Metal`) where `Linux` VMs cannot run; built-in on `Intel` Macs. |
| **Weaknesses** | Deprecated by Apple with no public `CLI` replacement; `Mach`/`XPC` egress bypass (`nsurlsessiond`); no env scrubbing; shared `XNU` kernel. |
| **Opportunities** | Pairing badged `Tier 2` `Seatbelt` (with env scrubbing + egress proxy) alongside `Tier 1` `apple/containerization` microVMs on `Apple Silicon`. |
| **Threats** | Abrupt removal of `/usr/bin/sandbox-exec` in a future `macOS` release and silent data exfil via `Mach`/`XPC` system daemons. |

### Strategic Takeaways

* **SO:** Badge `sandbox-exec` clearly as `Tier 2` `Interop` inside `srx-sandbox`, incapable of strict `Airgap-Local` alone (`FF-SEC-001`).
* **WO:** Strip bearer secrets, block `UDS` inheritance, inject creds via pinned host egress proxy, and log in `srx-audit.db`.
* **ST:** Escalate strict `Linux`-compatible jobs to `Tier 1` `apple/containerization` microVMs on `Apple Silicon` (`ADR-0001`, `ADR-0006`).
* **WT:** Probe `/usr/bin/sandbox-exec` in `srx doctor` on every `macOS` upgrade and refuse silent un-sandboxed fallback.

---

## Competitive Positioning and TCO

| Dimension | `macOS Seatbelt` (`Tier 2`) | `apple/containerization` (`Tier 1`) | `Linux` `Landlock`+`seccomp` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Proprietary OS built-in | Open Swift `Linux` VM | `Linux` kernel built-in | Zero fee |
| **Idle Footprint** | Zero daemon / `<1 ms` | Lightweight VM boot | Zero daemon / `<1 ms` | Fast local |
| **Offline / Air-Gap** | Incomplete (`Mach`/`XPC`) | Strong (guest kernel) | Strong with namespaces | Honesty badge |
| **Native `Xcode` Fit** | Full (`xcodebuild`/`codesign`) | Cannot run `macOS` bins | N/A | Right tier |
| **Sharbh Status** | Badged `Tier 2` `Interop` | `Tier 1` on Apple Silicon | Primary `Linux` backend | Clean boundary |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **macOS / iOS Dev** | Constrain native `xcodebuild` runs. | `Linux` VMs cannot run `macOS` bins. | Zero (`sandbox-exec` built-in). | Badged `Tier 2` + env scrub. |
| **Security Architect** | Prevent false air-gap claims. | `Mach`/`XPC` bypasses `SBPL`. | Zero; explicit capability badge. | Escalate strict jobs to `Tier 1`. |
| **Intel Mac User** | Keep baseline subprocess isolation. | No `apple/containerization` VM. | Zero; automatic `srx doctor` probe. | Fail-closed `SBPL` fallback. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue binary invoked instead of `sandbox-exec`. | Hardcode `/usr/bin/sandbox-exec`. | Absolute path check in `srxd`. |
| **Tampering** | Child writes `~/.ssh` or `.git/hooks`. | `(allow file-write* (subpath ...))`. | Deny sensitive home dirs explicitly. |
| **Repudiation** | Disputed `Tier 2` vs `Tier 1` enforcement. | Badge logged per job. | Record tier + profile in `srx-audit.db`. |
| **Information Disclosure** | `nsurlsessiond` relays data past `SBPL`. | Capability badge + egress proxy. | Use `Tier 1` VM for strict `Airgap-Local`. |
| **Denial of Service** | Child fork-bombs or eats disk/RAM. | OS resource limits. | Broker rlimit + wall-clock caps. |
| **Elevation of Privilege** | Future OS removes `sandbox-exec` silently. | `srx doctor` probe on upgrade. | Fail closed; never run unconfined. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`Mach`/`XPC` indirect egress leak** | High | High | Data leaves `Tier 2` jail | Badge / audit | Route strict jobs to `Tier 1` microVM. |
| **Apple removes `sandbox-exec` in update** | Critical | Medium | Lost `macOS` `Tier 2` backend | `srx doctor` probe | Fail closed; alert & require `Tier 1`. |
| **Inherited env vars leak API keys** | Critical | High | Credential exposure | Env scrub test | Clear env + use host egress proxy. |
| **`UDS` inheritance hijacks `srxd`** | Critical | Low | Control-plane compromise | FD audit | Close-on-exec / block `UDS` inheritance. |
| **False `Airgap-Local` compliance claim** | High | Medium | Audit failure | Policy check | Always badge `Seatbelt` `Tier 2`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS/iOS developers, security engineers, and CLI coding-agent builders (`Claude Code`, `Codex`) needing sub-millisecond subprocess confinement for native `xcodebuild`, `codesign`, and `Metal` runs. |
| **Positioning & Messaging** | Apple officially deprecates `/usr/bin/sandbox-exec` and `sandbox_init` in favor of entitled App Sandbox for GUI apps, leaving `Seatbelt` `SBPL` as an undocumented-future host CLI mechanism. |
| **Distribution & Acquisition Channels** | Ships pre-installed inside `macOS` (`XNU` TrustedBSD `MAC` framework) with zero external installer; usage telemetry and deprecation timelines remain `Undisclosed` by Apple. |
| **Pricing, Packaging & Monetization** | Included at `$0` as a `Proprietary` `macOS` OS facility tied to Apple hardware; standalone licensing does not exist (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Agent daemon generates a `(deny default)` `SBPL` profile (`file-write*`, `network-outbound`) and wraps native `cargo` or `xcodebuild` commands in `<1 ms`. |
| **Ecosystem, Partnerships & Moats** | Remains the sole native host-binary sandbox on `Intel` Macs and for `Xcode`/`Metal` toolchains that cannot execute inside `apple/containerization` `Linux` VMs. |
| **Retention, Expansion & Risks** | Indirect `Mach`/`XPC` egress (`nsurlsessiond`, `LaunchServices`) breaks standalone `Airgap-Local` claims, inherited env vars leak keys, and Apple can remove `sandbox-exec` on any OS bump (`Undisclosed`). |

### Sharbh Counter-GTM Playbook

* Position `macOS Seatbelt` explicitly as a `Tier 2` `Interop` adapter inside `srx-sandbox` (`FF-SEC-001`) scoped solely to native `xcodebuild`/`codesign`/`Metal` tools and `Intel` Macs.
* Pair `SBPL` runs with pre-spawn secret scrubbing, blocked `UDS` inheritance, and host egress proxy logs in `srx-audit.db` (`ADR-0005`, `ADR-0007`). Escalate strict `Linux`-compatible `Airgap-Local` jobs to `Tier 1` `apple/containerization` microVMs (`ADR-0001`, `ADR-0006`).
* Keep external dependency risk honest and optional: never market deprecated `sandbox-exec` as full air-gap isolation, and run `srx doctor` probes on every `macOS` upgrade so removal fails closed loudly.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Near-zero startup overhead for constraining native `macOS` builds (`Xcode`, `codesign`, `Metal`) where `Linux` microVMs cannot execute.
* Remains the only widely available built-in subprocess guardrail on `Intel` Macs and older `macOS` releases.

### How Sharbh Outperforms or Uses It

* **Explicitly badged Tier 2 `Interop` (`srx-sandbox`):** Wraps `/usr/bin/sandbox-exec` behind `SandboxProvider` with a clear capability badge marking it **incapable of strict `Airgap-Local` alone** (`ADR-0001`, `ADR-0004`, `FF-SEC-001`).
* **Compensating host hardening:** Strips long-lived bearer secrets before spawn, injects credentials solely inside the host egress proxy pinned to `(scheme, host, path_prefix)`, blocks `UDS` socket inheritance, and logs enforcement in `srx-audit.db` (`ADR-0005`, `ADR-0007`).
* **Tier 1 escalation + `srx doctor` probe:** Routes `Linux`-compatible strict runs to `apple/containerization` microVMs on Apple Silicon and probes `sandbox-exec` availability on every OS upgrade (`ADR-0002`, `ADR-0003`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never claim Seatbelt enforces airgapped zero-egress privacy alone despite `Mach`/`XPC` indirect paths.
* Never inherit host API keys into `sandbox-exec` child environments.
* Never rely on a deprecated proprietary `macOS` CLI as the sole isolation gate for untrusted automation.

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
