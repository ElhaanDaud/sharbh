# NVX

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [microsoft/nvx](https://github.com/microsoft/nvx)
* **Access & License:** **MIT** for the Rust VMM wrapper and tools; Linux guest kernel stays **GPL-2.0** (externally provisioned only)
* **Language / Stack:** **Rust** wrapper over Microsoft **OpenVMM** with **Alpine**, **Ubuntu**, and **Azure Linux** guests
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`nvx`** (`microsoft/nvx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/nvx` | SPDX `MIT` | release `v0.1.0-dev.7131135067d5` | stars `920` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Executes microVM workloads such as `nvx run --guest alpine` from the host shell. |
| **TUI** | None | No interactive terminal multiplexer or dashboard exists. |
| **Desktop GUI** | None | No desktop window or control panel ships upstream. |
| **IDE** | None | No editor integration or LSP client exists. |
| **Web** | None | No browser client or `wasm32` build exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Guest image selector:** Passes `--guest alpine` (or Ubuntu / Azure Linux variants) to choose minimal Linux userlands.
* **Hypervisor devices:** Uses host `/dev/kvm`, `/dev/mshv`, or Windows Hypervisor Platform (`WHP`) without a heavy VM daemon.
* **MXC integration:** Acts as a microVM execution backend inside Microsoft's eXecution Container (`MXC`) stack.
* **External kernel path:** Relies on a host-supplied Linux guest kernel outside the `MIT` repository boundary.

---

## Core Concepts & Technical Mechanisms

NVX (`microsoft/nvx`) is an `MIT` Rust microVM wrapper (`919` stars) from Microsoft Research and Azure Research built on **OpenVMM**. It runs minimal Alpine, Ubuntu, and Azure Linux guests on Windows `WHP` and Linux `KVM`/`MSHV` as part of the `MXC` stack.

* **Hardware isolation:** Executes untrusted agent commands inside a separate microVM kernel and address space rather than sharing the host kernel.
* **OpenVMM Rust VMM:** Builds atop `OpenVMM` for memory-safe host device emulation in Rust.
* **Windows `WHP` target:** Runs hardware-isolated Linux microVMs natively through Windows Hypervisor Platform.
* **Linux `KVM` and `MSHV` targets:** Supports both `/dev/kvm` and Microsoft Hypervisor `/dev/mshv` on Linux hosts.
* **Minimal Linux guests:** Boots lightweight Alpine, Ubuntu, and Azure Linux guest images tailored to short agent tasks.
* **CLI ergonomics:** Provides straightforward commands such as `nvx run --guest alpine` for scripted execution.
* **Nanvix research lineage:** Evolved out of Microsoft Research and Azure Research work on lightweight Nanvix execution sandboxes.
* **MXC stack role:** Serves as the microVM backend inside the Microsoft eXecution Container (`MXC`) architecture.
* **External `GPL-2.0` kernel boundary:** Keeps Linux guest kernels outside the `MIT` repo; Sharbh never bundles kernel blobs.
* **No macOS hypervisor:** Omits Apple Silicon `Hypervisor.framework`, requiring an alternate sandbox tier on macOS hosts.

```mermaid
flowchart LR
    Agent["Agent / srx-sandbox"] --> CLI["nvx run --guest alpine"]
    CLI --> VMM["OpenVMM (Rust Host VMM)"]
    VMM --> HV["Linux KVM / MSHV or Windows WHP"]
    Kernel["Linux Guest Kernel (External GPL-2.0)"] -.host supplied.-> VMM
    VMM --> Guest["Alpine / Ubuntu / Azure Linux Guest"]
```

---

## Release Notes and Feature Evolution

* **`v0.1.0-dev.7131135067d5` (verified `2026-12-20`, `919` stars):** Active pre-release development snapshot pushed `2026-12-20`.
* **Research velocity:** Frequent dev snapshots reflect rapid iteration inside Microsoft Research and Azure Research.
* **Stability note:** Pre-`1.0` `-dev` versioning signals evolving CLI flags and configuration formats.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Target | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `nvx run --guest alpine` | CLI | Boots minimal Alpine Linux microVM | Optional `srx-sandbox` `Interop` call |
| `Ubuntu` / `Azure Linux` | Guest image | Alternate Linux userlands | Policy-pinned guest catalog |
| `WHP` | Windows HV | Native Windows Hypervisor Platform | Tier-two Windows microVM option |
| `/dev/kvm` / `/dev/mshv` | Linux HV | Hardware virtualization devices | Tier-two Linux microVM option |
| External kernel path | License gate | User supplies `GPL-2.0` Linux kernel | Host-only; never bundled in Sharbh |

---

## Developer Workflow Analysis

1. **Host hypervisor setup:** Operator enables `/dev/kvm`, `/dev/mshv`, or Windows `WHP` and provisions a Linux guest kernel externally.
2. **Workload launch:** Developer runs `nvx run --guest alpine` (or Ubuntu/Azure Linux) to isolate an untrusted command.
3. **Teardown:** The ephemeral guest exits after workload completion, discarding transient guest state.
4. **Sharbh upgrade:** `srx-sandbox` defaults to native OS sandboxes and invokes NVX optionally on Linux/Windows hosts per `ADR-0008`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `919` GitHub stars on `microsoft/nvx`, release `v0.1.0-dev.7131135067d5`, pushed `2026-12-20`, SPDX `MIT`.
* **MicroVM boot latency:** Verified cross-host cold-start time remains `Unmeasured`.
* **Memory overhead:** Idle `OpenVMM` host RSS per guest remains `Unmeasured`.
* **Throughput:** Guest filesystem and network I/O benchmarks remain `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Memory-safe VMM host:** `OpenVMM` reduces C-based host emulator memory-corruption risk compared with legacy VMMs.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `microsoft/nvx` `v0.1.0-dev.7131135067d5` as of `2026-12-20`.
* **No macOS support (pain point):** Developers on Apple Silicon macOS cannot run NVX directly.
* **Pre-release churn (pain point):** `-dev` tags change CLI behavior frequently, raising integration maintenance cost.
* **External kernel setup (pain point):** Users must supply and update a separate `GPL-2.0` Linux guest kernel.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Permissive `MIT` Rust wrapper (`919` stars); memory-safe `OpenVMM` backend; rare first-class Windows `WHP` plus Linux `KVM`/`MSHV` coverage; minimal Alpine/Ubuntu/Azure Linux guests. |
| **Weaknesses** | Missing macOS `Hypervisor.framework` support; pre-`1.0` `-dev` stability; requires external `GPL-2.0` guest kernel; sandbox-only scope with zero ADE UX. |
| **Opportunities** | Pairing NVX on Linux/Windows with `Microsandbox` or native `Seatbelt` on macOS behind one `srx-sandbox` trait. |
| **Threats** | Rapid `OpenVMM` or `MXC` upstream API shifts breaking `-dev` CLI compatibility. |

### Strategic Takeaways

* **SO:** Wrap NVX behind a clean `srx-sandbox` `Interop` trait for Linux and Windows tier-two microVMs (`ADR-0008`).
* **WO:** Pair NVX with host-level preflight checks so missing `/dev/kvm`, `/dev/mshv`, or guest kernels fail gracefully.
* **ST:** Enforce strict non-bundling of `GPL-2.0` Linux guest kernels across all CI and release builds.
* **WT:** Never treat pre-`1.0` `-dev` CLI flags as a hard primary runtime requirement.

---

## Competitive Positioning and TCO

| Dimension | `NVX` (`v0.1.0-dev`) | `Microsandbox` (`v0.8.7`) | `Firecracker` | Sharbh Default (`srx-sandbox`) |
| :--- | :--- | :--- | :--- | :--- |
| **License** | `MIT` (+ ext `GPL-2.0` kernel) | `Apache-2.0` (+ ext `GPL-2.0` fw) | `Apache-2.0` | `MIT` core |
| **Host Hypervisors** | `WHP`, `KVM`, `MSHV` | `KVM`, `Hypervisor.framework`, `WHP` | Linux `KVM` only | OS sandboxes + optional VMs |
| **macOS Silicon** | None | Supported | None | Native `Seatbelt` default |
| **Maturity** | Pre-`1.0` `-dev` | `v0.8.7` | Production standard | Trait-abstracted |
| **Host VMM Stack** | Pure-Rust `OpenVMM` | C `libkrun` + Rust | Pure-Rust `Firecracker` | Zero-dep OS default |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Windows Systems Engineer** | Run hardware-isolated Linux agent tasks on `WHP`. | Few pure-Rust VMM options target `WHP` natively. | Low; simple CLI invocation. | Optional `srx-sandbox` backend behind `Cedar`. |
| **Azure / Linux Operator** | Execute untrusted agent code under `/dev/mshv` or `/dev/kvm`. | `-dev` CLI churn and manual kernel updates. | Low; standard guest rootfs images. | Trait-isolated adapter inside `srx-sandbox`. |
| **Cross-OS ADE Team** | Maintain one sandbox policy across macOS, Linux, and Windows. | NVX lacks macOS Apple Silicon support. | Zero; abstracted inside `srx-sandbox`. | Unified `Cedar` policy across OS and VM tiers. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Tampered guest kernel or rootfs booted by host wrapper. | Host owns kernel path config. | Verify BLAKE3 digests before launching NVX. |
| **Tampering** | Guest attempts writes outside workspace mounts. | MicroVM address-space boundary. | Scope mounts with `srx-policy` `Cedar` rules. |
| **Repudiation** | Disputed action inside ephemeral guest run. | Host captures exit code/output. | Record command and digest inside `srx-audit.db`. |
| **Information Disclosure** | Host environment secrets copied into guest VM. | Separate VM memory space. | Inject zero raw keys; use egress proxy only. |
| **Denial of Service** | Unbounded guest RAM/CPU stalls developer host. | Hypervisor memory limits. | Enforce `srxd` TTL, RAM, and CPU lease caps. |
| **Elevation of Privilege** | Hypervisor device access misconfigured on host. | OS group checks for `/dev/kvm` or `/dev/mshv`. | Avoid running `srxd` as root; fail closed. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Hypervisor device missing or blocked** | Medium | High | NVX cannot start guest | Preflight probe | Fall back to OS sandbox (`Landlock`/`AppContainer`). |
| **Guest kernel missing on host** | Medium | High | Launch fails immediately | Path check | Print external kernel setup guide; stay fail-closed. |
| **`-dev` CLI flag renamed upstream** | Medium | High | `Interop` adapter errors | Integration test | Update isolated `srx-sandbox` adapter only. |
| **macOS developer requests NVX** | Low | Medium | Unsupported host platform | OS detection | Route macOS to `Seatbelt` or `Microsandbox`. |
| **Accidental `GPL-2.0` kernel commit** | Critical | Low | License boundary breach | CI license scanner | Keep guest kernels strictly outside git and bundles. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Windows and Linux systems engineers, Azure operators, and security leads that need hardware-isolated Linux microVMs (`KVM`, `MSHV`, `WHP`) for untrusted agent execution. |
| **Positioning & Messaging** | Frames `NVX` as a memory-safe Rust `OpenVMM` microVM wrapper inside Microsoft's `MXC` stack with Nanvix lineage, native `WHP`, and Linux `/dev/kvm` plus `/dev/mshv` parity. |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`microsoft/nvx`, `920` stars, `v0.1.0-dev.7131135067d5`), Microsoft Research and Azure Research channels, and `MXC` stack adoption. |
| **Pricing, Packaging & Monetization** | Core Rust VMM wrapper ships under `MIT` at `$0`; commercial monetization is `Undisclosed` and Linux guest kernels stay external `GPL-2.0` host dependencies. |
| **Sales Motion & Adoption Loop** | Bottom-up CLI adoption (`nvx run --guest alpine`, Ubuntu, and Azure Linux); expansion stays bounded to host CLI scripts because TUI, Desktop, IDE, Web, and Mobile UIs are absent. |
| **Ecosystem, Partnerships & Moats** | Built atop Microsoft `OpenVMM` and `MXC`; rare first-class Windows `WHP` plus `/dev/mshv` Rust hypervisor coverage forms its core technical moat. |
| **Retention, Expansion & Risks** | Rapid `OpenVMM` progress sustains interest, while pre-`1.0` `-dev` CLI churn, absent macOS `Hypervisor.framework` support, and manual `GPL-2.0` kernel setup constrain broad team adoption. |

### Sharbh Counter-GTM Playbook

* **Optional microVM bridge:** Position `nvx` as a tier-two `Interop` backend inside `srx-sandbox` on Windows `WHP` and Linux `KVM`/`MSHV`. Native OS sandboxes (`Landlock`, `Seatbelt`, `AppContainer`) stay default per `ADR-0008`.
* **Zero-lock-in path to native workflows:** Windows and Azure teams invoke `nvx` behind `srx-policy` `Cedar` rules today. macOS hosts route to `Seatbelt` or `Microsandbox` with unified `srx-audit.db` logs.
* **Clear boundary messaging:** Keep `nvx` external with user-supplied `GPL-2.0` guest kernels. Sharbh `MIT` bundles never inherit `-dev` flag breakage, macOS gaps, or kernel license exposure.

---

## How Sharbh Surpasses or Uses This

### What Makes NVX Effective Today

* Builds on memory-safe Rust `OpenVMM` from Microsoft Research and Azure Research (`919` stars).
* Provides hardware isolation across Windows `WHP`, Linux `KVM` (`/dev/kvm`), and Linux `MSHV` (`/dev/mshv`).
* Ships compact Alpine, Ubuntu, and Azure Linux guest workflows (`nvx run --guest alpine`).

### How Sharbh Outperforms or Uses It

* **Optional tier-two `Interop` backend:** `srx-sandbox` keeps native OS sandboxes default and invokes NVX optionally on Linux and Windows per `ADR-0008`.
* **Strict license boundary:** Never vendors or bundles `GPL-2.0` Linux guest kernels; users supply an approved path at runtime.
* **Unified `Cedar` policy and cross-surface UI:** `srx-policy` gates mounts and network access while CLI, TUI, Desktop, Web, Mobile, Tablet, and TV observe session state.

### Structural Weaknesses Sharbh Refuses to Inherit

* Lack of macOS Apple Silicon hypervisor coverage inside a single runtime.
* Bundled `GPL-2.0` guest kernel blobs violating Sharbh license rules.
* Sandbox-only scope missing editors, `ChangeId` diffs, worktrees, and policy audit logs.

---

## Primary Sources

* [microsoft/nvx GitHub repository](https://github.com/microsoft/nvx)
* [NVX Releases (`v0.1.0-dev.7131135067d5`)](https://github.com/microsoft/nvx/releases)
* [OpenVMM Project](https://github.com/microsoft/openvmm)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
