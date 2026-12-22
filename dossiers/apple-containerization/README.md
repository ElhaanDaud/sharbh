# Apple Containerization

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [apple/containerization](https://github.com/apple/containerization)
* **Access & License:** Open-source, **Apache-2.0** (`apple/containerization` and companion `apple/container` CLI)
* **Language / Stack:** **Swift** framework over macOS `Virtualization.framework` (`VZVirtualMachine`), minimal static Linux `vminitd` (Swift/C, PID 1) speaking **gRPC over `vsock`**, `virtio-blk` (EXT4), and `virtiofs` host mounts
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apple Containerization (`apple/containerization`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apple/containerization` | SPDX `Apache-2.0` | release `0.61.0` | stars `9,067` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Companion `apple/container` CLI (`container run`, `build`, `ls`, `machine`, `-p`/`--publish`). |
| **TUI** | None | Standard CLI output and container logs; no full-screen TUI. |
| **Desktop GUI** | None | Headless Swift framework and CLI; no standalone desktop app. |
| **IDE** | Indirect | Used as an underlying OCI/sandbox backend through `SandboxProvider` CLI IPC. |
| **Web** | None | No web dashboard. |
| **Mobile** | None | macOS host only. |
| **Tablet** | None | macOS host only. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Port publishing flags:** `-p` / `--publish` exposes guest ports selectively when strict egress mode permits.
* **Host probe gate:** `srx doctor` checks both `arm64` architecture and macOS version `>=26` before it enables strict Tier 1 `Airgap-Local` mode.
* **Cache placement optimization:** Heavy Cargo `target/` or `node_modules` directories belong inside `virtio-blk` `EXT4` scratch volumes to avoid `virtiofs` metadata churn.
* **Out-of-process Swift boundary:** Invoked strictly through CLI/helper IPC with zero Swift toolchains linked inside `srxd`.

---

## Core Concepts and Technical Mechanisms

Apple's `apple/containerization` (`0.61.0`) runs OCI-compliant Linux container images with a microVM-per-container design atop macOS `Virtualization.framework`, removing shared utility VMs.

* **Hardware-isolated microVM-per-container:** Boots each container inside a dedicated `VZVirtualMachine` with its own Linux kernel rather than one shared utility VM.
* **Minimal `vminitd` PID 1:** Compiles a tiny static Swift Linux binary (through Swift's Static Linux SDK) with zero dynamic desktop libraries.
* **gRPC over `vsock` channel:** Drives process spawn, stdio streams, signals, and lifecycle events between macOS host and guest `vminitd` without network-stack hops.
* **`virtio-blk` rootfs storage:** Backs container root filesystems and scratch caches with `EXT4` `virtio-blk` images.
* **`virtiofs` project mounts:** Shares host source directories into Linux microVMs over low-latency `virtiofs`.
* **Companion `apple/container` CLI:** Adds `container run`, `build`, `ls`, `machine`, `-p`/`--publish`, and `IPv6` support for scripting.
* **Strict hardware/OS floor:** Needs Apple Silicon (`arm64`) and macOS `26+` for full networking; macOS `15` lacks parity for strict-egress isolation.
* **Linux-guest scope only:** Cannot run native macOS builds (`Xcode`, `xcodebuild`, `codesign`, `SwiftUI` previews, or `Metal` shaders) inside Linux microVMs.
* **Out-of-process Swift boundary:** Keeps Swift framework code outside pure-Rust `srxd` through CLI/helper IPC.
* **APFS `clonefile` pairing:** Pairs host copy-on-write worktrees with `virtio-blk` scratch caches for fast parallel builds.

```mermaid
flowchart LR
  Task["Untrusted Linux Agent Task (Apple Silicon macOS 26+)"] --> Probe["srx doctor (arm64 + macOS 26+ Probe)"]
  Probe --> SB["SandboxProvider Trait (Out-of-Process CLI IPC)"]
  SB --> VZ["apple/containerization (Virtualization.framework)"]
  VZ --> Init["vminitd PID 1 (gRPC over vsock)"]
  Init --> FS["virtio-blk (EXT4 Cache) + virtiofs (Worktree)"]
  Probe --> Fallback["Intel / macOS 15 / Xcode: Seatbelt or Remote Linux"]
```

---

## Release Notes and Feature Evolution

* **Open-source launch (`Apache-2.0`):** Released Swift `containerization` framework and companion `apple/container` CLI atop `Virtualization.framework`.
* **`0.61.0` (`9,065` stars, pushed `2026-12-20`):** Active release with static `vminitd`, `gRPC` over `vsock`, `virtio-blk` `EXT4`, `virtiofs`, and `IPv6` / `-p` port publishing.
* **Sharbh intake status (verified `2026-12-20`):** Opt-in Tier 1 macOS Linux-guest **`Interop`** backend gated by `srx doctor`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `arm64` + macOS `>=26` | Host probe | Required for strict egress parity | Checked by `srx doctor` |
| `-p` / `--publish` | CLI flag | Selective guest port publishing | Blocked in `AirgapLocal` |
| `virtio-blk` (`EXT4`) | Storage | Fast rootfs / build scratch cache | Holds `target/` and `node_modules` |
| `virtiofs` mount | Storage | Shares host worktree path | APFS `clonefile` source tree |
| `container machine` | CLI mode | Manages Linux microVM lifecycle | Wrapped by `SandboxProvider` IPC |

---

## Developer Workflow Analysis

1. **Probe host capability:** `srx doctor` verifies Apple Silicon (`arm64`) and macOS `26+` before selection of Tier 1.
2. **Create isolated worktree:** Host prepares a copy-on-write worktree through APFS `clonefile`.
3. **Boot Linux microVM:** `SandboxProvider` calls `apple/container` CLI out-of-process with `virtiofs` source mount and `virtio-blk` cache.
4. **Proxy egress outside guest:** Secrets remain in Sharbh's host egress proxy rather than guest env vars.
5. **Fallback explicitly:** Intel Macs, macOS `15`, or `Xcode`/`Metal` builds drop visibly to Tier 2 `Seatbelt` or remote Linux.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `9,065` GitHub stars, release `0.61.0`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`apple/containerization`).
* **Boot speed note:** Upstream and Apple developer docs report sub-second Linux microVM startup through `Virtualization.framework` and static `vminitd`.
* **Benchmark note:** Sharbh holds no local `virtiofs` versus `virtio-blk` Cargo build timing comparison inside this workspace (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Narrow platform/OS floor:** Apple Silicon only (`arm64`); macOS `15` lacks networking parity for strict-egress Tier 1 isolation; zero Linux host support.
* **No native macOS guest toolchain:** Cannot compile or sign `Xcode`, `SwiftUI`, `Metal`, or `codesign` artifacts inside Linux microVMs.
* **Per-VM RAM and `virtiofs` tax:** Separate kernels spend more RAM per container than Linux namespaces, and `virtiofs` adds metadata overhead on deep trees.
* **Swift framework linkage gap:** Cannot link directly into Rust `srxd`; requires CLI/helper IPC.
* **Younger compose ecosystem:** Multi-container workflows lag Docker Compose maturity.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `0.61.0` as of `2026-12-20`; host OS networking gaps on macOS `15` remain the key operational risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Hardware microVM-per-container isolation on Apple Silicon (`9,065` stars, `0.61.0`, `Apache-2.0`); fast `vminitd` over `vsock`; no proprietary desktop VM daemon. |
| **Weaknesses** | Apple Silicon + macOS `26+` floor; no `Xcode`/`Metal`/`codesign` inside Linux guests; Swift IPC boundary; per-VM RAM overhead. |
| **Opportunities** | Strict Tier 1 `Airgap-Local` isolation for untrusted Linux tasks and `Dark Factory` runs on modern Macs (`ADR-0001`). |
| **Threats** | Silent false security assumptions on macOS `15` or Intel Macs and slow `virtiofs` builds on huge monorepos. |

### Strategic Takeaways

* **SO:** Wrap `apple/container` behind `SandboxProvider` CLI IPC for untrusted Linux tasks on Apple Silicon macOS `26+` (`FF-SBX-001`).
* **WO:** Move heavy Cargo `target/` and `node_modules` trees onto `virtio-blk` `EXT4` scratch volumes to reduce `virtiofs` churn.
* **ST:** Probe `arm64` and macOS `>=26` inside `srx doctor` so older hosts never claim Tier 1 parity (`ADR-0003`, `ADR-0005`).
* **WT:** Never link Swift frameworks inside `srxd` or claim Linux microVMs replace native `Xcode`/`codesign` pipelines.

---

## Competitive Positioning and TCO

| Dimension | `apple/containerization` (`Apache-2.0` `Interop`) | Proprietary Desktop VM Daemons | `Sharbh Seatbelt` Tier 2 (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` OSS) | Commercial / seat license | Built-in OS primitive (`$0`) | Zero license fee |
| **Idle Footprint** | Per-microVM kernel RAM | Shared utility VM daemon | Near-zero extra RAM | Low idle RSS |
| **Offline / Air-Gap** | Strict on macOS `26+` `arm64` | Variable egress rules | Best-effort OS rules | Honest tier labels |
| **Isolation Model** | Hardware `VZVirtualMachine` | Shared Linux utility VM | Process-level `Seatbelt` | Tiered defense |
| **Sharbh Status** | Tier 1 macOS `Interop` | Excluded from default | Tier 2 fallback path | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **macOS Security Eng** | Isolate untrusted agent Linux tasks. | Shared VM daemons cost license fees. | Low; standard OCI images. | MicroVM-per-container Tier 1. |
| **iOS / Mac Developer** | Build `Xcode` and sign apps safely. | Linux guests lack `Xcode`/`Metal`. | Zero; explicit host fallback. | Honest `srx doctor` tier labels. |
| **Rust Monorepo Dev** | Run fast containerized Cargo tests. | `virtiofs` slows huge `target/` dirs. | Low; attach `EXT4` volume. | `virtio-blk` scratch layout. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Host confuses macOS `15` with `26+`. | `srx doctor` OS/arch probe. | Fail closed from Tier 1 to Tier 2. |
| **Tampering** | Guest mutates unmounted host files. | `VZVirtualMachine` + scoped `virtiofs`. | Mount only the active worktree. |
| **Repudiation** | Disputed untrusted task result. | CLI exit status / logs. | Emit `VerificationEnvelope` digest. |
| **Information Disclosure** | Guest leaks host secrets over egress. | Strict macOS `26+` network rules. | Keep all secrets in host egress proxy. |
| **Denial of Service** | Many parallel microVMs drain Mac RAM. | Per-VM memory limits. | Cap concurrency inside `srxd`. |
| **Elevation of Privilege** | Guest exploits `virtiofs` or kernel. | Separate kernel per container. | Patch macOS + `containerization` promptly. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Silent Tier 1 claim on macOS `15`** | Critical | Medium | Weakened egress isolation | `srx doctor` version check | Label Tier 2 `Seatbelt` or remote Linux. |
| **Slow `virtiofs` Cargo `target/` I/O** | Medium | High | Long build wall times | Build timing spike | Place `target/` on `virtio-blk` `EXT4`. |
| **Xcode/Metal job sent to Linux guest** | High | Medium | Immediate toolchain failure | Target OS check | Route native macOS jobs outside guest. |
| **Parallel microVM RAM exhaustion** | High | Medium | macOS swap thrash | Memory pressure monitor | Lower concurrent worker cap. |
| **Helper CLI IPC version drift** | Medium | Low | Failed spawn flags | Startup probe check | Pin tested `apple/container` versions. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS security engineers, platform developers, and Apple Silicon workstation users who run untrusted OCI Linux builds without third-party VM daemons. |
| **Positioning & Messaging** | Markets Apple-native hardware microVM-per-container isolation over `Virtualization.framework` (`VZVirtualMachine`) with sub-second static `vminitd` boot. |
| **Distribution & Acquisition Channels** | Ships openly on GitHub (`apple/containerization`, `9,067` stars, `0.61.0`, pushed `2026-12-20`) with companion `apple/container` CLI and Apple developer docs. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source Swift framework and CLI built atop native macOS OS capabilities, which removes commercial desktop container VM seat fees. |
| **Sales Motion & Adoption Loop** | Zero-sales Apple ecosystem adoption: install `apple/container` on Apple Silicon macOS `26+`, pull OCI images, and invoke `container run` or `build`. |
| **Ecosystem, Partnerships & Moats** | Exclusive deep integration with macOS `Virtualization.framework`, static Swift `vminitd` over `vsock`, `virtiofs`, and `virtio-blk` `EXT4` volumes. |
| **Retention, Expansion & Risks** | Strict `arm64` + macOS `26+` floor (`macOS 15` lacks egress parity), no `Xcode`/`Metal`/`codesign` inside Linux guests, `virtiofs` I/O churn, and Swift IPC boundary. |

### Sharbh Counter-GTM Playbook

* Position `apple/containerization` as an opt-in Tier 1 `Airgap-Local` `Interop` backend via `srx-sandbox` CLI IPC on Apple Silicon macOS `26+` (`FF-SBX-001`, `ADR-0001`, `ADR-0006`).
* Keep workflows portable: place caches on `virtio-blk` `EXT4`, use `APFS clonefile` worktrees, and fall back to `Seatbelt` via `srx doctor` (`ADR-0002`, `ADR-0003`, `ADR-0007`).
* Keep `apple/container` strictly optional so Intel Macs, `macOS 15` hosts, Linux workstations, and native `Xcode`/`codesign` jobs work without Swift linkage inside `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Hardware-virtualized microVM-per-container isolation for OCI Linux workloads natively on Apple Silicon under permissive `Apache-2.0` terms.
* Clean `vminitd` gRPC-over-`vsock` control path and native `virtiofs` mounts without proprietary desktop VM daemons.

### How Sharbh Outperforms or Uses It

* **Opt-in Tier 1 `Interop` backend:** Wrapped behind `srx-sandbox` `SandboxProvider` over CLI/helper IPC (zero Swift in `srxd`) for untrusted Linux tasks and `Dark Factory` runs on Apple Silicon macOS `26+` (`ADR-0001`, `ADR-0006`, `FF-SBX-001`).
* **Honest `srx doctor` capability probing:** Checks `arm64` and macOS `>=26`; switches explicitly to labeled best-effort Tier 2 `Seatbelt` or remote Linux for Intel Macs, `<=macOS 15`, or `Xcode`/`Metal` builds (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Fast scratch caches and proxy secrets:** Stores heavy build caches in `virtio-blk` `EXT4` scratch volumes, handles host worktrees through APFS `clonefile`, and keeps secrets strictly inside Sharbh's host egress proxy (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No assumption that macOS `15` or Intel Macs match macOS `26+` Apple Silicon virtualization networking.
* No claim that Linux-guest microVMs replace native `Xcode`/`Metal`/`codesign` build pipelines.
* No Swift framework dependencies inside Sharbh's pure-Rust control daemon.

---

## Primary Sources

* [apple/containerization GitHub repository](https://github.com/apple/containerization)
* [apple/container CLI repository](https://github.com/apple/container)
* [Apple Virtualization.framework documentation](https://developer.apple.com/documentation/virtualization)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
