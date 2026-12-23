# NERD (`Nerd-Lang/nerd-lang-core`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [Nerd-Lang/nerd-lang-core](https://github.com/Nerd-Lang/nerd-lang-core)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** C intermediate language core built for machine authorship, explicit declarative context, minimal token waste, and MCP tool integration
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **NERD** (`Nerd-Lang/nerd-lang-core`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Nerd-Lang/nerd-lang-core` | SPDX `Apache-2.0` | release `v0.1.4` | stars `175` | pushed `2026-01-24` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | C compiler core binary invoked from terminal or agent tools. |
| **TUI** | None | No standalone terminal UI. |
| **Desktop GUI** | None | No desktop ADE. |
| **IDE** | Partial | MCP-oriented tool workflows rather than full LSP suite. |
| **Web** | Partial | Project overview hosted at `nerd-lang.org`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Machine-authored intermediate language:** Targets low-ambiguity syntax designed for LLMs to generate and humans to audit.
* **C implementation core:** Zero VM overhead, though raw C compiler internals demand strict memory-safety review.
* **MCP integration posture:** Emphasizes native tool discovery, auth, and error hooks.
* **Low recent velocity:** Last push recorded on `2026-01-24` (`v0.1.4`).

---

## Core Concepts and Technical Mechanisms

`NERD` (`Nerd-Lang/nerd-lang-core`, `Apache-2.0`, `v0.1.4`) acts as an intermediate language authored in C specifically for machine code generation.

* **Token-efficient word syntax:** `Nerd-Lang/nerd-lang-core` replaces punctuation symbols with English keywords (`fn`, `ret`, `done`, `out`, `plus`, `eq`, `mod`) to reduce LLM tokenizer waste.
* **Native CLI workflow:** The `./nerd` binary executes `.nerd` scripts directly with `run` or compiles programs with `compile` into `LLVM IR`.
* **Native binary toolchain:** Ahead-of-time builds lower emitted `LLVM IR` (`program.ll`) into native executables through external `clang` optimization passes.
* **Explicit block delimiters:** Line-delimited statements close control structures with explicit `done` markers across `if`, `repeat`, and `while` blocks.
* **C implementation core:** The `nerd-lang-core` compiler runs natively in C with zero Python or Node VM runtime overhead.
* **MCP-oriented tool model:** Language design targets declarative `MCP` tool discovery, authentication hooks, and structured error recovery with less glue code.
* **Parser memory-safety surface:** A raw C parser that reads untrusted LLM-generated `.nerd` input lacks Rust borrow-checker guarantees and requires `ASan` or `UBSan` checks.
* **Static cadence signal:** Upstream `v0.1.4` (`Apache-2.0`) shows no commits since `2026-01-24`, which raises unpatched dependency risk.
* **Sandboxed `Interop` boundary:** Sharbh discovers external `NERD` installs via `srx doctor`, isolates execution inside `srx-sandbox`, and records artifact hashes in `srx-store`.
* **Trinity Rust frontend (`Shulni`):** Sharbh keeps `.sn` parsing and EBNF validation inside `#![forbid(unsafe_code)]` Rust (`srx-sn`) and emits `UBSan`-verified ISO C11 (`ADR-0009`).
* **Security and MCU gaps:** Unlike `Shulni`, `NERD` omits `SN-INV-01` PQC typed-secret handles (`srx-pqc-sys`, `ADR-0010`) and `RP2350` static SRAM proofs.

```mermaid
flowchart LR
  Agent["Coding Agent"] --> Il["NERD Intermediate Source"]
  Il --> Core["nerd-lang-core (C)"]
  Core --> Out["Generated Target Output"]
```

---

## Release Notes and Feature Evolution

* **`v0.1.4` (`175` stars, pushed `2026-01-24`):** Early `Apache-2.0` C core release with no pushes verified since January 2026.
* **Sharbh intake status (verified `2026-12-22`):** Optional external **`Interop`** reference; Sharbh keeps `srx-sn` in `#![forbid(unsafe_code)]` Rust with strict ISO C11 output.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Concept | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Machine-first syntax | Language | Explicit low-ambiguity forms | Compare with `Shulni` canonical `.sn` |
| C core binary | Runtime | Native executable, zero VM | Sharbh emits C11 from pure Rust |
| MCP tool model | Integration | Declarative tool wiring | Handled by `srx-mcp` (`ADR-0008`) |

---

## Developer Workflow Analysis

1. **Discover binary:** Run `srx doctor` to check optional external `NERD` installs.
2. **Author intermediate code:** Agents emit explicit syntax stripped of framework magic.
3. **Compile via C core:** Invoke the external compiler inside `srx-sandbox`.
4. **Audit output:** Review generated artifacts before promotion.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `175` GitHub stars, release `v0.1.4`, pushed `2026-01-24`, license `Apache-2.0`.
* **Runtime benchmarks:** Compile latency, memory safety fuzz runs, and binary sizes are `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **C memory-safety risk:** A parser and compiler in raw C that reads untrusted LLM input invites memory-corruption bugs.
* **Stale commit cadence:** Eleven months without pushes (`2026-01-24` to `2026-12-22`) signals high maintenance risk.
* **No PQC opacity:** Lacks `SN-INV-01` typed-secret handles or entropy health checks.
* **No MCU static-SRAM proof:** No `RP2350` `<= 256 KiB` static allocation contract verified.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.1.4` as of `2026-12-22`; raw C parser risk dominates.

---

## Architectural Trade-offs and Limitations

* **Zero-VM C core vs. memory safety:** Avoids Node/Python bloat yet sacrifices Rust's compile-time memory guarantees.
* **Intermediate-layer indirection:** Adds another language beside host Rust and final targets.
* **No UI toolkit co-design:** Offers no equivalent to `Prangri` (`pg`).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero-VM C core; `Apache-2.0`; `175` stars; explicit machine-first syntax without hidden magic. |
| **Weaknesses** | Raw C compiler parses untrusted agent output; quiet since `2026-01-24` (`v0.1.4`); no PQC or MCU floor. |
| **Opportunities** | Validate `Shulni`'s decision to keep compiler frontend in `#![forbid(unsafe_code)]` Rust and emit strict ISO C11. |
| **Threats** | Memory-safety vulnerabilities and unmaintained upstream dependencies. |

### Strategic Takeaways

* **SO:** Keep `Shulni`'s compiler frontend memory-safe in pure Rust and achieve zero-VM portability via emitted strict ISO C11 (`ADR-0009`).
* **WO:** Centralize MCP discovery and auth inside `srx-mcp` and `AgentPolicyGate` instead of a C IL.
* **ST:** Sandbox any optional external `NERD` binary inside `srx-sandbox`.
* **WT:** Never link raw C compiler parsers directly into `srxd`.

---

## Competitive Positioning and TCO

| Dimension | `NERD` (`Apache-2.0` `Interop`) | `Shulni` (`MIT` Track B) | `Sharbh` Track A (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `MIT` (`$0`) | `MIT` (`$0`) | Clean `MIT` core |
| **Compiler Safety** | Raw C | `#![forbid(unsafe_code)]` Rust | Safe Rust (`1.100.x`) | Memory-safe parser |
| **Output Target** | Intermediate target | Strict ISO C11 (`G8`/`G9`) | Native Rust binaries | 3-OS + MCU |
| **Maintenance** | Quiet (`2026-01-24`) | Active Trinity submodule | Active ADE workspace | High velocity |
| **PQC / MCU** | None documented | `SN-INV-01` + `RP2350` | `srx-pqc-sys` (`ADR-0010`) | First-class PQC |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Systems Builder** | Cut framework magic in outputs. | Hidden conventions confuse LLMs. | Medium lock-in to custom IL. | Explicit `.sn` + EBNF. |
| **Security Engineer** | Block parser memory bugs. | C parsers risk UB/overflows. | Low; keep out-of-process. | Safe Rust `srx-sn`. |
| **Embedded Lead** | Target zero-VM hardware. | Unverified C IL runtime. | Low; stay on ISO C11. | `G8`/`G9` C11 output. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered external compiler binary. | `srx doctor` path check. | Add SHA-256 verification. |
| **Tampering** | Parser memory corruption on input. | External process isolation. | Prefer memory-safe Rust `srx-sn`. |
| **Repudiation** | Missing build provenance. | External logs. | Record artifact hashes in `srx-store`. |
| **Information Disclosure** | Heap over-read exposes secrets. | Sandbox isolation. | Never pass raw secrets to C IL. |
| **Denial of Service** | Malformed input crashes/hangs C core. | Process timeouts. | Bound input bytes and memory. |
| **Elevation of Privilege** | RCE via C parser bug. | `srx-sandbox` confinement. | Keep zero network and minimal FS. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **C parser memory bug** | Critical | Medium | Sandbox process crash/RCE | ASan/UBSan + sandbox | Kill sandboxed worker. |
| **Upstream abandonment** | Medium | High | Unpatched defects | Push-date audit | Keep external `Interop` only. |
| **Missing MCP compatibility** | Low | Medium | Tool bridge fails | Schema probe | Route through `srx-mcp`. |
| **Compiler flag drift** | Low | Medium | Build failure | Smoke check | Pin CLI version externally. |
| **No ARM64/MCU codegen** | Medium | Medium | Target gap | Target probe | Use `Shulni` ISO C11. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent systems builders and embedded engineers who want zero-VM, explicit intermediate code stripped of implicit framework magic. |
| **Positioning & Messaging** | Markets a C intermediate language core for machine authorship with minimal token waste and declarative MCP tool hooks. |
| **Distribution & Acquisition Channels** | Distributed as open-source C core at `Nerd-Lang/nerd-lang-core` (`175` stars, `v0.1.4`, pushed `2026-01-24`) and `nerd-lang.org`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source package (`$0`). Enterprise licensing, support plans, and revenue are `Undisclosed` (none verified). |
| **Sales Motion & Adoption Loop** | Bottom-up self-serve CLI download and developer experimentation; no enterprise sales funnel or compliance pack verified. |
| **Ecosystem, Partnerships & Moats** | Early MCP-aware framing and lightweight zero-VM footprint; moat is eroded by eleven months without upstream commits. |
| **Retention, Expansion & Risks** | Raw C parser memory-safety risk on untrusted LLM input, stale `2026-01-24` cadence, and missing `RP2350`/PQC proofs block production adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Keep `NERD` strictly as an optional external CLI `Interop` tool discovered by `srx doctor` and confined inside `srx-sandbox`.
* **Zero-lock-in land-and-expand path:** Teams seeking zero-VM portability transition to `Shulni` (`srx-sn`), which keeps the parser memory-safe in `#![forbid(unsafe_code)]` Rust and emits UBSan-verified ISO C11 (`G8`, `G9`) under `MIT` core.
* **Boundary messaging:** Route MCP auth and tool discovery through `srx-mcp` (`ADR-0008`) and `AgentPolicyGate`, and never link raw C compiler parsers inside `srxd` (`ADR-0009`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Recognizes that removal of hidden framework magic and VM bloat helps LLMs emit deterministic systems code.
* Targets small native footprints under the permissive `Apache-2.0` license (`175` stars).
* Surfaces native MCP integration as a first-class ergonomics question.

### How Sharbh Outperforms or Uses It

* **External `Interop` reference:** Keeps `NERD` strictly outside Track A and Track B runtime links (`ADR-0009`).
* **Safer pure-Rust architecture:** `Shulni` (`srx-sn`) implements the frontend and checker in `#![forbid(unsafe_code)]` Rust and emits strict, UBSan-verified ISO C11 for 3-OS host and `RP2350` MCU targets, plus `SN-INV-01` PQC opacity (`ADR-0010`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No raw C compiler frontends inside `srxd`.
* No reliance on an upstream repo quiet since `2026-01-24`.
* No coupling of MCP transport directly into a core language compiler.

---

## Primary Sources

* [Nerd-Lang/nerd-lang-core GitHub repository](https://github.com/Nerd-Lang/nerd-lang-core)
* [Nerd-Lang/nerd-lang-core Releases](https://github.com/Nerd-Lang/nerd-lang-core/releases)
* [Nerd-Lang/nerd-lang-core Issues](https://github.com/Nerd-Lang/nerd-lang-core/issues)
* [NERD language site](https://nerd-lang.org/)

---

## Cross-References

* [Zero Dossier](../zerolang/README.md), [X07 Dossier](../x07/README.md), [Codong Dossier](../codong/README.md), [Blood Dossier](../blood/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
