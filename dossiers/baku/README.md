# Baku

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/baku](https://github.com/anomalyco/baku)
* **Access & License:** Open-source, **`GPL-3.0-or-later`** (strong copyleft triggered by Blender linkage; strict out-of-process wire isolation required)
* **Language / Stack:** Rust warm headless **Blender 5.3** daemon + **Psychoscript** (confined strict-mode JS VM mapping `bpy` / `D.objects`) + separate GPU render workers (`EEVEE`, `Cycles`, bakes) + CLI (`ba`) + MCP (`ba mcp`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Baku** (`anomalyco/baku`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/baku` | SPDX `NOASSERTION` | release `v0.7.5` | stars `1,308` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ba` CLI drives warm document daemons, `Psychoscript` runs, rollbacks, and render dispatch. |
| **TUI** | None | Non-interactive CLI output and `MCP` responses; no full-screen TUI. |
| **Desktop GUI** | None | Headless-first; saved `.blend` outputs open separately in Blender Desktop. |
| **IDE** | Partial | Connects to `Claude`, `Cursor`, `Codex`, and `MCP` hosts through `ba mcp` (`stdio`). |
| **Web** | None | No browser studio UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **MCP server entrypoint:** `ba mcp` exposes warm document control, script eval, rollback, and render tools over `stdio` `MCP`.
* **Blender `5.3` anchor:** Needs a matching user-installed headless Blender `5.3` runtime on the host.
* **No-ambient-authority VM:** `Psychoscript` strips filesystem, subprocess, and network globals from agent scripts.
* **SPDX caveat:** GitHub API reports `NOASSERTION`, yet repository terms and Blender linkage enforce `GPL-3.0-or-later`.

---

## Core Concepts and Technical Mechanisms

Baku (`v0.7.5`, `GPL-3.0-or-later`) is an agent-first headless `Blender 5.3` daemon in Rust that runs LLM-authored 3D edits inside a confined JS VM with millisecond atomic rollbacks and CPU/GPU process isolation.

* **Confined `Psychoscript` VM:** Replaces unrestricted Python `bpy` (OS/FS/net RCE surface) with a strict-mode JS VM exposing `D.objects` with zero ambient authority.
* **Warm CPU document daemon:** Keeps each `.blend` file loaded in a headless CPU process to skip cold-start Blender launches.
* **Atomic rollback checkpoints:** Wraps script runs in transactional snapshots that revert broken mutations in milliseconds.
* **CPU edit / GPU render split:** Runs `Cycles`, `EEVEE`, and texture bakes in separate GPU workers so crashes never kill the editor daemon.
* **Dual `ba` CLI and `ba mcp`:** Exposes identical document, script, rollback, and render calls over CLI and `stdio` `MCP`.
* **Copyleft wall (`GPL-3.0-or-later`):** Blender linkage blocks linking, vendoring, or copying any Baku code into Sharbh's `MIT` workspace.
* **Headless server ergonomics:** Automates 3D asset pipelines on macOS and Linux without launching Blender's full desktop GUI.
* **Typed scene introspection:** Returns hierarchies, materials, modifiers, and frame ranges as structured `JSON` before edits.
* **Deterministic render handoff:** Serializes `.blend` checkpoints before dispatching isolated GPU render workers.
* **Snapshot revert commands:** Provides explicit checkpoint and revert subcommands inside `ba` for deterministic error recovery.

```mermaid
flowchart LR
  Agent["srx-agent"] --> Gate["AgentPolicyGate + Cedar + Resource Lease"]
  Gate --> Wire["Out-of-Process Wire Boundary (ba / ba mcp stdio)"]
  Wire --> Doc["Baku Warm CPU Daemon (GPL-3.0-or-later, External)"]
  Doc --> VM["Psychoscript VM (No FS / Net) + Atomic Rollback"]
  Doc --> GPU["Separate GPU Render Workers (Cycles / EEVEE / Bakes)"]
```

---

## Release Notes and Feature Evolution

* **Confined `Psychoscript` + warm daemon design:** Replaced unrestricted `bpy` Python with atomic checkpoint rollbacks and separate GPU workers.
* **`v0.7.5` (`1,233` stars, pushed `2026-12-20`):** Active release (`SPDX NOASSERTION`, `GPL-3.0-or-later` via Blender linkage) with `ba` and `ba mcp`.
* **Sharbh intake status (verified `2026-12-20`):** Strict out-of-process wire-only **`Interop`** with zero copyleft code linked into `MIT` core.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Cmd | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `ba mcp` | IPC | Serves `stdio` `MCP` scene tools | Out-of-process `srx-mcp` |
| `Psychoscript` sandbox | VM | No FS, net, or subprocess globals | Clean-room concept only |
| Checkpoint / revert | CLI | Atomic `.blend` undo snapshot | Safe error recovery |
| `Cycles` / `EEVEE` worker | GPU | Isolated render process | Gated by Lease Broker |
| `GPL-3.0-or-later` wall | Legal | Strong copyleft boundary | Zero linking or vendoring |

---

## Developer Workflow Analysis

1. **Confirm external install:** User installs headless Blender `5.3` and `ba` outside Sharbh's `MIT` workspace.
2. **Acquire GPU lease:** Resource Lease Broker reserves VRAM before `Cycles`/`EEVEE` jobs run.
3. **Call `ba mcp` over `stdio`:** `srx-agent` communicates strictly over wire boundaries behind `AgentPolicyGate`.
4. **Edit with atomic rollback:** `Psychoscript` applies scene changes inside transactional checkpoints.
5. **Preserve license wall:** Cargo graphs, release bundles, and templates contain zero `GPL-3.0-or-later` artifacts.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,233` GitHub stars, release `v0.7.5`, pushed `2026-12-20`, SPDX `NOASSERTION` (`anomalyco/baku`, `GPL-3.0-or-later`).
* **Rollback speed claim:** Upstream demos report millisecond atomic rollback on failed `Psychoscript` mutations inside warm CPU daemons.
* **Benchmark note:** Sharbh holds no measured `Cycles`/`EEVEE` GPU contention benchmark beside local LLM inference leases (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`GPL-3.0-or-later` contamination risk:** Linking, vendoring, or copying Baku code, crates, or schemas violates Sharbh's `Apache-2.0` core license.
* **Heavy Blender install:** Needs an external headless Blender `5.3` runtime outside Cargo.
* **GPU VRAM contention:** `Cycles`/`EEVEE` workers compete with local LLM inference unless gated by the Resource Lease Broker.
* **Domain specificity:** 3D authoring stays outside Sharbh's core software-engineering kernel.
* **Script capability limits:** Confining `Psychoscript` blocks legacy Python add-ons that some Blender studios need.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.7.5` as of `2026-12-20`; copyleft boundary and GPU OOM contention dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Confined no-ambient-authority `Psychoscript` VM (`1,233` stars, `v0.7.5`); ms atomic rollback; CPU/GPU crash isolation; `ba`/`ba mcp` parity. |
| **Weaknesses** | `GPL-3.0-or-later` copyleft wall; heavy Blender `5.3` runtime; VRAM contention with LLMs; blocks legacy `bpy` add-ons. |
| **Opportunities** | Mirror no-ambient-authority VM + worker crash isolation in clean-room `MIT` Rust (`WASI 0.3` / `srx-agent`) (`FF-DSN-001`). |
| **Threats** | Accidental `GPL-3.0-or-later` linkage into `MIT` Cargo graphs and GPU driver hangs starving local inference. |

### Strategic Takeaways

* **SO:** Invoke user-installed `ba`/`ba mcp` strictly across CLI/`stdio` wire boundaries for 3D teams (`FF-DSN-001`).
* **WO:** Apply the atomic-checkpoint and worker-isolation pattern cleanly inside `MIT` `srx-agent` + `WASI 0.3` (`ADR-0001`, `ADR-0002`).
* **ST:** Gate `Cycles`/`EEVEE` render jobs through the Resource Lease Broker so local LLM inference never OOMs (`ADR-0004`, `ADR-0005`).
* **WT:** Never link, vendor, embed, or copy `GPL-3.0-or-later` Baku code into Sharbh's `MIT` workspace (`ADR-0006`, `ADR-0007`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Baku` (`GPL-3.0` `Interop`) | Raw Blender `bpy` Python | `Sharbh` Clean-Room (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `GPL-3.0-or-later` (external) | `GPL-3.0` (Blender) | `MIT` core (`$0`) | Zero copyleft taint |
| **Idle Footprint** | Warm Blender CPU daemon | Cold Blender GUI/CLI | Zero 3D runtime idle | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Local headless Blender | Local Blender install | Full `AirgapLocal` | Local-first |
| **Script Safety** | Confined `Psychoscript` VM | Full OS/FS/net RCE | `WASI 0.3` + `Cedar` | Fail-closed |
| **Sharbh Status** | Wire-only `MCP` `Interop` | Unsafe default | Pattern reused cleanly | Strict `MIT` wall |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **3D Pipeline Eng** | Automate headless `.blend` edits. | Unrestricted `bpy` risks RCE. | Zero; call `ba mcp` externally. | Wire-only + VRAM lease. |
| **Legal / Compliance** | Keep Sharbh strictly `MIT`. | Blender linkage is `GPL-3.0`. | Low; hard process boundary. | Zero copyleft linkage. |
| **ADE Architect** | Protect daemon undo stacks. | Crashes kill editing state. | Zero; clean-room Rust pattern. | Disposable workers. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Wrong binary answers `ba mcp`. | Explicit user binary path. | Pin executable path in `srx-mcp`. |
| **Tampering** | Script breaks `.blend` scene state. | Millisecond atomic rollback. | Verify output checksum before save. |
| **Repudiation** | Disputed automated asset change. | CLI/MCP command transcript. | Emit `VerificationEnvelope` asset hash. |
| **Information Disclosure** | Script tries to read host files. | `Psychoscript` strips FS/net. | Wrap external daemon in OS sandbox. |
| **Denial of Service** | `Cycles` render OOMs shared GPU. | Separate GPU worker process. | Require Resource Lease Broker token. |
| **Elevation of Privilege** | Legacy `bpy` bypasses sandbox. | Disabled in `Psychoscript`. | Refuse raw `bpy` execution paths. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`GPL-3.0` code enters Cargo graph** | Critical | Low | `MIT` license breach | `cargo-deny` / license CI | Reject PR; keep wire-only boundary. |
| **GPU render OOMs local LLM** | High | High | Inference/render crash | Lease Broker alert | Serialize heavy GPU leases. |
| **Blender `5.3` version mismatch** | Medium | Medium | Daemon start failure | Startup probe check | Prompt user for matching runtime. |
| **Broken script mutates `.blend`** | Low | High | Corrupt working scene | VM exception trap | Auto-revert atomic snapshot. |
| **Non-3D user pulls Blender bloat** | Low | Medium | Multi-GB unused install | Optional `Interop` gate | Never bundle Blender in Sharbh. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | 3D technical artists, Blender `5.3` pipeline engineers, and AI asset studios that automate headless `.blend` edits and `Cycles`/`EEVEE` renders. |
| **Positioning & Messaging** | Markets an agent-safe headless Blender daemon (`ba` / `ba mcp`) replacing dangerous unrestricted Python `bpy` with a confined `Psychoscript` JS VM and millisecond rollbacks. |
| **Distribution & Acquisition Channels** | Distributes via `anomalyco/baku` (`1,308` stars, `v0.7.5`), CLI/MCP installation guides, and `Claude`, `Cursor`, and `Codex` `stdio` `MCP` workflows. |
| **Pricing, Packaging & Monetization** | `$0` `GPL-3.0-or-later` open-source daemon (enforced by Blender linkage despite GitHub `NOASSERTION`); requires user-supplied Blender `5.3` and local GPUs. |
| **Sales Motion & Adoption Loop** | Developer-led MCP adoption: 3D operators install Blender `5.3` and `ba`, attach `ba mcp` over `stdio` to coding agents, and run atomic `.blend` edits headless. |
| **Ecosystem, Partnerships & Moats** | Warm CPU `.blend` state retention, separate GPU crash-isolated render workers, no-ambient-authority `Psychoscript` (`D.objects`), and instant snapshot rollback. |
| **Retention, Expansion & Risks** | `GPL-3.0-or-later` copyleft blocks embedding in `MIT` software; confined JS blocks legacy `bpy` add-ons; `Cycles`/`EEVEE` jobs risk GPU VRAM OOM against local LLMs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke user-installed `ba` and `ba mcp` strictly across CLI/`stdio` wire boundaries behind `AgentPolicyGate`, `Cedar`, and the Resource Lease Broker (`FF-DSN-001`, `ADR-0001`, `ADR-0004`–`ADR-0007`).
* **Zero-lock-in land-and-expand path:** Keep multi-GB Blender out of `<50 MB` idle `srxd` (`ADR-0006`). Build analogous safety in `MIT` `srx-agent` with `WASI 0.3` and `Landlock`/microVM workers (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Boundary messaging:** Keep 3D asset tooling optional out-of-process `Interop` so non-3D users stay clean and 3D pipelines get GPU lease arbitration and `VerificationEnvelope` asset hashes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Replaces dangerous arbitrary Python `bpy` runs with a confined, no-ambient-authority VM (`Psychoscript`) and millisecond atomic rollbacks.
* Protects stateful editing daemons and undo stacks from crash-prone GPU rendering workers.

### How Sharbh Outperforms or Uses It

* **Strict `GPL-3.0-or-later` out-of-process `Interop`:** Calls user-installed `ba` / `ba mcp` strictly across CLI/`stdio` `MCP` wire boundaries—never linking, vendoring, embedding, or copying `GPL-3.0-or-later` code into Sharbh's `MIT` workspace (`ADR-0001`, `ADR-0006`, `FF-DSN-001`).
* **Clean-room conceptual adoption:** Applies analogous safety independently with permissive crates: confined `MIT` `WASI 0.3` inside `srx-agent`, OS sandboxing (`Landlock`/microVM), `Cedar` policies, and disposable workers protecting `srxd` (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Brokered GPU leases:** Gates `ba` render calls through Sharbh's Resource Lease Broker so `Cycles`/`EEVEE` workers never OOM local LLM inference or builds (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `GPL-3.0-or-later` code or crate linkage entering Sharbh's `MIT` license boundary.
* No unrestricted Python `bpy` execution carrying ambient filesystem or network privileges.
* No Blender runtime requirement for non-3D workspaces inside `<50 MB` idle `srxd`.

---

## Primary Sources

* [anomalyco/baku GitHub repository](https://github.com/anomalyco/baku)
* [Blender licensing documentation (GPL)](https://www.blender.org/about/license/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
