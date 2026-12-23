# Codong (`brettinhere/Codong`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [brettinhere/Codong](https://github.com/brettinhere/Codong)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Go compiler for an AI-native language with one canonical form per construct so AI writes and humans review
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Codong** (`brettinhere/Codong`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `brettinhere/Codong` | SPDX `MIT` | release `v0.1.3` | stars `75` | pushed `2026-04-12` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Go compiler CLI built for AI-authored, human-reviewed source files. |
| **TUI** | None | No standalone terminal UI. |
| **Desktop GUI** | None | No desktop ADE. |
| **IDE** | None | Limited editor tooling outside standard Go CLI invocations. |
| **Web** | None | No hosted IDE verified. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **One canonical form:** Rejects alternate syntax spellings so agents stop style swings across equivalent idioms.
* **AI-writes / human-reviews posture:** Keeps readable text source rather than textless JSON ASTs.
* **Go compiler toolchain:** Builds natively with Go outside Cargo.
* **Quiet since April 2026:** Last push recorded on `2026-04-12` (`v0.1.3`).

---

## Core Concepts and Technical Mechanisms

`Codong` (`brettinhere/Codong`, `MIT`, `v0.1.3`) is a Go-based AI-native language built around one strict rule: one correct way to write every construct.

* **Single Canonical Form:** Enforces one valid syntax per construct in `brettinhere/Codong` (`v0.1.3`) so agents stop style swings across equivalent idioms.
* **Zero Redundant Spellings:** Removes alternate loop, layout, and declaration variants to shrink the `LLM` token search space at generation time.
* **Human-Readable Text Source:** Preserves plain text files instead of textless `JSON` `AST` representations so human reviewers audit `Git` diffs directly.
* **Deterministic Diff Surface:** Eliminates formatting churn across agent edits because the compiler rejects non-canonical constructs early.
* **Go Compiler Toolchain:** Compiles `codong` binaries natively with the `Go` toolchain outside `Cargo` and pure-Rust workspace graphs.
* **Optional CLI Discovery:** Probes an external `codong` binary on `PATH` through `srx doctor` and isolates runs inside `srx-sandbox`.
* **Permissive `MIT` Reference:** Ships under `MIT` (`$0`), and allows clean-room architectural study without copyleft or proprietary license contamination.
* **Syntax-Only Boundary:** Validates surface grammar rules without static effect rows (`! {Io, Timer, PqcKem}`) or `SN-IR-02` recursion bans.
* **No Embedded or PQC Target:** Relies on a garbage-collected `Go` runtime and lacks `#![no_std]` `RP2350` (`Cortex-M33`) targets or `SN-INV-01` `Secret<T>` opacity.
* **Alignment with `Shulni` (`srx-sn`):** Mirrors `.sn` single-form rules in `fmt --check`, `llguidance` grammar constraints, and `edit-CAS` reviewable source diffs.
* **Forbidden-Keyword Parallel:** Echoes `Shulni` bans on ambiguous control keywords (`async`, `await`, `unsafe`, `macro`, `dyn`, `yield`, `goto`, `setjmp`) per `ADR-0009`.

```mermaid
flowchart LR
  Agent["Coding Agent"] --> Src["Codong Canonical Source"]
  Src --> Comp["Codong Go Compiler"]
  Comp --> Review["Human Diff Review"]
  Comp --> Out["Executable Output"]
```

---

## Release Notes and Feature Evolution

* **`v0.1.3` (`75` stars, pushed `2026-04-12`):** Early `MIT` Go prototype with single canonical syntax forms.
* **Maintenance status:** No verified pushes between `2026-04-12` and `2026-12-22`.
* **Sharbh intake status (verified `2026-12-22`):** Optional external **`Interop`** reference; Sharbh keeps `Shulni` (`srx-sn`) in pure Rust (`MIT`).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Concept | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| One canonical syntax | Language | Rejects redundant spellings | Mirrors `Shulni` `fmt --check` |
| Readable text source | Review | Git-diffable code | Mirrors `.sn` + `edit-CAS` |
| Go compiler host | Toolchain | External Go binary | Sharbh uses pure Rust (`srx-sn`) |

---

## Developer Workflow Analysis

1. **Discover CLI:** `srx doctor` probes an optional external `codong` binary.
2. **Generate canonical code:** Agents follow strict single-form syntax rules.
3. **Compile and check:** Go compiler rejects non-canonical constructs early.
4. **Human review:** Developers inspect uniform diffs without formatting noise.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `75` GitHub stars, release `v0.1.3`, pushed `2026-04-12`, license `MIT`.
* **Benchmarks:** Token counts, compile latency, and runtime RSS are `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Early `v0.1.3` maturity:** Small stdlib, no debugger suite, and quiet commit history since `2026-04-12`.
* **Go runtime dependency:** Adds a Go toolchain outside Cargo and lacks zero-alloc `#![no_std]` MCU targets.
* **No PQC opacity:** Does not provide `SN-INV-01` affine `Secret<T>` handles or `RP2350` static SRAM vaults.
* **No effect system documented:** Syntax rules alone do not stop ambient I/O or effectful recursion.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.1.3` as of `2026-12-22`.

---

## Architectural Trade-offs and Limitations

* **Canonical readability vs. systems depth:** Solves surface ambiguity yet omits algebraic effects, `edit-CAS`, MCU emission, and PQC safety.
* **Go toolchain vs. Misery Floor:** Go runtime binaries carry garbage-collection and footprint overhead unsuitable for `RP2350` Cortex-M33 (`<= 256 KiB` static SRAM).
* **No UI co-design:** Ships no Misery Floor GUI toolkit equivalent to `Prangri`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` license; `75` stars; preserves human reviewability through one canonical form per construct. |
| **Weaknesses** | Pre-`1.0` (`v0.1.3`); quiet since `2026-04-12`; Go host toolchain; lacks effects, MCU target, and PQC opacity. |
| **Opportunities** | Validate `Shulni`'s single-canonical-form formatter and forbidden-keyword design (`G2`, `G15`). |
| **Threats** | Syntax uniformity alone misses semantic, effect, and cryptographic bugs. |

### Strategic Takeaways

* **SO:** Keep `Shulni`'s single canonical formatter (`fmt --check`) and forbidden-keyword ban (`async`, `await`, `unsafe`, `macro`, `dyn`, `yield`, `goto`, `setjmp`).
* **WO:** Add static effect rows (`! {Io, Timer, PqcKem}`), `SN-IR-02` recursion bans, and `RP2350` static-SRAM gates on top of canonical syntax.
* **ST:** Isolate any external `Codong` CLI behind `srx-sandbox`.
* **WT:** Do not pull Go runtime toolchains into Track A or Track B core crates.

---

## Competitive Positioning and TCO

| Dimension | `Codong` (`MIT` `Interop`) | `Shulni` (`MIT` Track B) | `Sharbh` Track A (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` (`$0`) | Clean `MIT` core |
| **Host Toolchain** | Go | Pure Rust (`srx-sn`) | Pure Rust (`1.100.x`) | Zero Go/Node |
| **Canonical Syntax** | One form per construct | Canonical `fmt --check` | `rustfmt` enforced | Zero style drift |
| **Effects & Contracts** | Not primary focus | `! {Effects}` + `requires`/`ensures` | `Cedar` + `srx-verify` | Static guarantees |
| **PQC / MCU** | None documented | `SN-INV-01` + `RP2350` | `srx-pqc-sys` (`ADR-0010`) | First-class PQC |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Reviewing Lead** | Audit AI diffs fast. | Style churn hides logic bugs. | High to port existing repo. | Canonical `.sn` + `fmt`. |
| **Systems Architect** | Bound RAM and effects. | Canonical syntax lacks proofs. | Low; keep out-of-process. | `Shulni` C11 + `RP2350`. |
| **Language Researcher** | Compare single-form grammars. | Sparse empirical data. | Zero; read-only study. | `G2` 3-arm benchmark. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Spoofed `codong` binary on `PATH`. | Explicit binary discovery. | Add SHA-256 pin check. |
| **Tampering** | Canonical code still carries logic bug. | Compiler syntax gates. | Require blind `srx-oracle` suite. |
| **Repudiation** | Disputed generated code origin. | Git commit metadata. | Record signed digest in `srx-store`. |
| **Information Disclosure** | Code leaks secret values in logs. | None in syntax layer. | Enforce `SN-INV-01` + `K-INV-12`. |
| **Denial of Service** | Unbounded recursion or alloc. | External process caps. | Ban effectful recursion (`SN-IR-02`). |
| **Elevation of Privilege** | Ambient I/O inside generated app. | Run in `srx-sandbox`. | Enforce explicit effect rows. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Syntax-only false confidence** | High | High | Semantic bug merges | `srx-oracle` holdout tests | Pair syntax with effects and contracts. |
| **Upstream inactivity** | Low | High | Unfixed compiler bugs | Push-date audit | Keep external `Interop` only. |
| **Go toolchain absent** | Low | Medium | CLI probe fails | `srx doctor` check | Skip optional target. |
| **No MCU target** | Medium | High | Cannot hit `RP2350` | Target matrix check | Emit strict ISO C11 via `Shulni`. |
| **Missing PQC guard** | High | Medium | Secret leaked via log/eq | `SN-INV-01` check | Keep secrets behind `Secret<T>`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Go developers, reviewing tech leads, and language researchers who audit AI-authored diffs and want uniform syntax. |
| **Positioning & Messaging** | Markets one canonical form per construct so coding agents write predictable Go-compiled source that humans review quickly. |
| **Distribution & Acquisition Channels** | Distributed as open-source Go CLI at `brettinhere/Codong` (`75` stars, `v0.1.3`) and listed on `agentlanguages.dev`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source package (`$0`). Commercial tiers, enterprise support, and revenue are `Undisclosed` (none verified). |
| **Sales Motion & Adoption Loop** | Self-serve bottom-up developer trial via Go toolchain install. No enterprise sales motion, SSO, or compliance gate exists. |
| **Ecosystem, Partnerships & Moats** | Relies on Go standard tooling and readable Git diffs. Weak moat due to small community and zero pushes since `2026-04-12`. |
| **Retention, Expansion & Risks** | Quiet commit history since April 2026, missing effect rows, lack of `RP2350` targets, and zero PQC opacity limit adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Position `Codong` strictly as an optional external CLI `Interop` reference discovered by `srx doctor` and isolated inside `srx-sandbox`.
* **Zero-lock-in land-and-expand path:** Let teams study single-form canonical syntax with `Codong`, then expand into `Shulni` (`srx-sn`) for `fmt --check`, `! {Effects}` rows, `edit-CAS` leases, and `RP2350` ISO C11 output under `MIT` core.
* **Boundary messaging:** Keep Go garbage-collected runtimes outside Track A and Track B binaries (`ADR-0009`), and never treat canonical syntax alone as a substitute for effect or `SN-INV-01` PQC guarantees (`ADR-0010`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Preserves human code-review readability and shrinks LLM style choices to one canonical form per construct.
* Ships under the permissive `MIT` license (`75` stars, `v0.1.3`).
* Aligns closely with Sharbh's preference for deterministic, low-ambiguity source code.

### How Sharbh Outperforms or Uses It

* **External `Interop` reference:** Keeps `Codong` outside Track A and Track B runtime dependencies (`ADR-0009`).
* **Full-stack Track B (`Shulni`):** Extends single-canonical-form formatting with typed algebraic effects (`! {Io, Timer, PqcKem}`), `SN-IR-02` recursion bans, `SN-INV-01` PQC opacity (`ADR-0010`), `edit-CAS` leases (`G15`), strict ISO C11 emission (`G8`/`G9`), `RP2350` static SRAM limits, and `Prangri` UI co-design.

### Structural Weaknesses Sharbh Refuses to Inherit

* No Go garbage-collected toolchain inside embedded or low-RSS core binaries.
* No syntax-only guarantee that omits static effect rows, memory caps, and cryptographic opacity.
* No dependency on an inactive `v0.1.3` prototype inside core ADE paths.

---

## Primary Sources

* [brettinhere/Codong GitHub repository](https://github.com/brettinhere/Codong)
* [brettinhere/Codong Releases (`v0.1.3`)](https://github.com/brettinhere/Codong/releases)
* [brettinhere/Codong README](https://github.com/brettinhere/Codong/blob/main/README.md)
* [agentlanguages.dev catalog](https://agentlanguages.dev/)

---

## Cross-References

* [Zero Dossier](../zerolang/README.md), [X07 Dossier](../x07/README.md), [Edict Dossier](../edict/README.md), [ilo Dossier](../ilo/README.md), [NERD Dossier](../nerd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
