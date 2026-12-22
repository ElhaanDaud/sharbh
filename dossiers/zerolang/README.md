# Zero (`vercel-labs/zerolang`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [vercel-labs/zerolang](https://github.com/vercel-labs/zerolang)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** TypeScript toolchain for agent-written machine code; machine-readable diagnostics (`zero check --json`, `zero fix --plan --json`, `zero graph --json`, `zero size --json`), capability objects, effect-visible signatures
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zero** (`vercel-labs/zerolang`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vercel-labs/zerolang` | SPDX `Apache-2.0` | release `v0.14.2` | stars `5,894` | pushed `2026-12-21` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `zero` CLI with JSON modes for checks, repair plans, call graphs, and binary size. |
| **TUI** | None | Emits JSON and text diagnostics to `stdout`. |
| **Desktop GUI** | None | No standalone desktop ADE. |
| **IDE** | Partial | Editor workflows consume structured JSON output; ecosystem lags `rust-analyzer`. |
| **Web** | Partial | Docs and site live at `zerolang.ai`; no hosted desktop IDE. |
| **Mobile** | None | No mobile IDE or target runtime. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Machine-first JSON modes:** `zero check --json`, `zero fix --plan --json`, `zero graph --json`, and `zero size --json` expose typed machine output.
* **Repair plan objects:** Diagnostics emit typed repair plans so automated agents apply targeted fixes without prose parse steps.
* **Capability and effect visibility:** Signatures expose explicit capability objects and effect annotations.
* **TypeScript host stack:** The toolchain runs on Node/TypeScript outside Cargo.

---

## Core Concepts and Technical Mechanisms

`Zero` (`vercel-labs/zerolang`, `Apache-2.0`, `v0.14.2`) is an experimental agent-first toolchain built for machine code that agents author and verify.

* **Structured compiler diagnostics:** `zero check --json` returns stable error codes, line positions, and typed repair objects.
* **Planned automated repairs:** `zero fix --plan --json` previews explicit edits before code mutation.
* **Static dependency graphs:** `zero graph --json` outputs structured module and symbol graphs for agent context budgets.
* **Binary size telemetry:** `zero size --json` reports footprint metrics directly to agent loops.
* **Capability objects:** Programs pass explicit capability values instead of ambient global authority.
* **Effect-visible signatures:** Function signatures expose side effects so agents detect hidden I/O before review.
* **Verification-camp design:** `agentlanguages.dev` classifies `Zero` in the verification camp beside `BAML`.
* **Tiny-binary intent:** Targets compact machine-code outputs with deterministic CLI telemetry.
* **Active community momentum:** Reached `5,894` GitHub stars by `2026-12-21` with rapid `v0.14.2` releases.
* **Permissive `Apache-2.0` license:** Allows clean-room study and optional out-of-process `Interop`.

```mermaid
flowchart LR
  Agent["Coding Agent"] --> Src["Zero Source (Capabilities and Effects)"]
  Src --> Check["zero check --json"]
  Check --> Plan["zero fix --plan --json"]
  Plan --> Agent
  Check --> Graph["zero graph --json and zero size --json"]
  Graph --> Out["Machine Code Output"]
```

---

## Release Notes and Feature Evolution

* **`v0.14.2` (`5,894` stars, pushed `2026-12-21`):** Active `Apache-2.0` toolchain with TypeScript implementation and JSON-first CLI commands.
* **Typed repair-plan loop:** Separates diagnostic checks (`zero check --json`) from proposed mutations (`zero fix --plan --json`).
* **Sharbh intake status (verified `2026-12-22`):** Optional external CLI **`Interop`** target; Track A stays pure Rust (`MIT`) and Track B `Shulni` stays pure Rust (`srx-sn`).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `zero check --json` | CLI cmd | Emits error codes and typed repairs | Compare with `srx-sn` `edit-CAS` JSONL |
| `zero fix --plan --json` | CLI cmd | Outputs planned edits before apply | Maps to `FixKind` safety gate |
| `zero graph --json` | CLI cmd | Prints machine-readable graph | Maps to `srx-index` symbol graph |
| `zero size --json` | CLI cmd | Reports emitted binary size | Compare with `RP2350` static SRAM gate |
| Capability objects | Language | Explicit authority values | Mirrors `Cedar` and `Shulni` effects |

---

## Developer Workflow Analysis

1. **Detect toolchain:** `srx doctor` probes an optional external `zero` binary outside `srxd`.
2. **Generate code:** Agents author source against explicit capability and effect signatures.
3. **Run JSON checks:** `zero check --json` reports stable error codes without fragile regex steps.
4. **Gate repairs:** `zero fix --plan --json` separates mechanical fixes from security-sensitive changes.
5. **Measure footprint:** `zero size --json` checks output size regressions in automated CI loops.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `5,894` GitHub stars, release `v0.14.2`, pushed `2026-12-21`, license `Apache-2.0`.
* **Host runtime:** TypeScript toolchain (`vercel-labs/zerolang`).
* **Benchmark note:** Sharbh holds no head-to-head latency, RSS, or binary-size benchmark of `Zero` versus `Shulni` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Pre-`1.0` churn:** `v0.14.2` moves fast and lacks long-term ABI stability for core ADE crates.
* **TypeScript runtime weight:** Node/TypeScript toolchain adds external runtime overhead outside pure Rust.
* **No first-class PQC opacity:** Does not enforce `SN-INV-01` affine `Secret<T>` handles or `RP2350` `McuStaticVault`.
* **No MCU static-SRAM gate:** Lacks `Shulni`'s strict ISO C11 backend and `<= 256 KiB` Cortex-M33 target.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.14.2` as of `2026-12-22`; pre-`1.0` churn dominates risk.

---

## Architectural Trade-offs and Limitations

* **Structured JSON vs. human IDE ergonomics:** JSON repair plans serve agents well, yet editor tooling lags `rust-analyzer`.
* **External Node dependency:** Conflicts with Sharbh's Misery Floor (`<= 32 MiB` idle RSS on Raspberry Pi Zero 2 W).
* **No UI co-design:** Ships no Misery Floor GUI toolkit equivalent to `Prangri` (`pg`).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong community traction (`5,894` stars, `v0.14.2`); `Apache-2.0`; structured JSON repair plans, graphs, and size reports; explicit capabilities. |
| **Weaknesses** | Pre-`1.0` churn; TypeScript toolchain host; no `RP2350` static-SRAM C11 backend; no `SN-INV-01` PQC opacity. |
| **Opportunities** | Inform `Shulni`'s `edit-CAS` repair-plan schema (`G15`) and binary-size telemetry (`G4`/`G5`). |
| **Threats** | Coupling core ADE workflows to a fast-moving pre-`1.0` external TypeScript compiler. |

### Strategic Takeaways

* **SO:** Study `zero check --json` and `zero fix --plan --json` to sharpen `Shulni` `edit-CAS` diagnostics (`G15`, `ADR-0009`).
* **WO:** Keep `Zero` out-of-process behind `srx doctor` and `srx-verify` so `srxd` stays pure Rust (`MIT`).
* **ST:** Gate every automated repair plan through `FixKind` approval rules and `Cedar` policy (`ADR-0010`).
* **WT:** Never embed Node/TypeScript toolchains inside Track A or Track B runtime binaries.

---

## Competitive Positioning and TCO

| Dimension | `Zero` (`Apache-2.0` `Interop`) | `Shulni` (`MIT` Track B) | `Sharbh` Track A (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `MIT` (`$0`) | `MIT` (`$0`) | Clean `MIT` core |
| **Host Toolchain** | TypeScript / Node | Pure Rust (`srx-sn`) | Pure Rust (`1.100.x`) | Zero Node/Python |
| **Diagnostics** | JSON + repair plans | Hash-free JSONL + `edit-CAS` | Typed CLI/MCP JSON | Zero-regex repair |
| **PQC Opacity** | None documented | `SN-INV-01` `Secret<T>` | `srx-pqc-sys` (`ADR-0010`) | First-class PQC |
| **MCU / Misery Floor** | `Unmeasured` | Strict ISO C11 + `RP2350` | `<= 32 MiB` SBC goal | Pi Zero 2 W floor |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Harness Engineer** | Parse deterministic compiler repairs. | Prose errors waste tokens. | Low via CLI JSON. | `edit-CAS` JSONL + `@fn:k`. |
| **Systems Architect** | Enforce explicit capabilities. | Ambient authority leaks. | High to rewrite app. | `Cedar` + `Shulni` effects. |
| **Embedded Developer** | Fit tight RAM and power budgets. | TypeScript host is heavy. | Low; keep out-of-process. | Pure Rust + ISO C11. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Fake `zero` binary on `PATH`. | Absolute-path check in `srx doctor`. | Add SHA-256 toolchain pin. |
| **Tampering** | Unsafe repair plan weakens policy. | Preview via `zero fix --plan --json`. | Require human gate on policy edits. |
| **Repudiation** | Disputed automated repair step. | Structured JSON plan record. | Store signed receipt in `srx-store`. |
| **Information Disclosure** | Diagnostic output leaks secret values. | External sandbox scope. | Scrub with `K-INV-12` prefix filter. |
| **Denial of Service** | Slow check or large graph stalls loop. | External timeout limits. | Cap stdout bytes and CPU time. |
| **Elevation of Privilege** | Generated binary bypasses sandbox. | Run outputs in `srx-sandbox`. | Enforce zero default network egress. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Pre-`1.0` JSON schema break** | Medium | High | Parser mismatch | Schema version check | Fail closed and upgrade pin. |
| **Auto-fix alters semantics** | High | Medium | Silent regression | Blind `srx-oracle` suite | Roll back patch lease. |
| **Missing Node runtime** | Low | Medium | CLI probe fails | `srx doctor` check | Mark `Zero` unavailable. |
| **Unbounded graph dump** | Low | Medium | Context overflow | Byte cap on `stdout` | Truncate with summary flag. |
| **External compile timeout** | Medium | Low | Worker stall | Hard wall-clock kill | Report timeout and release slot. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent-harness engineers, TypeScript platform teams, and systems architects seeking machine-readable compiler checks and repair plans. |
| **Positioning & Messaging** | Markets an agent-first language with typed JSON diagnostics (`zero check --json`), repair plans (`zero fix --plan --json`), call graphs, and size reports. |
| **Distribution & Acquisition Channels** | Distributed as open-source CLI via `vercel-labs/zerolang` (`5,894` stars, `v0.14.2`, pushed `2026-12-21`), `zerolang.ai`, and `agentlanguages.dev`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source package (`$0`). Commercial tiers, Vercel-hosted plans, and revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Strong bottom-up PLG distribution amplified by Vercel brand reach, zero-regex JSON agent loops, and rapid `v0.14.2` release velocity. |
| **Ecosystem, Partnerships & Moats** | Backed by Vercel Labs ecosystem reach and verification-camp visibility beside `BAML`; pre-`1.0` churn weakens long-term lock-in. |
| **Retention, Expansion & Risks** | Node/TypeScript host overhead breaches Misery Floor targets (`<= 32 MiB` SBC RSS), and missing `RP2350`/PQC proofs block regulated targets. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Expose `zero` as an optional external `Interop` target probed by `srx doctor`, keeping Node and TypeScript completely outside `srxd` and `MIT` core binaries.
* **Zero-lock-in land-and-expand path:** Teams using `zero check --json` adopt Sharbh Track A (`srx-verify`, `srx-oracle`, `Cedar`) on mainstream repos, then expand into pure-Rust Track B `Shulni` (`srx-sn`) for `edit-CAS` JSONL (`G15`) and `RP2350` ISO C11 output.
* **Boundary messaging:** Gate automated repair plans behind `FixKind` approvals and human sign-off on policy or signature changes, and pair structured diagnostics with `SN-INV-01` PQC opacity (`ADR-0009`, `ADR-0010`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Popularizes structured, machine-readable compiler diagnostics (`--json`), typed repair plans (`--plan`), call graphs, and binary-size reports.
* Keeps capabilities and side effects visible inside function signatures for automated agents.
* Ships under the permissive `Apache-2.0` license with strong community momentum (`5,894` stars, `v0.14.2`).

### How Sharbh Outperforms or Uses It

* **External `Interop` target:** `srx doctor` detects `zero` optionally; Sharbh never bundles TypeScript toolchains inside `MIT` core binaries (`ADR-0009`).
* **Co-designed Track B (`Shulni`):** `srx-sn` pairs machine-readable hash-free JSONL diagnostics and `edit-CAS` `@fn:k` atomic batches (`G15`) with strict ISO C11 emission, `RP2350` static SRAM limits, `Prangri` UI co-design, and `SN-INV-01` PQC opacity (`ADR-0009`, `ADR-0010`).
* **Mainstream verification:** Track A applies structured diagnostics and blind holdout verification to existing `Rust`, `C`, `Python`, and `TS` repositories via `srx-verify` and `srx-oracle`.

### Structural Weaknesses Sharbh Refuses to Inherit

* No Node or TypeScript runtime inside `srxd`, `srx-sn`, or embedded targets.
* No auto-apply repair plans without `FixKind` classification and human approval for security or signature changes.
* No omission of first-class PQC secret opacity or MCU static-memory gates.

---

## Primary Sources

* [vercel-labs/zerolang GitHub repository](https://github.com/vercel-labs/zerolang)
* [Zero language site](https://zerolang.ai/)
* [agentlanguages.dev catalog](https://agentlanguages.dev/)

---

## Cross-References

* [Blood Dossier](../blood/README.md), [Fire Dossier](../fire/README.md), [Rattle Dossier](../rattle/README.md), [X07 Dossier](../x07/README.md), [Edict Dossier](../edict/README.md), [ilo Dossier](../ilo/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
