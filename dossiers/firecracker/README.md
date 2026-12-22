# Firecracker (`firecracker-microvm/firecracker`)

* **Category:** Section 6. Sandboxing, MicroVMs, Policy & Security
* **Source / Distribution:** [firecracker-microvm/firecracker](https://github.com/firecracker-microvm/firecracker) | [firecracker-microvm.github.io](https://firecracker-microvm.github.io)
* **Access & License:** Open-source, **Apache-2.0** (Linux Foundation / AWS)
* **Language / Stack:** **Rust** VMM + Linux **KVM** (`/dev/kvm`) + `jailer` (`chroot`/namespaces/`cgroups`) + `seccomp-bpf` + REST API over `UDS`
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `firecracker-microvm/firecracker` | SPDX `Apache-2.0` | release `v1.19.0` | stars `38,641` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `firecracker` VMM binary and `jailer` isolation launcher (`--api-sock`, `--seccomp-level`, `--config-file`). |
| **TUI** | None | Headless microVM monitor; controlled by host orchestrators. |
| **Desktop GUI** | None | No desktop UI; Linux server/host runtime only. |
| **IDE** | None | Execution sandbox substrate only. |
| **Web** | None | No browser UI; REST API binds strictly to local Unix domain sockets. |
| **Mobile** | None | Requires Linux KVM (`/dev/kvm`); unsupported on iOS/Android phones. |
| **Tablet** | None | Unsupported on iPadOS/Android tablets. |
| **TV** | None | Unsupported. |

### Hidden Flags, Environment Variables, and Wrappers

* **Minimalist device flags:** Exposes MMIO transport by default and optional `virtio-pci` (note `CVE-2026-5747` impact scope on `virtio-pci`).
* **Snapshot/restore endpoints:** REST API supports VM pausing, full memory/device snapshot export, and rapid clone restoration.
* **Host wrappers:** Powers AWS Lambda, AWS Fargate, Fly.io Machines, E2B, `microsandbox`, and containerd/Kata integrations.

---

## Core Concepts and Technical Mechanisms

* **Minimal Rust VMM (zero legacy devices):** Strips BIOS/UEFI, arbitrary PCI buses, USB, audio, and graphics emulated by QEMU. Exposes only five `virtio` devices: `virtio-net`, `virtio-block`, `virtio-vsock`, `virtio-balloon`, and `virtio-rng`.
* **Hardware virtualization via `/dev/kvm`:** Runs untrusted guest kernels and agent code inside full hardware-virtualized VT-x / AMD-V / ARMv8 boundaries with memory-safe Rust VMM emulation.
* **Companion `jailer` defense-in-depth:** Before boot, spawns the VMM inside `chroot`, isolated PID/net/mount/IPC namespaces, dropped UID/GID, and strict `cgroups` CPU/memory/I/O quotas.
* **`seccomp-bpf` syscall allowlist:** Installs strict thread-specific BPF filters immediately after initialization so any unexpected VMM syscall triggers immediate termination.
* **REST control plane over `UDS`:** Configures vCPUs, guest memory, rootfs block drives, `tap`/`vsock` networking, and `InstanceStart` over a local Unix domain socket.
* **Snapshot cloning:** Captures guest memory and device state to disk for sub-second ephemeral sandbox forks across parallel workers.
* **Five minimalist `virtio-mmio` devices:** Limits default device surface to `virtio-net`, `virtio-block`, `virtio-vsock`, `virtio-balloon`, and `virtio-rng` with no BIOS, USB, or GPU emulation.
* **Sub-125 ms boot and `<5 MiB` RSS:** Reaches guest `/sbin/init` under `125 ms` (often `<50 ms` on tuned Linux KVM hosts) with `<5 MiB` VMM overhead per microVM.
* **Opt-in `virtio-pci` risk boundary:** Disclosed `CVE-2026-5747` (High OOB write) affected `virtio-pci` in `1.13.0–1.14.3` and `1.15.0` while default `virtio-mmio` remained unaffected.
* **Jailer directory hardening (`CVE-2026-1386`):** Patched symlink overwrites inside pre-created `jailer` directories in `v1.13.2` / `v1.14.1+`, requiring private non-writable root directories.

```mermaid
flowchart LR
    Orch["srx-sandbox Supervisor"] --> Uds["REST API (UDS)"]
    Uds --> Jail["jailer (chroot + ns + cgroups + uid drop)"]
    Jail --> Vmm["Firecracker VMM (Rust + seccomp-bpf)"]
    Vmm --> Kvm["Linux /dev/kvm"]
    Kvm --> Guest["Disposable Guest Kernel (virtio-vsock/blk/net)"]
```

---

## Release Notes and Feature Evolution

* **`v1.13.2` / `v1.14.1+` jailer fix:** Patched `CVE-2026-1386` (Medium) blocking symlink overwrites inside pre-created jailer directories.
* **`v1.14.4` / `v1.15.1+` `virtio-pci` fix:** Patched `CVE-2026-5747` (High OOB write discovered with Anthropic security research); default MMIO transport stayed unaffected.
* **`v1.19.0` (`pushed 2026-12-18`, `38,623` stars, `Apache-2.0`):** Preserves the `<125 ms` cold-boot target and `<5 MiB` VMM RSS overhead on Linux `/dev/kvm` hosts.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / API / Wrapper | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **VMM binary flags** | `firecracker --api-sock`, `--seccomp-level`, `--config-file` | Strict thread-specific `seccomp-bpf` allowlist | Invoked out-of-process by `srx-sandbox` |
| **Jailer wrapper** | `jailer` (`chroot`, namespaces, UID/GID drop, `cgroups`) | Isolates VMM process before boot | Private root dir, non-root owner |
| **REST UDS endpoints** | vCPU/RAM, block drives, `tap`/`vsock`, `InstanceStart`, pause, snapshot | Binds strictly to local Unix domain socket | `Tier1MicroVm` supervisor protocol |
| **Device surface** | 5 default `virtio-mmio` devices (`net`, `block`, `vsock`, `balloon`, `rng`) | Opt-in `virtio-pci` increases attack surface | Defaults to `virtio-mmio` only |
| **Host prerequisite** | Linux `/dev/kvm`, version floor `>= 1.15.1` (`1.19.0+`) | Unavailable natively on macOS/Windows | Falls back to `Tier2OsSandbox` |

---

## Developer Workflow Analysis

1. **Jailer setup:** Supervisor creates a private non-writable directory, launches `jailer` with dropped UID/GID, namespaces, and `cgroups`, and opens the local UDS REST socket.
2. **MicroVM configuration:** Supervisor attaches minimal kernel, rootfs block drive, and `virtio-vsock` device using default MMIO transport rather than `virtio-pci`.
3. **Fast boot or snapshot clone:** Supervisor sends `InstanceStart` (booting in `<125 ms`) or restores a saved memory/device snapshot for sub-second worker clones.
4. **Proxied agent execution and teardown:** Untrusted guest requests cross `virtio-vsock` into the host `Cedar` egress proxy (zero bearer tokens inside the guest), then the microVM terminates cleanly.

---

## Empirical Metrics and Benchmarks

* **Cold boot time:** Meets its `<125 ms` design target from `InstanceStart` API call to guest `/sbin/init` (frequently `<50 ms` on tuned hosts).
* **Memory RSS overhead:** `<5 MiB` VMM overhead per microVM for a reference configuration, enabling thousands of microVMs per host.
* **Adoption:** `38,623` GitHub stars (`firecracker-microvm/firecracker`, `v1.19.0`, pushed `2026-12-18`).
* **Mac/Windows availability:** `0` native KVM support on macOS or Windows without Linux VMs/WSL2 nested virtualization.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Gold-standard `Tier1MicroVm` hardware boundary on bare-metal/nested-virt Linux hosts. Combines KVM hardware isolation, minimal Rust VMM, `jailer`, and `seccomp-bpf`.
* **Disclosed CVEs (2026):**
  * **`CVE-2026-5747` (High, `virtio-pci` OOB write):** Disclosed in versions `1.13.0–1.14.3` and `1.15.0` (discovered with Anthropic security research). Privileged guest root modifying `virtio` queue registers post-activation triggered an out-of-bounds write crashing the VMM or risking host code execution. Patched in `1.14.4` / `1.15.1+` (legacy MMIO transport unaffected).
  * **`CVE-2026-1386` (Medium, jailer symlink):** Local host users with write access to pre-created jailer directories could overwrite host files via symlinks if `jailer` ran as root. Patched in `v1.13.2` / `v1.14.1+`.
* **Linux-only KVM requirement (pain point):** Cannot run natively on macOS developer laptops or standard Windows desktops without Apple Virtualization Framework / WSL2 adapters.
* **Snapshot memory-discard edge cases (pain point):** Complex shared-memory transitions during snapshot restore require strict patching and guest-kernel coordination.
* **External guest image plumbing (pain point):** Teams must build, patch, and distribute minimal Linux kernels and rootfs images separately from their Rust Cargo binary.

---

## Architectural Trade-offs and Limitations

* **Strict Linux `/dev/kvm` dependency:** Leaves macOS and Windows desktop hosts needing separate platform backends (`Apple Virtualization` / `WHP` / `Tier2OsSandbox`).
* **Opt-in `virtio-pci` risk lesson:** Expanding device surface beyond minimal MMIO increases attack surface (`CVE-2026-5747`).
* **Guest rootfs operations overhead:** Managing kernels, initramfs, `tap` networking, and overlay block devices adds operational complexity for solo developers.
* **No policy engine:** Enforces *isolation* only — requires an external policy layer (`Cedar`) and egress proxy to govern *what* code/network calls an agent may perform.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Gold-standard `Tier1MicroVm` boundary: Linux KVM + Rust VMM + `jailer` + strict `seccomp-bpf` allowlists. | Strict Linux `/dev/kvm` dependency leaves macOS and Windows needing separate platform backends. |
| `<125 ms` cold boot (often `<50 ms` tuned) and `<5 MiB` VMM overhead per microVM (`v1.19.0`, `38,623` stars). | Guest kernels, initramfs, `tap` networking, and rootfs images add operational maintenance overhead. |
| Minimal five-device `virtio-mmio` surface avoids BIOS, UEFI, USB, audio, and GPU emulation bloat. | Enforces isolation only — requires external `Cedar` policy engine and egress proxy to govern agent actions. |
| `Apache-2.0` Linux Foundation / AWS backing powering Lambda, Fargate, Fly.io, E2B, and Kata. | 2026 CVEs (`CVE-2026-5747` `virtio-pci`, `CVE-2026-1386` `jailer` symlink) prove patching discipline matters. |

| Opportunities | Threats |
| :--- | :--- |
| Run Firecracker out-of-process as Sharbh's optional Linux `Tier1MicroVm` `Interop` backend (`>= 1.15.1`). | Enabling opt-in `virtio-pci` expands guest-to-host attack surface (`CVE-2026-5747`). |
| Proxy all guest requests over `virtio-vsock` through `AgentPolicyGate` so zero bearer tokens enter guests. | Shared-memory transitions during snapshot restore require strict guest-kernel patch coordination. |
| Unify with `Tier2OsSandbox` (`Landlock`/`Seatbelt`/Job Objects) so macOS/Windows stay zero-config isolated. | Non-KVM developer laptops cannot use Firecracker directly without nested virtualization or cloud hosts. |
| Spawn sub-second disposable microVMs per untrusted repo setup hook or blind `srx-oracle` check. | Unpatched local `jailer` directories writable by untrusted users expose symlink overwrite risk. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Invoke `firecracker` (`>= 1.15.1`, `1.19.0+`) out-of-process inside `srx-sandbox` on Linux KVM with `virtio-mmio` default.
* **WO (Weaknesses + Opportunities):** Keep `srxd --no-default-features` free of VMM code and ship `Tier2OsSandbox` fallbacks on macOS, Windows, and non-KVM Linux.
* **ST (Strengths + Threats):** Pair KVM hardware walls with `Cedar` + host `virtio-vsock` egress proxies so compromised guests hold zero credentials.
* **WT (Weaknesses + Threats):** Never enable opt-in `virtio-pci` unnecessarily or run `jailer` over shared writable directories (`CVE-2026-1386`).

## Competitive Positioning and TCO

| Dimension | Firecracker (`v1.19.0`) | Direct Rivals (`linux-landlock` / `microsandbox`) | Sharbh (`srx-sandbox` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` open-source VMM; kernel/rootfs maintenance borne by operator. | `Landlock`: zero-cost Linux kernel primitive. `microsandbox`: wrapper runtime. | `MIT` pure-Rust `srx-sandbox` invoking `firecracker` optionally on Linux KVM. |
| **Idle Footprint** | `<5 MiB` VMM RSS overhead per microVM; `<125 ms` cold boot target. | `Landlock`: zero VM overhead (shared kernel). | `<50 MB` idle `srxd` with lazy out-of-process `Tier1MicroVm` or `Tier2OsSandbox`. |
| **Offline / Air-Gap** | 100% offline local KVM runtime (once guest kernel/rootfs cached). | 100% offline native OS primitives. | Full air-gapped microVM + OS sandbox ladder with zero cloud calls. |
| **Extensibility** | `UDS` REST API, `jailer` flags, snapshots, `virtio-vsock`, `seccomp-bpf`. | `Landlock`: path/net ABI rules. | Unified `srx-sandbox` trait across `Tier1MicroVm` + 3-OS `Tier2OsSandbox`. |
| **Governance / License** | `Apache-2.0` (`firecracker-microvm/firecracker`, `38,623` stars). | Kernel/OSS sandboxes under permissive terms. | `MIT` core repository keeping VMM strictly out-of-process `Interop`. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Linux CI / Fleet Operator** | Isolate thousands of untrusted agent tasks with hardware virtualization and `<125 ms` cold boot. | Must maintain guest kernels, rootfs images, `tap` networking, and `CVE-2026-5747` version floors. | Low: standard Linux KVM + `UDS` REST API with zero proprietary lock-in. | `srx-sandbox` wraps `firecracker` (`>= 1.15.1`), `virtio-mmio`, and `Cedar` `vsock` proxy. |
| **Cross-OS Developer Team** | Give macOS, Windows, and Linux engineers uniform zero-config isolation around coding agents. | Firecracker provides `0` native KVM support on macOS or Windows desktops. | Low: unified sandbox policy schema decouples rules from runtime backend. | Automatic 3-OS fallback ladder (`Tier1MicroVm` on KVM, `Tier2OsSandbox` elsewhere). |
| **Security / AppSec Lead** | Run untrusted repo hooks and `srx-oracle` evaluations with zero host-token exposure. | Firecracker isolates compute only — does not decide *which* egress hosts are allowed. | Low: guest `virtio-vsock` routes cleanly through host `AgentPolicyGate`. | Combine KVM hardware boundary with `Cedar` policy + zero-token guest env. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Firecracker | Current Mitigation (`v1.19.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local process connects to VMM `--api-sock` or spoofs guest identity. | `UDS` socket inside private `jailer` directory with dropped UID/GID. | Per-lease private socket directory (`0700`) owned exclusively by `srx-sandbox`. |
| **Tampering** | Privileged guest exploits `virtio-pci` OOB write (`CVE-2026-5747`) or `jailer` symlink (`CVE-2026-1386`). | Patched in `1.14.4`/`1.15.1+` and `v1.13.2`/`v1.14.1+`; MMIO unaffected. | Enforce `>= 1.15.1` version check, default `virtio-mmio`, and private non-writable dirs. |
| **Repudiation** | Ephemeral microVM destroys logs after malicious task runs and exits. | Host supervisor owns console/block outputs; VMM keeps no audit chain. | Stream guest spans over `virtio-vsock` into host hash-chained `srx-audit` WAL. |
| **Information Disclosure** | Guest kernel reads mounted secrets or snapshot memory leaks across tenants. | Hardware KVM memory isolation and ephemeral rootfs teardown. | Never inject bearer tokens into guest env; wipe disposable overlays after lease end. |
| **Denial of Service** | Guest fork bomb or memory spike exhausts host CPU/RAM across concurrent VMs. | Strict `jailer` `cgroups` CPU, memory, and I/O quotas per VMM process. | `ResourceLeaseBroker` caps active microVMs, vCPUs, RAM, and wall-clock timeouts. |
| **Elevation of Privilege** | VMM escape hits host kernel outside expected syscalls. | `chroot`, PID/net/mount/IPC namespaces, dropped UID/GID, and `seccomp-bpf`. | Keep `jailer` + strict `--seccomp-level` active and drop root immediately before boot. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unpatched `virtio-pci` OOB write (`CVE-2026-5747`)** | Critical | Low | Host VMM crash or potential escape from malicious guest root. | Version check `< 1.15.1` or `virtio-pci` config audit. | Refuse `virtio-pci` by default; enforce `virtio-mmio` and `>= 1.15.1` (`1.19.0+`). |
| **`jailer` symlink overwrite (`CVE-2026-1386`)** | High | Low | Local user overwrites host files when `jailer` runs as root. | Directory permission/ownership check on jail root. | Create private `0700` dirs per lease and patch to `v1.14.1+` / `v1.19.0+`. |
| **Host lacks `/dev/kvm` (macOS/Windows/VM)** | Medium | High | `Tier1MicroVm` cannot launch on developer workstation. | `/dev/kvm` availability probe during `srx doctor`. | Fall back transparently to `Tier2OsSandbox` (`Seatbelt`/`Landlock`/Job Objects). |
| **Snapshot restore memory-discard mismatch** | High | Low | Cross-worker state corruption or kernel panic on clone boot. | Guest boot error or failed integrity hash check. | Disable shared snapshots when kernel mismatches; fall back to `<125 ms` cold boot. |
| **Outdated guest kernel/rootfs ships unpatched bug** | High | Medium | Vulnerable guest userspace exposed to prompt-injected tool. | Rootfs manifest CVE scan and image digest pin check. | Rebuild minimal guest images on scheduled cadence with pinned SHA-256 digests. |
| **Host egress credentials copied into guest disk** | Critical | Medium | Prompt-injected guest reads and exfiltrates API keys. | Env/overlay pre-boot secret scan failure. | Route all network calls over `virtio-vsock` through host `ByoProxyInjected`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux cloud platform engineers, CI fleet operators, and security teams that isolate multi-tenant serverless functions, containers, or untrusted AI agent runs on `/dev/kvm` hosts. |
| **Positioning & Messaging** | Minimalist Rust VMM with Linux KVM, `jailer`, `seccomp-bpf`, and five `virtio-mmio` devices. Targets `<125 ms` cold boot and `<5 MiB` VMM RSS per microVM. |
| **Distribution & Acquisition Channels** | GitHub repo (`firecracker-microvm/firecracker`, `38,641` stars, `v1.19.0`), `firecracker-microvm.github.io`, Linux Foundation/AWS stewardship, and embedding inside Lambda, Fargate, Fly.io, E2B, and Kata. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` open-source VMM at zero license fee. Operators fund bare-metal or nested-virt Linux KVM infrastructure and guest rootfs upkeep (`Undisclosed` commercial wrapper margins). |
| **Sales Motion & Adoption Loop** | Infrastructure teams adopt `firecracker` and `jailer` through its local UDS REST API and snapshot cloning. Broad production proof inside AWS drives bottom-up trust. |
| **Ecosystem, Partnerships & Moats** | Linux Foundation/AWS backing, battle-tested serverless multi-tenancy, minimalist device attack surface, and widespread adoption across sandbox startups (`E2B`, `microsandbox`) and containerd/Kata. |
| **Retention, Expansion & Risks** | Deep rootfs, kernel, and `tap` networking integration locks in Linux fleets. Risks include `0` native macOS/Windows KVM support, `CVE-2026-5747` (`virtio-pci`), `CVE-2026-1386` (`jailer`), and rootfs ops toil. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `firecracker` (`>= 1.15.1`, `1.19.0+`) as Sharbh's optional Linux `/dev/kvm` `Tier1MicroVm` `Interop` backend inside `srx-sandbox` (`ADR-0003`, `FF-021`).
* **Zero-lock-in land-and-expand path:** Run `firecracker` out of process with `virtio-mmio` defaults while `AgentPolicyGate` and `Cedar` govern `virtio-vsock` egress. Pair it with `Tier2OsSandbox` (`Landlock`, `Seatbelt`, Job Objects) for seamless laptop-to-CI policy portability.
* **Boundary messaging:** Keep `srxd --no-default-features` free of VMM linkage so Firecracker stays strictly optional for Linux KVM hosts. Core Sharbh stays `MIT` and zero-config on macOS and Windows.

---

## How Sharbh Surpasses or Uses This

### What Makes Firecracker Effective Today

* Sub-125 ms boot and `<5 MiB` VMM RSS overhead set the benchmark for disposable multi-tenant compute isolation.
* Minimalist Rust VMM + `jailer` + `seccomp-bpf` provides the strongest practical open-source Linux microVM boundary.

### How Sharbh Outperforms or Uses It

* **Optional `Tier1MicroVm` `Interop` backend (`srx-sandbox`):** Invoked out of process strictly on Linux hosts with `/dev/kvm` — never linked into `srxd --no-default-features` (`ADR-0003`, `FF-021`). Defaults to `virtio-mmio` over `virtio-pci` and enforces `>= 1.15.1` (`1.19.0+`) version checks.
* **3-OS unified fallback ladder:** Pairs Firecracker (`Tier1MicroVm` on Linux KVM) with `Tier2OsSandbox` (`Landlock` + `seccompiler` / `bwrap` on Linux, `Seatbelt` on macOS, Job Objects/`AppContainer` on Windows) so developers always get zero-config isolation.
* **Adds `Cedar` + host egress proxy:** Governs every guest request across `virtio-vsock` through `AgentPolicyGate` so bearer tokens never enter the guest VM. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking heavy VMM code into the core `<50 MB` `srxd` daemon.
* Enabling opt-in `virtio-pci` unnecessarily when MMIO satisfies `vsock`/block/net needs.
* Running unpatched `jailer` directories writable by untrusted local users (`CVE-2026-1386`).

---

## Primary Sources

* [Firecracker GitHub Repository](https://github.com/firecracker-microvm/firecracker)
* [Firecracker Official Documentation](https://firecracker-microvm.github.io)
* [Firecracker Security Advisories](https://github.com/firecracker-microvm/firecracker/security/advisories)
* [NVD — CVE-2026-5747](https://nvd.nist.gov/vuln/detail/CVE-2026-5747)

---

## Cross-References

* [Linux Landlock and Seccompiler Dossier](../linux-landlock-seccompiler/README.md)
* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [Cedar Policy Dossier](../cedar-policy/README.md)
* [Microsandbox Dossier](../microsandbox/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
