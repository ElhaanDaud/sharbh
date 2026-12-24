# Bubblewrap

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [containers/bubblewrap](https://github.com/containers/bubblewrap)
* **Access & License:** Open-source, **`LGPL-2.1+`** (strict out-of-process CLI invocation only; zero linking or vendoring into Sharbh's `Apache-2.0` core)
* **Language / Stack:** C CLI utility (`bwrap`) constructing Linux `mount`, `user`, `PID`, `net` (`--unshare-net`), `IPC`, and `UTS` namespaces without root daemons
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bubblewrap (`bwrap`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containers/bubblewrap` | SPDX `NOASSERTION` | release `v0.13.1` | stars `9,971` | pushed `2026-11-25` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `bwrap` C binary configured entirely via explicit namespace and mount flags. |
| **TUI** | None | Wrapper executable only; passes child TTY streams through directly. |
| **Desktop GUI** | None | Headless Linux sandbox tool (used beneath `Flatpak` desktop apps). |
| **IDE** | Indirect | Called beneath `srx-sandbox` to isolate agent shell tools and builds on Linux. |
| **Web** | None | No web interface. |
| **Mobile** | None | Linux desktop/server only. |
| **Tablet** | None | Linux desktop/server only. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Network isolation flag:** `--unshare-net` disconnects the child from host network interfaces (enables `Airgap-Local` even on Linux kernels `<6.7`).
* **Process cleanup:** `--die-with-parent` kills sandboxed child process trees automatically when the parent worker exits.
* **AppArmor profile fix (Ubuntu `24.04+`):** Targeted `/etc/apparmor.d/bwrap` granting `userns,` avoids globally disabling `kernel.apparmor_restrict_unprivileged_userns`.
* **Runtime probe:** `srx doctor` reads `/proc/sys/kernel/apparmor_restrict_unprivileged_userns` and runs a real unprivileged `userns` test before trusting `bwrap`.

---

## Core Concepts and Technical Mechanisms

Bubblewrap (`v0.13.1`, `LGPL-2.1+`) is an unprivileged, daemonless `C` CLI tool that builds isolated Linux namespaces for individual subprocesses without `Docker` or root daemons.

* **Six Linux namespaces:** Creates fresh `mount`, `user`, `PID`, `net` (`--unshare-net`), `IPC`, and `UTS` namespaces per command.
* **Privilege dropping:** Drops Linux capabilities and sets `PR_SET_NO_NEW_PRIVS` inside the child process.
* **Selective bind mounts:** Builds minimal root trees with `--ro-bind`, `--bind`, `--tmpfs`, and `--proc` flags.
* **Sub-millisecond startup:** Skips container-daemon IPC and microVM boot cost for fast per-command agent runs.
* **Air-gap network switch (`--unshare-net`):** Cuts off host networking even on older Linux kernels (`<6.7`).
* **Clean orphan teardown (`--die-with-parent`):** Terminates child trees automatically if the parent worker exits.
* **Ubuntu `24.04+` `AppArmor` barrier:** Default `kernel.apparmor_restrict_unprivileged_userns=1` blocks `bwrap` unless `/etc/apparmor.d/bwrap` grants `userns,`.
* **LSM stacking:** Pairs cleanly with native Rust `Landlock` and `seccompiler` BPF filters inside `srx-sandbox-sys`.
* **`LGPL-2.1+` boundary:** Runs strictly as an external `bwrap` binary via `Command`, never linked into Sharbh's `MIT` Cargo workspace.
* **Battle-tested lineage:** Powers `Flatpak` desktop sandboxes and multiple Linux coding-agent CLIs.

```mermaid
flowchart LR
  Worker["srx-sandbox Worker (Linux)"] --> Probe["srx doctor (AppArmor userns Probe)"]
  Probe --> Pass["OK: Out-of-Process bwrap (LGPL-2.1+)"]
  Probe --> Fail["Blocked: Fail-Closed Diagnostic / Tier 1 Firecracker"]
  Pass --> NS["--unshare-net / --ro-bind / --die-with-parent"]
  NS --> LSM["Native Rust landlock + seccompiler (srx-sandbox-sys)"]
  LSM --> Proxy["Host Egress Proxy (Zero Tokens in Child env)"]
```

---

## Release Notes and Feature Evolution

* **Unprivileged namespace standard:** Stabilized `--unshare-net`, `--ro-bind`, and `--die-with-parent` across `Flatpak` and Linux CLI sandboxes.
* **`v0.13.1` (`9,952` stars, pushed `2026-11-25`):** Mature release (`SPDX NOASSERTION`, `LGPL-2.1+`) widely shipped by Linux distros.
* **Sharbh intake status (verified `2026-12-20`):** Out-of-process Linux Tier 2 **`Interop`** binary paired with native Rust `Landlock`/`seccomp`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--unshare-net` | CLI flag | Drops child network interfaces | `AirgapLocal` Linux path |
| `--ro-bind` / `--bind` | CLI flag | Minimal scoped filesystem view | Active worktree only |
| `--die-with-parent` | CLI flag | Reaps orphan child processes | Worker lifecycle safety |
| `/etc/apparmor.d/bwrap` | Ubuntu `24.04+` | Grants `userns,` narrowly | Checked by `srx doctor` |
| `LGPL-2.1+` boundary | Legal | External CLI invocation only | Zero Cargo linkage |

---

## Developer Workflow Analysis

1. **Probe `userns` first:** `srx doctor` runs a live unprivileged `userns` test and checks `AppArmor` restrictions.
2. **Fail closed if blocked:** Ubuntu `24.04+` denials print targeted profile remediation or switch visibly to Tier 1 `Firecracker`.
3. **Construct tight root:** `srx-sandbox` spawns `bwrap` with `--ro-bind`, scoped worktree `--bind`, `--unshare-net`, and `--die-with-parent`.
4. **Stack native LSMs:** Child also applies pure-Rust `landlock` and `seccompiler` filters inside `srx-sandbox-sys`.
5. **Proxy egress outside:** API keys stay in the host credential-injecting egress proxy, never inside child env vars.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `9,952` GitHub stars, release `v0.13.1`, pushed `2026-11-25`, SPDX `NOASSERTION` (`containers/bubblewrap`, `LGPL-2.1+`).
* **Startup overhead:** Fork/exec namespace setup runs much faster than `Docker` daemon containers or `KVM` microVMs.
* **Benchmark note:** Sharbh holds no local latency comparison of `bwrap` + `Landlock` + `seccomp` against `Firecracker` microVMs on Linux CI (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Ubuntu `24.04+` `AppArmor` breakage:** Fails with `uid map: Permission denied` or `RTM_NEWADDR: Operation not permitted` under `apparmor_restrict_unprivileged_userns=1`.
* **`LGPL-2.1+` licensing boundary:** Static linking or source embedding breaks Sharbh's `Apache-2.0` core; must stay an external CLI executable.
* **Linux-only and shared kernel:** Zero macOS parity; shares the host kernel (weaker than hardware-isolated `KVM` microVMs).
* **No built-in egress proxy:** `--unshare-net` drops all traffic; selective API calls still need a host proxy.
* **Silent-fallback hazard:** Naive wrappers that ignore `bwrap` exit codes run untrusted commands unconfined on the host.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.13.1` as of `2026-12-20`; shared-kernel bugs and silent-fallback wrappers stay primary risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Mature `LGPL-2.1+` daemonless sandbox (`9,952` stars, `v0.13.1`); `--unshare-net`, `--ro-bind`, `--die-with-parent`; fork/exec speed. |
| **Weaknesses** | Ubuntu `24.04+` `AppArmor` breaks default use; `LGPL-2.1+` prevents linking; Linux-only; shared host kernel. |
| **Opportunities** | Stack external `bwrap` namespaces with pure-Rust `landlock` and `seccompiler` for fast Tier 2 Linux sandboxing (`FF-SBX-002`). |
| **Threats** | Silent unconfined fallback on `AppArmor` errors and shared-kernel escapes on untrusted hostile workloads. |

### Strategic Takeaways

* **SO:** Invoke system `bwrap` out-of-process beside `srx-sandbox-sys` (`landlock` + `seccompiler`) for fast Linux isolation (`FF-SBX-002`).
* **WO:** Pair `srx doctor` `userns` probes with explicit Tier 1 `Firecracker` escalation on Ubuntu `24.04+` blocks (`ADR-0001`, `ADR-0002`).
* **ST:** Never fall back silently to unsandboxed host execution; keep secrets in the host egress proxy (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never link or vendor `LGPL-2.1+` `C` code inside Sharbh's `MIT` Cargo workspace (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Bubblewrap` (`LGPL-2.1+` `Interop`) | `Firecracker` MicroVM | `Docker` / `Podman` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `LGPL-2.1+` distro pkg (`$0`) | `Apache-2.0` (`$0` OSS) | `Apache-2.0` / daemon | Strict `MIT` core |
| **Idle Footprint** | Zero daemon (per-cmd exec) | Per-VM kernel RAM | Heavy daemon process | `<50 MB` idle RSS |
| **Offline / Air-Gap** | `--unshare-net` offline | Full strict air-gap | Needs image cache | Local-first |
| **Isolation Boundary** | Shared-kernel namespaces | Hardware `KVM` microVM | Shared-kernel daemon | Tiered defense |
| **Sharbh Status** | External Tier 2 `Interop` | Tier 1 Linux target | Excluded from default | Fail-closed probe |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Linux Developer** | Run fast isolated shell commands. | `Docker` feels slow and heavy. | Zero; distro `bwrap` binary. | Sub-ms `bwrap` + `Landlock`. |
| **Ubuntu `24.04` User** | Fix `userns` denials cleanly. | Global sysctl weakens security. | Low; targeted profile file. | `srx doctor` probe + fix. |
| **Security Architect** | Stop silent unconfined fallback. | Wrappers ignore exit codes. | Zero; fail-closed policy. | Hard block or `Firecracker`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered `bwrap` binary in `PATH`. | System path lookup. | Verify absolute binary path/perms. |
| **Tampering** | Child writes outside worktree. | `--ro-bind` + scoped `--bind`. | Stack `Landlock` path rules. |
| **Repudiation** | Unclear if sandbox ran or skipped. | Exit status checks. | Record sandbox tier in receipt. |
| **Information Disclosure** | Child reads env API tokens. | `--unshare-net` cuts egress. | Host proxy injects secrets only. |
| **Denial of Service** | Orphaned child hogs CPU/RAM. | `--die-with-parent` flag. | Add cgroup/resource limits. |
| **Elevation of Privilege** | Shared-kernel exploit escapes. | `PR_SET_NO_NEW_PRIVS` + `seccomp`. | Use `Firecracker` for hostile runs. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Silent fallback on `AppArmor` deny** | Critical | Medium | Unconfined host command | `srx doctor` live test | Fail closed; print profile or use KVM. |
| **`LGPL-2.1+` code linked into core** | Critical | Low | `MIT` license breach | `cargo-deny` / audit | Call system `bwrap` via `Command`. |
| **Kernel escape on hostile workload** | Critical | Low | Host OS compromise | Threat tiering | Escalate untrusted code to `Firecracker`. |
| **Missing `--ro-bind` system lib** | Low | High | Child dynamic link fail | Non-zero exit log | Maintain tested minimal bind set. |
| **No macOS support on mixed team** | Low | High | Platform divergence | OS check | Use `Seatbelt` / `apple/container` on Mac. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux systems engineers, container/desktop maintainers (`Flatpak`), and security-conscious CLI agent builders needing unprivileged, daemonless namespace isolation at fork/exec speed. |
| **Positioning & Messaging** | Battle-tested `LGPL-2.1+` daemonless `C` utility (`bwrap`) constructing six isolated Linux namespaces (`mount`, `user`, `PID`, `net`, `IPC`, `UTS`) without root daemons or `Docker` overhead. |
| **Distribution & Acquisition Channels** | Upstream `containers/bubblewrap` (`9,971` stars, `v0.13.1`), standard Linux distribution package repositories (`apt`, `dnf`, `pacman`), and `Flatpak` core runtime bundling. |
| **Pricing, Packaging & Monetization** | Completely free `LGPL-2.1+` open-source system package (`$0`; GitHub API reports `NOASSERTION`) with zero commercial SaaS or enterprise licensing tiers. |
| **Sales Motion & Adoption Loop** | Distro adoption and `Flatpak` standardization drive developers to invoke system `bwrap` directly from CLI sandboxes using `--unshare-net`, `--ro-bind`, and `--die-with-parent`. |
| **Ecosystem, Partnerships & Moats** | Ubiquitous Linux distro availability, zero-daemon sub-millisecond startup, and clean composability with `PR_SET_NO_NEW_PRIVS`, `Landlock`, and `seccomp` filters. |
| **Retention, Expansion & Risks** | Ubuntu `24.04+` `AppArmor` `userns` blocks trigger `Permission denied`, and `LGPL-2.1+` forbids `MIT` linking. Linux-only scope misses macOS, and shared-kernel escapes threaten hostile workloads. |

### Sharbh Counter-GTM Playbook

* Invoke system `bwrap` strictly as an out-of-process Tier 2 Linux `Interop` binary via `Command`. Stack native Rust `landlock` and `seccompiler` inside `srx-sandbox-sys` (`ADR-0001`, `ADR-0006`, `FF-SBX-002`).
* Eliminate silent-fallback and `AppArmor` friction via `srx doctor` `userns` probes and `/etc/apparmor.d/bwrap` guidance. Isolate secrets in the host egress proxy and escalate to `Firecracker` or macOS `Seatbelt` (`ADR-0002`, `ADR-0004`, `ADR-0007`).
* Enforce clean license and security boundaries via `cargo-deny`: zero `LGPL-2.1+` `C` code enters Sharbh's `MIT` Cargo workspace. Keep `bwrap` optional when policies require hardware isolation (`ADR-0005`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Daemonless, battle-tested Linux namespace builder supporting `--unshare-net`, minimal `--ro-bind` roots, and `--die-with-parent` cleanup at fork/exec speed.
* Standard primitive across `Flatpak` and Linux developer sandboxes.

### How Sharbh Outperforms or Uses It

* **Out-of-process `Interop` only:** Calls system `bwrap` strictly via `Command` arguments with zero `LGPL-2.1+` code linked or vendored into Sharbh's `MIT` workspace (`ADR-0001`, `ADR-0006`, `FF-SBX-002`).
* **Defense-in-depth LSM stacking:** Pairs `bwrap` mount/PID/net namespaces with native Rust `landlock` and `seccompiler` inside `srx-sandbox-sys` (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Fail-closed `userns` probing:** Detects Ubuntu `24.04+` `AppArmor` blocks in `srx doctor` and emits profile instructions or switches to Tier 1 `Firecracker`, never running unsandboxed silently (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `LGPL-2.1+` `C` code linked inside Sharbh's `MIT` Cargo workspace.
* No blind assumption that unprivileged `userns` works on Ubuntu `24.04+` without runtime probing.
* No silent fallback to unconfined host execution on `AppArmor` denial.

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
