# E2B

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [e2b-dev/runtime](https://github.com/e2b-dev/runtime)
* **Access & License:** Open-source, **Apache-2.0** (`e2b-dev/runtime`, control plane, SDKs, in-VM agent, dashboard); managed E2B Cloud and BYOC commercial offerings available
* **Language / Stack:** Go runtime/control plane, AWS `Firecracker` microVMs, object-storage snapshot backend, Linux `userfaultfd` lazy paging + CoW rootfs, `nftables` SNI/Host egress firewall, Python/JS SDKs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **E2B** (`e2b-dev/runtime`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `e2b-dev/runtime` | SPDX `Apache-2.0` | release `2026.30` | stars `1,966` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `e2b` CLI builds custom microVM templates, manages sandboxes, and inspects self-hosted deployments. |
| **TUI** | None | Headless cloud/server sandbox platform only; visual dashboards run in web UI. |
| **Desktop GUI** | None | No local desktop IDE app ships; Desktop SDK spawns virtual GUIs inside remote microVMs for computer-use agents. |
| **IDE** | Indirect | Invoked programmatically by coding agents and IDE plugins via Python and JavaScript SDKs. |
| **Web** | Companion | Ships an `Apache-2.0` management dashboard alongside E2B Cloud for templates, active sandboxes, usage, and API keys. |
| **Mobile** | None | Unsupported. |
| **Tablet** | None | Unsupported. |
| **TV** | None | Unsupported. |

### Hidden Flags, Environment Variables, and Wrappers

* **Auth env var:** `E2B_API_KEY` authenticates Python/JS SDKs against `E2B Cloud` or self-hosted control planes; never inject into guest VM environments.
* **Lazy snapshot paging:** Uses Linux `userfaultfd` + CoW rootfs overlays backed by object storage to restore microVMs in `~150 ms`.
* **Egress inspection:** Separates control/data planes with `nftables` firewall rules plus TLS SNI and HTTP `Host` header checks.
* **Template definitions:** Custom Dockerfiles compile into snapshot-backed microVM templates loaded via `userfaultfd` lazy paging.
* **Self-hostable runtime:** Open-sourced the Go control plane, Firecracker runtime, in-VM agent, SDKs, and dashboard under `Apache-2.0` (`Docker Compose`/Kubernetes).

---

## Core Concepts and Technical Mechanisms

E2B (`e2b-dev/runtime`, release `2026.30`) is an `Apache-2.0` sandbox platform running autonomous AI agents and LLM-generated code inside hardware-isolated AWS `Firecracker` microVMs with sub-second snapshot restore.

* **Hardware-isolated `Firecracker` microVMs:** Gives every session its own dedicated Linux kernel instead of sharing the host kernel like standard `Docker` containers.
* **Sub-second lazy snapshot restore (`~150 ms`):** Boots Firecracker microVMs from memory and disk template snapshots in object storage via `userfaultfd` lazy paging and CoW rootfs overlays.
* **Pause, resume, and live forking:** Diffs dirty guest memory pages and disk blocks back to object storage to suspend, resume, or fork active sandboxes in place for competing agent branches.
* **SNI / Host egress firewall (`nftables`):** Decouples control and data planes while filtering outbound traffic using `nftables` paired with TLS SNI and HTTP `Host` header checks.
* **Full Linux guest environment:** Lets agents run shells, install packages, and start nested services (`Docker Compose`) safely inside the VM.
* **Three specialized SDKs:** Ships Core SDK (Python/JS lifecycle, files, commands), Code Interpreter SDK (stateful Jupyter execution), and Desktop SDK (GUI/Chrome computer-use).
* **Multi-mode deployment:** Runs via managed `E2B Cloud` (`SOC 2 Type II` / `HIPAA`), Bring Your Own Cloud (`BYOC` on AWS/GCP/Azure VPC), or self-hosted `Apache-2.0` `E2B Embed` (`Docker Compose`/Kubernetes).
* **Framework-agnostic integration:** Plugs into `OpenAI`, `Anthropic`, `LangChain`, `LlamaIndex`, or custom agent harnesses cleanly.
* **Linux `/dev/kvm` host anchor:** Requires bare-metal or nested-virt Linux KVM hosts rather than running natively on macOS desktop hardware.
* **Custom template compilation:** Builds `Dockerfile` definitions into snapshot-backed `Firecracker` microVM templates loaded via `userfaultfd`.
* **Auth boundary:** Reads `E2B_API_KEY` strictly on the host control client, never injecting keys into untrusted guest VM environments.

```mermaid
flowchart LR
    Sdk["Python / JS SDK (pause / resume / fork)"] --> Ctrl["E2B Go Control Plane (Apache-2.0)"]
    Ctrl --> Vm["Firecracker MicroVM (/dev/kvm)"]
    Obj["Object Storage Snapshots (userfaultfd)"] --> Vm
    Vm --> Fw["nftables Egress (TLS SNI / Host)"]
    Vm --> Modes["Core / Code Interpreter / Desktop SDKs"]
```

---

## Release Notes and Feature Evolution

* **`2026.30` (`pushed 2026-12-20`, `1,966` stars, `Apache-2.0`):** Active open-source release covering `e2b-dev/runtime`, Go control plane, Firecracker microVMs, in-VM agent, dashboard, and Python/JS SDKs alongside managed E2B Cloud and E2B Embed.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Mechanism / API | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Template snapshots** | Memory + disk snapshots in object storage | Restores Firecracker microVMs via `userfaultfd` (`~150 ms`) | CoW worktrees + warm microVM snapshots |
| **Egress firewall** | `nftables` + TLS SNI / HTTP `Host` | Filters outbound guest traffic cleanly | `srx-proxy` + `Cedar` egress allowlists |
| **SDK lifecycle** | Python / JS SDK `pause`, `resume`, live fork | Branches parallel agent attempts from live VM state | `HolisticCheckpoint` + `srx-vcs` fork |
| **Host prerequisite** | Linux `/dev/kvm`, `nftables`, object store | Requires Linux server (no native macOS host) | Optional remote `SandboxProvider` |

---

## Developer Workflow Analysis

1. **Template build:** Platform builds a reusable Firecracker memory and disk template stored in object storage.
2. **Sub-second resume:** Agent SDK resumes a sandbox in `~150 ms` using `userfaultfd` lazy paging and a CoW rootfs overlay.
3. **Filtered execution:** Untrusted code runs inside the microVM while `nftables` enforces TLS SNI and HTTP `Host` egress rules.
4. **Pause or fork:** SDK persists dirty pages back to object storage or forks the live sandbox for parallel agent experiments.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `1,966` GitHub stars (`e2b-dev/runtime`, release `2026.30`, pushed `2026-12-20`, license `Apache-2.0`).
* **Snapshot restore latency:** Advertises `~150 ms` (`~150–200 ms` across E2B docs) Firecracker lazy snapshot restore via `userfaultfd`; exact Sharbh CI comparison remains `Unmeasured`.
* **Host overhead:** Full Go control plane + `nftables` + object storage targets Linux server fleets rather than `<50 MB` solo laptop daemons.

---

## Security Posture, CVEs, and User Pain Points

* **Isolation boundary:** Combines hardware KVM microVMs with `nftables` SNI/Host egress filtering.
* **Cloud offload boundary (pain point):** Managed E2B Cloud moves repository state off local laptops unless self-hosted on Linux infrastructure, adding usage-based runtime cost.
* **Server footprint (pain point):** Requires `/dev/kvm`, `nftables`, Go control plane, and object storage — mismatched to a solo laptop binary.
* **Missing native Rust SDK:** Official first-party SDKs target Python and JavaScript/TypeScript rather than Rust crates.
* **Egress policy drift risk:** Misconfigured `nftables` SNI rules can allow DNS tunneling or unapproved egress if not paired with strict host allowlists.

---

## Architectural Trade-offs and Limitations

* **Linux/KVM server footprint:** Requires Linux hosts with `/dev/kvm`, `nftables`, object storage, and a multi-service Go control plane — mismatched to a single local desktop binary.
* **No native macOS host support:** Cannot run locally on macOS without a nested Linux VM.
* **Networked cloud offload cost/privacy:** Sending repository state to managed E2B Cloud crosses the local-first boundary unless self-hosted on user-controlled Linux infrastructure.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Full `Apache-2.0` runtime/control plane (`2026.30`, `1,966` stars), hardware `Firecracker` microVMs, `~150 ms` `userfaultfd` snapshot restore, pause/resume/fork, and `nftables` SNI/`Host` egress filtering. |
| **Weaknesses** | Linux `/dev/kvm` server footprint (no native macOS host), Go + object-store multi-service stack, no native Rust SDK, and cloud offload boundary for managed `E2B Cloud`. |
| **Opportunities** | Wrap E2B optionally behind Sharbh's `SandboxProvider` trait (`Interop`) while reusing SNI/`Host` egress-proxy concepts locally inside `srx-sandbox` and APFS/Linux CoW clones (`srx-vcs`). |
| **Threats** | Misconfigured `nftables` SNI rules permit DNS tunneling or rogue egress; injecting `E2B_API_KEY` into guest VMs exposes control-plane credentials. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`E2B` (`e2b-dev/runtime` `2026.30`)** | `Apache-2.0` runtime + commercial `E2B Cloud` / `BYOC` (`Undisclosed` exact rates) | Hardware-isolated Linux `Firecracker` microVM fleets with live fork. | Multi-service Go + object-store footprint; no native macOS host. |
| **`Daytona 2.0`** | Proprietary server + `Apache-2.0` SDKs | Managed remote `Firecracker`/gVisor microVMs. | Closed control plane after June 2026 pivot. |
| **`Sharbh srx-sandbox` + `srx-vcs`** | `MIT` + open OS primitives (`$0` software) | Local Tier 1 (`Firecracker`/`apple/containerization`) + Tier 2 (`Landlock` + `bwrap`). | Zero object-store server needed on solo laptops. |

* **Operational TCO:** Open runtime is free (`Apache-2.0`); managed cloud pricing is `Undisclosed`. Advertises `~150 ms` (`~150–200 ms`) snapshot restore; Sharbh CI comparison remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Cloud Sandbox Operator Persona:** Builds custom `Firecracker` templates and deploys `E2B Embed` on Linux `/dev/kvm` clusters via `Docker Compose`/Kubernetes.
* **Agent Framework Engineer:** Uses Core, Code Interpreter (Jupyter), and Desktop SDKs (`Python`/`JS`) to pause, resume, and fork competing agent runs.
* **Solo Laptop Developer:** Uses local `srx-sandbox` and APFS `clonefile` / Linux `FICLONE` CoW worktrees with zero object-store server.
* **Switching costs:** Low inside Sharbh because `SandboxProvider` abstracts E2B, local microVMs, and `Landlock`/`bwrap`; moderate for custom `Dockerfile` snapshot templates.

---

## STRIDE Threat Model

| Threat | Mechanism in `E2B` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Stolen `E2B_API_KEY` spawns unauthorized sandboxes on control plane. | Keep `E2B_API_KEY` strictly on host control client; never enter guest VMs. |
| **Tampering** | Guest code modifies rootfs snapshot templates across shared runs. | Back every sandbox with isolated CoW rootfs overlays per session. |
| **Repudiation** | Remote sandbox execution detaches logs from local repo `ChangeId`s. | Record sandbox IDs, egress rules, and outputs in `srx-audit.db`. |
| **Information Disclosure** | Managed `E2B Cloud` moves private repo code off local laptops. | Default to local Tier 1/2 sandboxes; make cloud offload strictly opt-in. |
| **Denial of Service** | Unbounded parallel forks exhaust `/dev/kvm` RAM or object-store I/O. | Enforce sandbox CPU/RAM and lifetime caps through `ResourceLeaseBroker`. |
| **Elevation of Privilege** | Misconfigured `nftables` SNI rule enables DNS tunneling or unapproved egress. | Pair SNI/`Host` filters with strict `Cedar` host allowlists inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **`E2B_API_KEY` leaked into guest VM** | High | Low | Env / secret-injection audit | Seal credentials strictly outside guest VM environments. |
| **No `/dev/kvm` on macOS laptop** | Medium | High | Host capability probe | Route local runs to `apple/containerization` or Tier 2 sandboxes. |
| **Egress bypass via DNS tunneling** | High | Medium | `nftables` / proxy audit | Combine SNI/`Host` rules with strict fail-closed host allowlists. |
| **Cloud outage halts remote sandboxes** | Medium | Low | SDK timeout / HTTP error | Keep local-first Tier 1/2 fallback available offline. |
| **Missing native Rust SDK** | Low | Medium | Integration maintenance note | Wrap external control plane cleanly behind Sharbh's `SandboxProvider` trait. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets AI agent framework engineers and cloud platform teams who run untrusted LLM-generated code, Jupyter notebooks, or GUI bots inside isolated Linux microVMs. |
| **Positioning & Messaging** | Positions E2B (`2026.30`, `e2b.dev`) as an `Apache-2.0` AWS `Firecracker` sandbox runtime with `~150 ms` `userfaultfd` snapshot restore, live VM forks, and `SOC 2 Type II` / `HIPAA` cloud tiers. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`e2b-dev/runtime`, `1,966` stars, pushed `2026-12-20`), `e2b` CLI, Python/JS SDKs (Core, Code Interpreter, Desktop), and `E2B Cloud` / `BYOC`. |
| **Pricing, Packaging & Monetization** | Offers free `Apache-2.0` self-hosted `E2B Embed` (`Docker Compose`/Kubernetes) alongside usage-metered `E2B Cloud` and `BYOC` plans (`Undisclosed` exact rates and ARR). |
| **Sales Motion & Adoption Loop** | Converts developers who test `E2B_API_KEY` in Python/JS agent loops into managed `E2B Cloud` or `BYOC` enterprise VPC deployments. |
| **Ecosystem, Partnerships & Moats** | Builds technical differentiation around `userfaultfd` CoW rootfs paging (`~150 ms`), pause/resume/fork APIs, custom `Dockerfile` templates, and `nftables` SNI/`Host` egress checks. |
| **Retention, Expansion & Risks** | Faces adoption limits on solo laptops due to Linux `/dev/kvm` plus object-storage servers, no native macOS host support, missing Rust SDKs, and cloud offload cost. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Wrap `E2B` optionally behind Sharbh's `SandboxProvider` trait for teams that burst onto Linux `/dev/kvm` fleets or `E2B Embed`. Keep `E2B_API_KEY` strictly on the host control client.
* **Zero-lock-in land-and-expand path:** Default solo laptops to local `srx-sandbox` Tier 1 (`Firecracker` / `apple/containerization`) and Tier 2 (`Landlock` + `bwrap`) backends. Pair APFS/Linux CoW worktrees (`srx-vcs`), `HolisticCheckpoint`, and `srx-proxy` + `Cedar` egress allowlists.
* **Boundary messaging:** Keep E2B's Go control plane and object-storage servers optional and unbundled so local developers run air-gapped with zero cloud fees. Track bursts with `ResourceLeaseBroker` and `srx-audit.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Full `Apache-2.0` runtime/control plane delivering `~150 ms` `Firecracker` microVM snapshot restore, pause/resume, and live forking.
* Shows practical `nftables` + SNI/Host inspection egress filtering for isolated microVM workloads.
* Clean SDK split across shell, Jupyter interpreter, and desktop computer-use sandboxes.

### How Sharbh Outperforms or Uses It
* **Optional remote `Interop` backend:** Bridges E2B strictly behind Sharbh's `SandboxProvider` trait for users who opt into cloud or self-hosted Linux microVM offloading — never bundling its Go control plane into `srxd`.
* **Local-first egress and CoW parity:** Implements the SNI/Host egress allowlist and credential-injecting proxy concept natively inside `srx-sandbox` for both local Tier 1 (`Firecracker` / `apple/containerization`) and Tier 2 (`Landlock` + `bwrap`) backends.
* **Object-store-free local branching:** Uses APFS `clonefile` / Linux `FICLONE` CoW worktrees (`srx-vcs`) for instant local task branching with zero object-storage server.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Go orchestrators, object storage, or `userfaultfd` snapshot servers deployed just to isolate a solo laptop.
* No default offloading of private source code to remote microVM clouds when local Tier 1/2 sandboxes suffice.
* No `E2B_API_KEY` injected into untrusted guest VM environments.

---

## Primary Sources

* [e2b-dev/runtime GitHub repository](https://github.com/e2b-dev/runtime)
* [E2B official documentation](https://e2b.dev/docs)
* [e2b-dev/runtime releases (2026.30)](https://github.com/e2b-dev/runtime/releases)

---

## Cross-References

* [Firecracker Dossier](../firecracker/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
