# Microsandbox

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [superradcompany/microsandbox](https://github.com/superradcompany/microsandbox)
* **Access & License:** **Apache-2.0** for the runtime and SDKs; `libkrunfw` guest kernel stays **GPL-2.0** (externally provisioned only)
* **Language / Stack:** **Rust** runtime over **`libkrun`**, **OCI** images, **MCP** server, TS/Python/Rust/Go/Ruby SDKs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`microsandbox`** (`superradcompany/microsandbox`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `superradcompany/microsandbox` | SPDX `Apache-2.0` | release `v0.8.7` | stars `9,521` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `msb run`, `msb create`, `msb exec`, `msb snap create`, and `msb snap restore`. |
| **TUI** | None | No interactive terminal multiplexer exists. |
| **Desktop GUI** | None | No desktop workspace ships upstream. |
| **IDE** | None | No native editor or LSP client exists. |
| **Web** | None | No browser workspace or `wasm32` client exists. |
| **Mobile** | None | No iOS or Android app exists. |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Lifecycle CLI (`msb`):** Exposes `msb run`, `msb create`, `msb exec`, `msb snap create`, and `msb snap restore` for VM control.
* **Polyglot SDK suite:** Provides TypeScript, Python, Rust, Go, and Ruby SDKs alongside an `MCP` server.
* **OCI rootfs patching:** Customizes pulled container root filesystems before booting inside `libkrun`.
* **External kernel firmware:** Loads `libkrunfw` (`GPL-2.0`) externally from the host rather than bundling kernel blobs inside permissive crates.

---

## Core Concepts & Technical Mechanisms

Microsandbox (`superradcompany/microsandbox`) is an `Apache-2.0` Rust microVM runtime (`9,502` stars) over `libkrun`. It runs OCI container images inside hardware-isolated virtual machines with reported `<100 ms` startup and snapshot fork/restore commands.

* **Hardware microVM runtime:** Boots isolated guest kernels and separate memory spaces via `libkrun` rather than sharing the host kernel.
* **Cross-platform hypervisors:** Targets Linux `KVM`, macOS Apple Silicon `Hypervisor.framework`, and Windows `WHP`.
* **Sub-100 ms reported boot:** Designed for short-lived agent runs starting in under `100 ms` on tuned hosts.
* **Standard OCI images:** Pulls container images from Docker Hub, GHCR, or private OCI registries.
* **Snapshot lifecycle:** `msb snap create` and `msb snap restore` save, restore, and fork live sandbox state.
* **Named host volumes:** Mounts scoped host directories and forwards ports into running microVMs.
* **Multi-language SDKs:** Ships Rust, Python, TypeScript, Go, and Ruby client libraries for programmatic sandbox control.
* **Agent `MCP` integration:** Provides a companion `MCP` server so coding agents request isolated execution environments directly.
* **Separate `GPL-2.0` kernel:** Keeps `libkrunfw` (`GPL-2.0`) outside the `Apache-2.0` runtime crate boundary.
* **Runtime-only boundary:** Handles microVM execution without providing editors, `ChangeId` diffs, worktrees, or review UIs.

```mermaid
flowchart LR
    Agent["Agent / srx-sandbox"] --> CLI["msb CLI / SDKs / MCP"]
    CLI --> Krun["libkrun (Apache-2.0 Runtime)"]
    Krun --> HV["KVM / Hypervisor.framework / WHP"]
    FW["libkrunfw (External GPL-2.0 Kernel)"] -.host supplied.-> Krun
    OCI["OCI Image (Digest-Pinned)"] --> Krun
```

---

## Release Notes and Feature Evolution

* **`v0.8.7` (verified `2026-12-20`, `9,502` stars):** Active `Apache-2.0` release with `msb` snapshot commands, multi-language SDKs, and `MCP` integration.
* **Active cadence:** Pushed `2026-12-19`, indicating frequent runtime and SDK updates.
* **Hypervisor reach:** Covers Linux, macOS Apple Silicon, and Windows `WHP` from one codebase.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `msb run` | CLI | Boots microVM from OCI image | Optional `srx-sandbox` `Interop` backend |
| `msb create` | CLI | Pre-allocates named sandbox instance | Managed lease inside `srxd` Broker |
| `msb exec` | CLI | Runs command inside active microVM | Policy-gated tool execution |
| `msb snap create` | CLI | Captures live microVM state snapshot | Branchable sandbox checkpoint |
| `msb snap restore` | CLI | Restores or forks saved VM snapshot | Fast retry / rollback state |
| `libkrunfw` | Host dep | External `GPL-2.0` Linux kernel image | Host-supplied only; never bundled |

---

## Developer Workflow Analysis

1. **Host prerequisite:** User installs `msb`, `libkrun`, and external `libkrunfw` on a `KVM`, `Hypervisor.framework`, or `WHP` host.
2. **Image pull and boot:** Developer or agent invokes `msb run` with an OCI image to start a `<100 ms` microVM.
3. **Snapshot branching:** `msb snap create` and `msb snap restore` checkpoint workspace state between speculative runs.
4. **Sharbh upgrade:** `srx-sandbox` keeps native OS sandboxes default and invokes Microsandbox only when a task opts into untrusted OCI microVM isolation (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `9,502` GitHub stars on `superradcompany/microsandbox`, release `v0.8.7`, pushed `2026-12-19`, SPDX `Apache-2.0`.
* **Reported boot latency:** Under `100 ms` microVM startup reported upstream on tuned hosts; independent Sharbh cross-OS benchmark remains `Unmeasured`.
* **Snapshot size and restore time:** Disk footprint and restore latency for `msb snap restore` remain `Unmeasured`.
* **Idle daemon RSS:** Resident memory per parked microVM remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **True hypervisor isolation:** Separate guest kernel eliminates shared-kernel container escape paths common to standard Docker runs.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `superradcompany/microsandbox` `v0.8.7` as of `2026-12-20`.
* **External `GPL-2.0` boundary (pain point):** Shipping `libkrunfw` directly inside permissive release bundles violates Sharbh license rules.
* **Native C ABI friction (pain point):** `libkrun` requires platform-specific dynamic library installation and ABI tracking across three operating systems.
* **Mutable OCI tags (pain point):** Unpinned container image tags allow silent supply-chain drift between agent runs.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong adoption (`9,502` stars, `v0.8.7`); `Apache-2.0` runtime/SDKs; cross-OS hypervisor reach (`KVM`, `Hypervisor.framework`, `WHP`); OCI workflow; `<100 ms` reported boot; snapshots and `MCP`. |
| **Weaknesses** | External `GPL-2.0` `libkrunfw` kernel requirement; C library ABI maintenance; runtime-only scope omitting editors, diffs, and human review flows. |
| **Opportunities** | Giving Sharbh users an optional, digest-pinned microVM tier across all three desktop OSes without forcing Docker daemons. |
| **Threats** | Native OS sandboxes and competing Rust VMMs (`OpenVMM`/`NVX`) narrowing use cases for `libkrun` wrappers. |

### Strategic Takeaways

* **SO:** Offer Microsandbox as an optional `Interop` tier-two backend inside `srx-sandbox` for untrusted OCI tasks.
* **WO:** Enforce OCI digest pinning in fail-closed mode so mutable image tags never break reproducibility.
* **ST:** Never bundle `libkrunfw` binaries or `GPL-2.0` kernel sources inside Sharbh distribution artifacts.
* **WT:** Keep native `Landlock`, `Seatbelt`, and `WASI 0.3` as the zero-dependency default tier.

---

## Competitive Positioning and TCO

| Dimension | `Microsandbox` (`v0.8.7`) | `NVX` (`OpenVMM`) | `Docker` Containers | Sharbh Default (`srx-sandbox`) |
| :--- | :--- | :--- | :--- | :--- |
| **License** | `Apache-2.0` (+ ext `GPL-2.0` fw) | `MIT` (+ ext `GPL-2.0` kernel) | Mixed daemon stack | `MIT` core |
| **macOS Silicon** | `Hypervisor.framework` | None | Linux VM layer | Native `Seatbelt` default |
| **Isolation Boundary** | Hardware microVM (`libkrun`) | Hardware microVM (`OpenVMM`) | Shared Linux kernel | OS sandbox + opt microVM |
| **OCI Images** | First-class | Guest rootfs images | First-class | Optional via `Interop` |
| **Snapshot Support** | `msb snap create/restore` | External workflow | Commit layers | CoW worktrees + VM snaps |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Platform Engineer** | Run untrusted OCI builds in true microVMs on laptops. | Must manage `libkrunfw` and dynamic libs manually. | Low; standard OCI images and `MCP`. | Optional `srx-sandbox` provider + `Cedar` policy. |
| **macOS Developer** | Isolate agent code without heavy Docker Desktop. | No editor, diff review, or worktree lifecycle built in. | Low; CLI/SDK invocation boundary. | Unified ADE with `Seatbelt` default + microVM opt-in. |
| **Compliance Lead** | Guarantee clean `MIT` artifacts without `GPL-2.0` blobs. | Risk of bundling `libkrunfw` inside releases. | Zero; external host lookup only. | Strict host-only provisioning gate. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious OCI registry serves spoofed base image. | Registry TLS checks. | Enforce digest pinning and Sigstore verification. |
| **Tampering** | Guest writes outside intended workspace directory. | Separate VM memory and explicit mounts. | Gate host mounts via `srx-policy` `Cedar` rules. |
| **Repudiation** | Unrecorded command runs inside ephemeral microVM. | Host CLI invokes `msb exec`. | Log every `exec` and snapshot hash in `srx-audit.db`. |
| **Information Disclosure** | Host secrets leak through mounted volumes or env vars. | Hypervisor isolates host memory. | Block raw secret env injection; use egress proxy. |
| **Denial of Service** | Fork bomb or disk fill inside VM exhausts host. | VM resource bounds. | Apply CPU, RAM, disk, and TTL leases in `srxd`. |
| **Elevation of Privilege** | Hypervisor or `libkrun` flaw allows VM escape. | Minimal guest surface + hardware isolation. | Keep host hypervisor patched; drop root privileges. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`libkrunfw` missing on host** | Medium | High | MicroVM backend fails to launch | Preflight probe | Fall back to native OS sandbox or show install hint. |
| **Unpinned OCI tag changes upstream** | High | Medium | Non-reproducible agent failure | Digest check | Reject mutable tags in fail-closed default mode. |
| **Snapshot restore drifts from repo state** | Medium | Low | Stale files inside restored VM | `ChangeId` check | Invalidate snapshots on workspace hash mismatch. |
| **C ABI mismatch after OS update** | Medium | Low | Runtime crash on VM start | Health check | Pin tested `libkrun` versions outside core `srxd`. |
| **Bundled `GPL-2.0` blob enters release** | Critical | Low | License compliance violation | CI license audit | Keep `libkrunfw` strictly external and unbundled. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent platform engineers and macOS/Linux/Windows developers who run untrusted OCI containers inside hardware-isolated microVMs without Docker Desktop. |
| **Positioning & Messaging** | `Apache-2.0` Rust microVM runtime (`superradcompany/microsandbox`, `v0.8.7`) that delivers reported `<100 ms` boot and `msb snap create`/`restore` over `libkrun`. |
| **Distribution & Acquisition Channels** | GitHub (`9,521` stars), `msb` CLI, `MCP` server integration, five polyglot SDKs (Rust, Python, TypeScript, Go, Ruby), and OCI registries. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS runtime and SDKs (`$0`) with external host-supplied `GPL-2.0` `libkrunfw` guest kernel. Commercial cloud tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | A developer installs `msb`, `libkrun`, and host `libkrunfw`, runs `msb run` on an OCI image, then embeds the SDK or `MCP` server. |
| **Ecosystem, Partnerships & Moats** | Cross-OS hypervisor reach (`KVM`, `Hypervisor.framework`, `WHP`) from one Rust codebase plus fast VM snapshot branching via `msb snap`. |
| **Retention, Expansion & Risks** | Risks arise from C ABI friction across three host OSes, `GPL-2.0` `libkrunfw` boundaries, mutable OCI tags, and runtime-only scope. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Integrate `Microsandbox` (`msb` / `libkrun`) strictly as an opt-in tier-two `srx-sandbox` `Interop` backend (`ADR-0008`) when tasks demand OCI microVM isolation.
* **Zero-lock-in land-and-expand:** Keep zero-dependency `Landlock`, `Seatbelt`, and `WASI 0.3` as default tiers. Enforce digest-pinned OCI images and `Cedar` mount rules in `srx-policy`, bound leases in `srxd`, and log hashes in `srx-audit.db`.
* **Boundary messaging:** Never bundle `GPL-2.0` `libkrunfw` blobs inside Sharbh `MIT` artifacts, so `Microsandbox` stays host-provisioned and optional outside the core ADE.

---

## How Sharbh Surpasses or Uses This

### What Makes Microsandbox Effective Today

* Combines Docker-style OCI ergonomics with hardware-isolated `libkrun` microVMs (`9,502` stars).
* Supports Linux `KVM`, macOS Apple Silicon `Hypervisor.framework`, and Windows `WHP` from one Rust runtime.
* Adds `msb snap create`/`restore`, `MCP` tools, and TypeScript/Python/Rust/Go/Ruby SDKs.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` microVM tier:** `srx-sandbox` keeps zero-dependency OS sandboxes as default and calls Microsandbox only for untrusted OCI tasks (`ADR-0008`).
* **Zero bundled `GPL-2.0` artifacts:** Sharbh never ships `libkrunfw` binaries or kernel source inside release packages.
* **Policy-gated mounts and digests:** `srx-policy` evaluates `Cedar` rules before binding host volumes and rejects unpinned OCI tags in fail-closed mode.

### Structural Weaknesses Sharbh Refuses to Inherit

* Distribution of `GPL-2.0` guest kernel blobs inside permissive `MIT` release artifacts.
* Mutable OCI image tags that break reproducible verification.
* Runtime-only scope lacking native terminals, editors, diffs, and human review flows.

---

## Primary Sources

* [superradcompany/microsandbox GitHub repository](https://github.com/superradcompany/microsandbox)
* [Microsandbox Releases (`v0.8.7`)](https://github.com/superradcompany/microsandbox/releases)
* [libkrun Project](https://github.com/containers/libkrun)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
