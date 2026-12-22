# ilo (`ilo-lang/ilo`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [ilo-lang/ilo](https://github.com/ilo-lang/ilo)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust compiler for a token-minimal language with short fixed aliases tuned against measured token costs and agent-session failure logs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ilo** (`ilo-lang/ilo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ilo-lang/ilo` | SPDX `MIT` | release `v2.0.0` | stars `16` | pushed `2026-12-20` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Rust compiler CLI built for agent-authored token-minimal programs. |
| **TUI** | None | No standalone terminal UI. |
| **Desktop GUI** | None | No desktop ADE. |
| **IDE** | None | Minimal editor tooling outside CLI loops. |
| **Web** | Partial | Documentation and comparisons live at `ilo-lang.ai`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Measured token-budget discipline:** Language changes test against actual BPE token costs rather than intuition.
* **Short fixed builtin aliases:** Compresses common operations into predictable short tokens.
* **Failure-as-bug loop:** Treats recurring agent-session errors as compiler or language design defects.
* **Rust toolchain:** Compiles as a pure Rust binary with permissive `MIT` licensing.

---

## Core Concepts and Technical Mechanisms

`ilo` (`ilo-lang/ilo`, `MIT`, `v2.0.0`) is a token-minimal language in Rust that tunes syntax directly against measured LLM token costs and session failures.

* **Token-cost regression mindset:** Measures token count deltas on every syntax change.
* **Fixed short aliases:** Reduces boilerplate token output across repetitive agent code.
* **Agent-session telemetry:** Logs where agents stumble and updates language rules to remove those traps.
* **Pure Rust compiler:** Aligns with Sharbh's Rust posture and avoids Python/Node overhead.
* **Active `v2.0.0` milestone:** Pushed `2026-12-20` with permissive `MIT` license.
* **Syntactic-camp peer:** Cataloged beside `X07` and `Edict` on `agentlanguages.dev`.

```mermaid
flowchart LR
  Agent["Coding Agent"] --> Src["ilo Token-Minimal Source"]
  Src --> Comp["ilo Rust Compiler"]
  Comp --> Eval["Token Cost and Failure Telemetry"]
  Eval --> Tune["Language Rule Refinements"]
  Tune --> Src
```

---

## Release Notes and Feature Evolution

* **`v2.0.0` (`16` stars, pushed `2026-12-20`):** Reached `v2.0.0` in Rust with token-minimal syntax and `agentlanguages.dev` landscape notes.
* **Sharbh intake status (verified `2026-12-22`):** External **`Interop`** benchmark reference; informs `Shulni` `G2` 3-arm benchmark and `G15` token caps.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Concept | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Short builtin aliases | Syntax | Fixed minimal token forms | Compare against `Shulni` `<= 2,000`-token index |
| Token cost measure | Eval | Tracks token delta per change | Mirrors `Shulni` `estimate_token_count` (`G15`) |
| Failure-as-bug policy | Process | Converts agent errors to spec fixes | Mirrors `Shulni` `G2` 3-arm benchmark |

---

## Developer Workflow Analysis

1. **Prompt agent:** Supply compact `ilo` vocabulary rules inside tight context budgets.
2. **Generate compact source:** Agent writes minimal-token code with fixed short aliases.
3. **Compile and log failures:** Rust compiler checks output and records failure classes.
4. **Measure token cost:** Compare generated token count against baseline languages.
5. **Feed back defects:** Turn repeated agent mistakes into clearer rules or diagnostics.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `16` GitHub stars, release `v2.0.0`, pushed `2026-12-20`, license `MIT`.
* **Token savings:** Comparative BPE token-count benchmarks versus `Rust` or `Shulni` are `Unmeasured` by Sharbh.
* **Execution speed:** Runtime speed versus strict ISO C11 is `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Readability vs. terseness:** Ultra-short aliases can hide security flaws during human review.
* **Novel syntax OOD risk:** Frontier models hold far more pretrain data on `Rust`/`C` than tiny custom aliases.
* **No PQC or MCU floor:** Lacks `SN-INV-01` secret opacity and `RP2350` static-SRAM guarantees.
* **Small adoption base:** `16` stars limits independent review and crate ecosystem depth.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v2.0.0` as of `2026-12-22`.

---

## Architectural Trade-offs and Limitations

* **Token density vs. pretrain prior:** Short aliases save output tokens yet can hurt first-shot accuracy without `llguidance` grammars.
* **Compactness vs. human auditability:** Cryptographic and policy code benefits from explicit names over cryptic abbreviations.
* **No GUI toolkit co-design:** Does not pair with a Misery Floor UI toolkit like `Prangri`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pure Rust compiler; `MIT` license; `v2.0.0` release; disciplined token-cost and agent-failure feedback loop. |
| **Weaknesses** | Small community (`16` stars); terse aliases risk lower human readability and out-of-distribution LLM errors. |
| **Opportunities** | Strengthen `Shulni` `G2` 3-arm benchmark and `G15` token budgets (`<= 2,000`-token stdlib index, `<= 260`-token crypto summary). |
| **Threats** | Excess syntax compression degrades human audit quality on PQC and safety-critical code. |

### Strategic Takeaways

* **SO:** Adopt `ilo`'s failure-as-compiler-bug telemetry loop inside `Shulni` `G2` benchmark evaluation (`ADR-0009`).
* **WO:** Pair compact stdlib summaries (`G15`) with `llguidance` EBNF grammar constraints (`G2`) instead of cryptic keywords.
* **ST:** Preserve explicit, self-describe names for `Secret<T>` and capability effects (`ADR-0010`).
* **WT:** Do not compress away human clarity solely to shave tokens.

---

## Competitive Positioning and TCO

