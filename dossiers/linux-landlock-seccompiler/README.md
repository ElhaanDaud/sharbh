# Linux Landlock + seccompiler

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [landlock-lsm/linux](https://github.com/landlock-lsm/linux)
* **Access & License:** `landlock` **MIT OR Apache-2.0**; `seccompiler` **Apache-2.0 OR BSD-3-Clause**
* **Language / Stack:** **Rust** crates calling Linux LSM (Landlock) and BPF (`seccomp`) syscalls directly
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Linux Landlock + `seccompiler`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `landlock-lsm/linux` | SPDX `NOASSERTION` | release `v7.3-rc5` | stars `48` | pushed `2026-10-01` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Embeddable Rust crates wrap child CLI commands and tool invocations on Linux. |
| **TUI** | Library | Runs inside daemon-spawned PTY and worker sandboxes with sub-millisecond startup. |
| **Desktop GUI** | Library | Confines native desktop helper processes and untrusted subprocess tools on Linux. |
| **IDE** | Library | Isolates LSP servers, build scripts, and MCP stdio children under explicit path rules. |
| **Web** | None | Kernel syscall primitive only; web hosts use server-side workers or microVMs. |
| **Mobile** | None | Targets Linux desktop and server kernels (`>=5.13`), not iOS or Android app stores. |
| **Tablet** | None | No tablet runtime surface outside Linux environments. |
| **TV** | None | No TV runtime surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Landlock `CompatLevel` modes:** `BestEffort` degrades silently on older kernels, `HardRequirement` fails closed when the requested ABI is missing, and `SoftRequirement` enforces partial rules.
* **`PR_SET_NO_NEW_PRIVS` precondition:** Both Landlock (`landlock_restrict_self`) and `seccomp-bpf` (`SECCOMP_SET_MODE_FILTER`) require `no_new_privs=1` so unprivileged processes cannot escalate via setuid binaries.
* **BPF compilation target (`seccompiler-bin`):** Supports pre-compiling JSON policy specs into serialized `bincode` cBPF bytecode at build time to keep runtime parsing out of worker startups.
* **Pre-fork descriptor preparation:** `CommandExt::pre_exec` requires compiling filters and opening ruleset FDs before `fork` because the child hook allows only async-signal-safe syscalls.

---

## Core Concepts & Technical Mechanisms

The `landlock` Rust crate and `rust-vmm/seccompiler` deliver unprivileged, daemonless, near-zero-startup process confinement on Linux without root privileges, container daemons, or kernel modules.

* **Landlock ABI v1 (`Linux 5.13+`):** Introduces unprivileged filesystem access control (`AccessFs`) restricting read, write, execute, and directory traversal beneath explicit allowed paths.
* **Landlock ABI v2–v3 (`Linux 5.19–6.2`):** Adds cross-directory `Refer` link/rename constraints (`V2`) and file `Truncate` control (`V3`), closing common bypasses around mutable worktrees.
* **Landlock ABI v4 (`Linux 6.7+`):** Adds unprivileged TCP `BindTcp` and `ConnectTcp` port rules (`AccessNet`); older kernels cannot block outbound TCP sockets with Landlock alone.
* **Landlock ABI v5–v7 (`Linux 6.10+`):** Expands coverage to `IoctlDev` device filtering and IPC/abstract Unix-socket and signal scopes so confined workers cannot poke host sockets or kill sibling processes.
* **Best-effort negotiation hazard:** The `landlock` crate supports `ABI::V1` through `ABI::V10+` negotiation, but silent downgrade breaches strict `AirgapLocal` isolation when a user runs an older LTS kernel.
* **`seccompiler` JSON-to-cBPF compiler:** Converts declarative syscall allowlists and argument conditions into classic BPF (`cBPF`) programs attached via `seccomp(SECCOMP_SET_MODE_FILTER)`.
* **Firecracker lineage:** `rust-vmm/seccompiler` originated inside AWS Firecracker to isolate `vmm`, `api`, and `vcpu` threads, keeping attack surface minimal if a guest escapes.
* **Layered defense-in-depth:** Landlock restricts *which* paths, ports, and IPC scopes a process reaches, while `seccompiler` restricts *which* kernel syscalls and ioctl arguments exist at all.
* **Zero-daemon execution:** Rules apply directly to the calling thread and inherit across `fork`/`execve`, eliminating containerd socket latency and background daemon RSS.
* **Async-signal-safe trampoline:** `srx-sandbox-sys` keeps every `unsafe` `CommandExt::pre_exec` call inside one audited crate with zero heap allocations, locks, or string formatting post-fork.

```mermaid
flowchart LR
    Host["srxd / srx-agent"] --> Policy["Cedar + SandboxProvider Probe"]
    Policy --> Prep["Pre-Fork Compiler (Landlock Ruleset + cBPF)"]
    Prep --> Fork["fork() + Async-Signal-Safe pre_exec"]
    Fork --> NNP["prctl(PR_SET_NO_NEW_PRIVS)"]
    NNP --> LL["landlock_restrict_self (FS + Net + IPC)"]
    LL --> SC["seccomp(SECCOMP_SET_MODE_FILTER)"]
    SC --> Child["Confined Tool / MCP / Test Child"]
```

---

## Release Notes and Feature Evolution

* **`landlock-lsm/linux` (`v7.3-rc5`, verified `2026-12-20`, `48` stars):** Tracks upstream Linux Landlock kernel development extending filesystem, network, device `ioctl`, and IPC scoping.
* **Progressive ABI expansion:** Moved from path-only filesystem rules (`ABI::V1` on `5.13`) to TCP ports (`ABI::V4` on `6.7`) and device/IPC scopes (`ABI::V5+`).
* **Firecracker `seccompiler` stabilization:** Extracted from Firecracker into standalone `rust-vmm/seccompiler` (`Apache-2.0 OR BSD-3-Clause`) with compile-time JSON-to-BPF output and typed Rust filter builders.
* **Ecosystem adoption:** Widely layered by Rust coding agents and CLI runners (`codex`, `claude-code`, Sharbh `srx-sandbox-sys`) to replace fragile shell wrapper scripts.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `CompatLevel::HardRequirement` | `landlock` crate | Fails closed when kernel lacks requested ABI | Mandatory for strict `AirgapLocal` mode |
| `CompatLevel::BestEffort` | `landlock` crate | Silently skips unsupported rights | Forbidden for strict isolation profiles |
| `ABI::V4` TCP rules | Kernel `>=6.7` | Restricts TCP `bind` and `connect` ports | Probed by `srx doctor` capability descriptor |
| `PR_SET_NO_NEW_PRIVS` | Thread attribute | Blocks setuid privilege escalation on `execve` | Always enabled before Landlock and seccomp |
| `SeccompAction::Trap` / `KillProcess` | `seccompiler` | Kills or traps disallowed syscall attempts | Configured per worker tier in `srx-sandbox-sys` |
| `FilterPolicy` JSON/Rust | `seccompiler` | Allowlists syscall numbers and masked args | Pre-compiled before `fork` inside `srx-sandbox-sys` |

---

## Developer Workflow Analysis

1. **Startup probe:** `srx doctor` queries the running Linux kernel Landlock ABI version and `seccomp` support, populating `{target_os_arch, supports_suspend_resume, egress_enforcement, fs_mode, max_latency_class}`.
2. **Pre-fork policy compilation:** `srx-sandbox` translates `Cedar` grants into a Landlock `Ruleset` FD and a `seccompiler` cBPF bytecode buffer before spawning the child.
3. **Minimal `pre_exec` apply:** The child sets `PR_SET_NO_NEW_PRIVS`, invokes `landlock_restrict_self`, installs the cBPF filter, and calls `execve` with zero heap allocations.
4. **Fail-closed fallback:** If the kernel is `<6.7` and the profile demands `AirgapLocal`, Sharbh refuses silent downgrade and routes the run through `netns` + host egress proxy or Tier 1 `Firecracker`.

---

## Empirical Metrics and Benchmarks

* **Kernel repository snapshot:** `48` stars on `landlock-lsm/linux`, release `v7.3-rc5`, pushed `2026-10-01`, SPDX `NOASSERTION` (Linux kernel GPL-2.0 source; Rust crates are `MIT OR Apache-2.0` and `Apache-2.0 OR BSD-3-Clause`).
* **Startup overhead:** Sub-millisecond syscall application with zero background daemon RSS; exact end-to-end tool-spawn delta inside `srx-sandbox-sys` remains `Unmeasured` until Checkpoint `0E`.
* **Policy footprint:** Static cBPF filters run in O(rules) kernel instructions with zero user-space round-trips per syscall.

---

## Security Posture, CVEs, and User Pain Points

* **Shared host kernel boundary:** Protects against accidental path edits, credential reads, and dangerous syscalls, but cannot stop Linux kernel zero-days the way a KVM microVM (`Firecracker`) does.
* **CVEs and advisories:** No major NVD CVE entries specific to `rust-vmm/seccompiler` or the `landlock` Rust crate as of `2026-12-20`; track host Linux kernel CVEs for shared-kernel exposure.
* **Silent downgrade hazard (pain point):** Many tools enable `BestEffort`, giving users false confidence on older Ubuntu/Debian LTS kernels missing `ABI::V4` TCP controls.
* **Complex `unsafe pre_exec` bugs (pain point):** Allocating memory or holding mutexes inside `CommandExt::pre_exec` triggers rare post-fork deadlocks under multi-threaded Tokio runtimes.
* **Linux-only gap (pain point):** Zero macOS or Windows support forces every cross-platform ADE to maintain separate backend adapters.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero-daemon unprivileged Linux confinement; permissive Rust crate licenses (`MIT OR Apache-2.0` and `Apache-2.0 OR BSD-3-Clause`); sub-millisecond startup; fine-grained FS, TCP (`6.7+`), and syscall controls. |
| **Weaknesses** | Shared host kernel (weaker than KVM microVMs); Linux-only; `<6.7` kernels lack TCP port rules; requires audited `unsafe CommandExt::pre_exec` trampoline. |
| **Opportunities** | Landlock `ABI::V5–V7+` expands device `ioctl`, Unix socket, and signal scopes; pairing with `Cedar` and host credential-injecting egress proxies delivers tight zero-trust coding sandboxes. |
| **Threats** | Container-escape kernel CVEs eroding shared-kernel trust; misconfigured `BestEffort` mode masking policy failures; distro kernel fragmentation across LTS fleets. |

### Strategic Takeaways

* **SO:** Ship `landlock` + `seccompiler` as Sharbh's default zero-config Tier 2 Linux sandbox inside `srx-sandbox-sys`.
* **WO:** Pair with `netns` + host egress proxy on `<6.7` kernels and surface explicit `AirgapLocal` capability badges in `srx doctor`.
* **ST:** Isolate untrusted third-party or adversarial workloads in Tier 1 `Firecracker` microVMs instead of shared-kernel Tier 2.
* **WT:** Forbid `CompatLevel::BestEffort` silent downgrade and confine all `unsafe pre_exec` code to one audited crate outside `srxd`.

---

## Competitive Positioning and TCO

| Dimension | Landlock + `seccompiler` | `bubblewrap` (`bwrap`) | `Firecracker` MicroVM | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT`/`Apache-2.0`/`BSD-3-Clause` (`$0`) | `LGPL-2.0+` CLI (`$0`) | `Apache-2.0` (`$0`) | `MIT` core + Tiered `SandboxProvider` |
| **Idle Footprint** | `0 MB` daemon RSS | `0 MB` daemon RSS | MicroVM guest RAM overhead | `<50 MB` `srxd` + Tier 2 default |
| **Offline / Air-Gap** | `ABI::V4` (`>=6.7`) or `+netns` | `--unshare-net` (AppArmor caveat) | Full KVM virtual NIC isolation | Fail-closed capability badge |
| **Extensibility** | Typed Rust + JSON cBPF | CLI mount flags | REST VMM API + guest image | `Cedar` -> `SandboxProvider` IR |
| **Governance / Risk** | Static Rust crate, shared kernel | Ubuntu 24.04+ userns restriction | KVM hardware boundary | Tier 2 default + Tier 1 escalation |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Local Agent Developer** | Confine high-frequency shell and test calls without Docker startup lag. | `docker run` overhead and stale container mounts slow loops. | Low; transparent inside `srx-sandbox`. | Sub-millisecond daemonless Tier 2 isolation on every tool call. |
| **Linux Security Engineer** | Verify exact syscall and path allowlists in CI and developer laptops. | `BestEffort` downgrades and sprawling shell wrappers obscure risk. | Moderate; rewriting custom seccomp JSON profiles. | Z3-analyzable `Cedar` policies compiled into audited cBPF + Landlock. |
| **Multi-Tenant Platform Lead** | Separate routine local commands from untrusted kernel-risk workloads. | One-size-fits-all sandbox either hurts speed or leaves gaps. | Low inside unified `SandboxProvider` trait. | Explicit Tier 2 (`Landlock`/`seccompiler`) to Tier 1 (`Firecracker`) routing. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Confined tool impersonates host daemon over abstract Unix socket. | Landlock IPC scopes (`ABI::V6+`) and socket path allowlists. | Older kernels (`<6.12`) require `netns`/mount isolation. |
| **Tampering** | Compromised test script edits `.git/hooks` or `.srx/config.yaml`. | Read-only Landlock rules omit config and hook write rights. | Workspace files intentionally writable still need Git diff review. |
| **Repudiation** | Child process invokes blocked syscall without forensic trail. | `seccomp` trap/log actions plus `srx-audit.db` receipts. | Default `KillProcess` emits minimal context without ring logging. |
| **Information Disclosure** | Tool reads `~/.ssh`, `/proc/self/environ`, or host API keys. | Landlock omits secret paths; host proxy keeps keys out of child env. | Same-UID host kernel bugs remain outside Tier 2 scope. |
| **Denial of Service** | Fork bomb or tight syscall loop starves host CPU/PIDs. | Pair with cgroup v2 `pids.max` / `memory.max` limits. | Landlock and seccomp alone do not meter CPU or RAM quotas. |
| **Elevation of Privilege** | Child invokes `setuid` binary or unpatched kernel exploit syscall. | `PR_SET_NO_NEW_PRIVS` + strict cBPF syscall allowlist. | Shared-kernel zero-days require Tier 1 `Firecracker` KVM boundary. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Silent `BestEffort` downgrade on `<6.7` kernel** | Critical | Medium | Outbound exfiltration despite `AirgapLocal` UI | `srx doctor` ABI probe | Fail closed; enforce `netns` + proxy or Tier 1 microVM. |
| **Heap allocation inside `pre_exec` hook** | High | Low | Child process hang / deadlock after `fork` | Stress tests under Tokio multithread | Pre-compile rulesets and cBPF buffers before `fork`. |
| **Missing `PR_SET_NO_NEW_PRIVS`** | High | Low | Filter installation returns `EACCES` | Startup error check | Always set `no_new_privs` unconditionally before apply. |
| **Overly narrow cBPF blocks legit glibc/Rust syscall** | Medium | Medium | False-positive `SIGSYS` crashes on tool runs | `seccomp` log / audit receipt | Update typed profile matrix tested on glibc and musl. |
| **Unpatched host kernel CVE bypass** | Critical | Low | Full host compromise from untrusted code | CVE monitor / `srx doctor` | Escalate untrusted repos to Tier 1 `Firecracker`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux systems engineers, sandbox authors, and Rust CLI/ADE builders who need daemonless, unprivileged process confinement without root or container runtimes. |
| **Positioning & Messaging** | Delivers sub-millisecond kernel-enforced filesystem, TCP (`6.7+`), IPC (`ABI::V5+`), and syscall allowlist confinement directly inside static Rust binaries. |
| **Distribution & Acquisition Channels** | Adopted via `crates.io` (`landlock` and `rust-vmm/seccompiler`), AWS Firecracker VMM lineage, upstream `landlock-lsm/linux` (`v7.3-rc5`) kernel docs, and peer Rust coding agents (`codex`, `claude-code`). |
| **Pricing, Packaging & Monetization** | Free permissive open-source Rust crates (`landlock` `MIT OR Apache-2.0`; `seccompiler` `Apache-2.0 OR BSD-3-Clause`) atop upstream Linux kernel LSM/seccomp; commercial revenue is `Undisclosed` (none). |
| **Sales Motion & Adoption Loop** | Zero-procurement crate integration: Rust teams embed `landlock` rulesets and pre-compiled `seccompiler` cBPF filters to replace brittle `bwrap` or shell wrappers. |
| **Ecosystem, Partnerships & Moats** | Maintained within `landlock-lsm` and `rust-vmm` (Firecracker heritage) with progressive ABI expansion (`V1` through `V7+`) and zero external daemon footprint. |
| **Retention, Expansion & Risks** | Linux-only scope, silent `BestEffort` downgrade hazards on `<6.7` LTS kernels, `unsafe pre_exec` post-fork deadlock bugs, and shared-kernel CVE exposure require disciplined wrappers. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Adopt `landlock` (dual `MIT` / `Apache-2.0` crate) and `rust-vmm/seccompiler` (`Apache-2.0 OR BSD-3-Clause`) as Sharbh's `Foundation` Tier 2 Linux stack. Wrap both inside audited `srx-sandbox-sys` behind `SandboxProvider` traits (`ADR-0007`), keeping Sharbh core `MIT`.
* **Permissive hedge and supply-chain governance:** Pre-compile cBPF buffers before `fork` and forbid `CompatLevel::BestEffort` downgrades via `srx doctor` probes. Fall back to `netns` + proxy or Tier 1 `Firecracker` on `<6.7` kernels, and log denials in `srx-audit.db` with `cedar-policy`.
* **Boundary messaging:** Wrap both permissive crates rather than forking prematurely so Sharbh tracks upstream ABI updates (`V1`–`V7+`) and Firecracker fixes. Confine all `unsafe CommandExt::pre_exec` code outside `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes Linux Landlock + seccompiler Effective Today

* Unprivileged, daemonless Linux confinement with sub-millisecond startup overhead—ideal for wrapping every agent tool invocation and test command.
* Permissive Rust crates (`MIT OR Apache-2.0` and `Apache-2.0 OR BSD-3-Clause`) compile straight into static Linux binaries with zero C CLI wrappers.

### How Sharbh Outperforms or Uses It

* **Core Tier 2 Linux `Foundation` inside `srx-sandbox-sys`:** Pre-compiles `seccompiler` BPF buffers and Landlock ruleset descriptors before `fork`, keeping `unsafe CommandExt::pre_exec` minimal, async-signal-safe, and confined to one audited crate outside `srxd`.
* **Explicit ABI probing and fail-closed descriptors:** `srx doctor` and `SandboxProvider` expose `{target_os_arch, supports_suspend_resume, egress_enforcement, fs_mode, max_latency_class}`, visibly flagging kernels `<6.7` as unable to enforce strict `AirgapLocal` without `netns` + proxy or `Firecracker` (`ADR-0007`).
* **Unified confinement with `Cedar` and egress proxy:** Combines kernel enforcement with Z3-verifiable `cedar-policy` checks and keeps bearer/SSH keys out of child environments and `/proc/<pid>/environ`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Silent best-effort Landlock downgrade when a user selects `AirgapLocal` on Linux `<6.7`.
* Spreading `unsafe pre_exec` calls or raw BPF bytecode across unrelated worker crates.
* Treating shared-kernel Tier 2 confinement as equal to hardware-virtualized microVM isolation against hostile kernel-exploit payloads.

---

## Primary Sources

* [landlock-lsm/linux GitHub repository](https://github.com/landlock-lsm/linux)
* [Linux Kernel Landlock Documentation](https://docs.kernel.org/userspace-api/landlock.html)
* [Official Landlock Website and Rust Crate Guide](https://landlock.io/)
* [rust-vmm/seccompiler Crate on crates.io](https://crates.io/crates/seccompiler)

---

## Cross-References

* [Firecracker Dossier](../firecracker/README.md)
* [Bubblewrap Dossier](../bubblewrap/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