| Dimension | `ilo` (`MIT` `Interop`) | `Shulni` (`MIT` Track B) | `Sharbh` Track A (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` (`$0`) | Clean `MIT` core |
| **Compiler Host** | Pure Rust | Pure Rust (`srx-sn`) | Pure Rust (`1.100.x`) | Pure Rust stack |
| **Token Strategy** | Short fixed aliases | `<= 2,000`-tok index + EBNF | Repo-map + `srx-index` | Bounded + readable |
| **Human Review** | Terse aliases | Canonical `.sn` (STE-like) | Standard Rust | Clear security audit |
| **PQC / MCU** | None documented | `SN-INV-01` + `RP2350` | `srx-pqc-sys` (`ADR-0010`) | First-class PQC |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **LLM Efficiency Researcher** | Cut token bills per task. | Verbose boilerplate wastes tokens. | High to rewrite repo. | `G2` 3-arm benchmark. |
| **Compiler Author** | Fix traps agents hit. | Manual guess-and-check design. | Low; adopt process only. | `edit-CAS` failure logs. |
| **Security Engineer** | Audit agent PRs fast. | Cryptic aliases slow review. | Low; keep explicit names. | Clear `.sn` + `SN-INV-01`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unverified external `ilo` binary. | External CLI path check. | Pin SHA-256 in config. |
| **Tampering** | Terse alias hides logic bug. | Compiler checks + tests. | Pair with blind `srx-oracle` suite. |
| **Repudiation** | Missing record of token/fail run. | Telemetry logs. | Store receipts in `srx-store`. |
| **Information Disclosure** | Session failure logs leak secrets. | External tool scope. | Filter logs with `K-INV-12`. |
| **Denial of Service** | Retry loop explodes token spend. | Budget gates in harness. | Enforce Sharbh cost breakers. |
| **Elevation of Privilege** | Generated code exceeds authority. | Sandbox execution. | Enforce `Cedar` policy wall. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **OOD syntax hallucination** | Medium | High | Retry token burn | Compiler rejection | Constrain output via `llguidance`. |
| **Human misreads short alias** | High | Medium | Bug passes review | PR review + tests | Keep explicit readable syntax. |
| **Unmeasured token regression** | Low | Medium | Higher API cost | Token estimator CI gate | Enforce `<= 2,000`-token cap. |
| **Small-repo churn** | Low | Medium | API breaks | Version pin | Keep external `Interop` only. |
| **Log leaks prompt secret** | High | Low | Secret exposure | `K-INV-12` scan | Scrub before persistence. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | LLM efficiency researchers, compiler authors, and agent teams seeking lower token spend per generated program. |
| **Positioning & Messaging** | Frames syntax as a token-budget discipline backed by measured BPE costs and agent-session failure logs inside a pure Rust compiler. |
| **Distribution & Acquisition Channels** | Distributed as open-source Rust CLI at `ilo-lang/ilo` (`16` stars, `v2.0.0`, pushed `2026-12-20`), `ilo-lang.ai`, and `agentlanguages.dev`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source package (`$0`). Commercial tiers, support contracts, and revenue are `Undisclosed` (none verified). |
| **Sales Motion & Adoption Loop** | Self-serve developer and researcher adoption via Rust binary install and reproducible token-cost comparisons. |
| **Ecosystem, Partnerships & Moats** | Pure Rust host binary and failure-as-bug telemetry loop alongside `X07` and `Edict`; moat remains early at `16` stars. |
| **Retention, Expansion & Risks** | Out-of-distribution alias syntax hurts first-shot LLM accuracy without grammars, and terse aliases slow human security review. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Use `ilo` as an external `Interop` benchmark reference inside `Shulni` `G2` 3-arm evaluations (`raw_rust`, `constrained_rust`, `shulini_minimal`).
* **Zero-lock-in land-and-expand path:** Teams tracking token budgets adopt `Shulni` (`srx-sn`) `<= 2,000`-token stdlib summaries (`G15`) paired with `llguidance` EBNF constraints and `MIT` Track A repo-maps (`srx-index`).
* **Boundary messaging:** Keep `ilo` outside Track A dependencies, and never compress away human-auditable names on `Secret<T>` or capability effects (`ADR-0009`, `ADR-0010`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Measures every syntax decision against real BPE token budgets instead of assumptions.
* Treats agent-session failure patterns as first-class compiler bugs.
* Ships in pure Rust under permissive `MIT` licensing (`v2.0.0`).

### How Sharbh Outperforms or Uses It

* **External `Interop` benchmark peer:** Informs Sharbh's `G2` 3-arm `7B`/`14B` benchmark (`raw_rust`, `constrained_rust`, `shulini_minimal`) and `G15` compact stdlib index (`<= 2,000` tokens, `sn-base-crypto <= 260` tokens) (`ADR-0009`).
* **Readable plus constrained:** `Shulni` pairs human-auditable canonical `.sn` names with `llguidance` EBNF grammar constraints, `SN-INV-01` PQC opacity (`ADR-0010`), and strict ISO C11 / `RP2350` output.

### Structural Weaknesses Sharbh Refuses to Inherit

* No cryptic alias compression that weakens human review of cryptographic or policy code.
* No omission of formal grammar constraints (`llguidance`) or explicit effect rows.
* No unverified replacement of mainstream Rust crates inside Track A.

---

## Primary Sources

* [ilo-lang/ilo GitHub repository](https://github.com/ilo-lang/ilo)
* [ilo language site and catalog notes](https://ilo-lang.ai/)
* [agentlanguages.dev catalog](https://agentlanguages.dev/)

---

## Cross-References

* [Zero Dossier](../zerolang/README.md), [X07 Dossier](../x07/README.md), [Edict Dossier](../edict/README.md), [Codong Dossier](../codong/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
