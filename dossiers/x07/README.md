# X07 (`x07lang/x07`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [x07lang/x07](https://github.com/x07lang/x07)
* **Access & License:** Open-source, **Apache-2.0 OR MIT** *(dual-licensed; GitHub API reports `Apache-2.0`)*
* **Language / Stack:** Rust compiler for 100% agentic textless code via canonical JSON ASTs and RFC 6902 JSON patches
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **X07** (`x07lang/x07`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `x07lang/x07` | SPDX `Apache-2.0` | release `v0.2.17` | stars `12` | pushed `2026-07-12` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Rust compiler CLI operates directly on canonical JSON AST files. |
| **TUI** | None | No standalone terminal UI. |
| **Desktop GUI** | None | No desktop ADE. |
| **IDE** | None | Textless AST format omits standard text-editor LSP ergonomics. |
| **Web** | None | No hosted web playground verified. |
| **Mobile** | None | No mobile client or target. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Canonical JSON AST representation:** Programs live as normalized JSON trees rather than hand-typed source text.
* **RFC 6902 JSON patch edits:** Agents mutate syntax trees through standard JSON patch operations (`add`, `remove`, `replace`).
* **Zero syntax-parse ambiguity:** Skips traditional lexer and whitespace trivia errors during automated edits.
* **Dual license files:** Repository ships both `Apache-2.0` and `MIT` license texts.

---

## Core Concepts and Technical Mechanisms

`X07` (`x07lang/x07`, `Apache-2.0 OR MIT`, `v0.2.17`) eliminates text syntax so coding agents manipulate canonical `JSON` ASTs through `RFC 6902` patches.

* **Textless canonical `JSON` `AST`:** Stores each module as a normalized `JSON` syntax tree rather than hand-typed source text.
* **`RFC 6902` JSON patch protocol:** Mutates program nodes through standard `add`, `remove`, and `replace` operations instead of line-based unified diffs.
* **`JSON` pointer path addressing:** Targets `AST` nodes by positional `JSON` pointer paths during automated multi-step edits.
* **Zero lexer or trivia drift:** Eliminates bracket mismatches, indentation errors, and whitespace churn across automated agent turns.
* **`Rust` compiler CLI (`x07`):** Validates patched `AST` structures and lowers programs toward `C11` or target code in memory-safe `Rust`.
* **No standard `LSP` editor ergonomics:** Omits traditional text-editor `LSP` workflows because files store machine-oriented `JSON` trees.
* **Dual permissive licensing:** Distributes `x07lang/x07` under `Apache-2.0 OR MIT` while GitHub SPDX metadata reports `Apache-2.0`.
* **Syntactic-camp peer group:** Sits beside `Edict` and `ilo` in the `agentlanguages.dev` catalog of agent-oriented languages.
* **Research-stage maturity:** Records 12 stars at release `v0.2.17` (pushed `2026-07-12`) with low external contributor volume.
* **Positional pointer drift hazard:** Concurrent edits shift numeric array indexes unless callers attach hash preconditions.
* **Comparison to `Shulni` `edit-CAS`:** Keeps `X07` as an external `Interop` reference (`G15`) under `ADR-0009`. `Shulni` pairs readable `.sn` `fmt` files with hash-pinned `@fn:k` (`K <= 4`) leases (`prompt_epoch`, `body_hash`, `sig_hash`, `file_hash`).

```mermaid
flowchart LR
  Agent["Coding Agent"] --> Patch["RFC 6902 JSON Patch"]
  Patch --> Ast["Canonical JSON AST"]
  Ast --> Compiler["x07 Rust Compiler"]
  Compiler --> Out["Validated Output"]
```

---

## Release Notes and Feature Evolution

* **`v0.2.17` (`12` stars, pushed `2026-07-12`):** Dual-licensed `Apache-2.0 OR MIT` Rust prototype for 100% agentic JSON-AST authorship.
* **No commits since `2026-07-12`:** Slower velocity than `Zero` or `ilo` as of `2026-12-22`.
* **Sharbh intake status (verified `2026-12-22`):** External **`Interop`** research target; Sharbh keeps readable `.sn` source plus `edit-CAS` leases.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Concept | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Canonical JSON AST | Source format | Single structured program representation | Compare with `.sn` canonical `fmt` |
| RFC 6902 patch | Edit API | Path-addressed AST mutations | Compare with `edit-CAS` `@fn:k` handles |
| Dual license | Governance | `Apache-2.0 OR MIT` | Compatible with `Interop` study |

---

## Developer Workflow Analysis

1. **Load AST:** Agent reads the canonical JSON AST representation of a module.
2. **Emit patch:** Agent produces RFC 6902 patch ops against JSON pointer paths.
3. **Compile and check:** `x07` validates the patched AST in Rust.
4. **Human audit gap:** Reviewers inspect raw JSON trees or wait for a projection renderer.
5. **Diff conflict friction:** Deep JSON pointer indices drift under concurrent agent edits.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `12` GitHub stars, release `v0.2.17`, pushed `2026-07-12`, SPDX `Apache-2.0` (`Apache-2.0 OR MIT`).
* **Token overhead:** JSON punctuation vs. compact text syntax is `Unmeasured` by Sharbh.
* **Runtime speed:** Execution benchmarks against Rust or C11 are `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Human audit blind spot:** Raw JSON ASTs slow security review and cryptographic code inspection.
* **Stale-path patch risk:** Concurrent edits invalidate numeric JSON pointer array indexes.
* **Low contributor pool:** `12` stars and a five-month quiet window raise maintenance risk.
* **No PQC or MCU floor:** No `SN-INV-01` secret opacity or `RP2350` static-SRAM backend documented.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.2.17` as of `2026-12-22`.

---

## Architectural Trade-offs and Limitations

* **Zero parse errors vs. token verbosity:** JSON keys and braces can inflate prompt and output tokens relative to compact text.
* **Machine purity vs. Git diff review:** Standard Git PR reviews expect line-oriented readable source.
* **No embedded UI or PQC co-design:** Solves AST patch loops only.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Rust implementation; dual `Apache-2.0 OR MIT` license; eliminates text-syntax errors via RFC 6902 JSON patches. |
| **Weaknesses** | Very small adoption (`12` stars); quiet since `2026-07-12`; weak human auditability of raw JSON ASTs. |
| **Opportunities** | Cross-check `Shulni` `edit-CAS` `@fn:k` lease checks against RFC 6902 patch semantics (`G15`). |
| **Threats** | High token cost and opaque Git diffs hurt human oversight on security-critical code. |

### Strategic Takeaways

* **SO:** Reuse the structural-patch lesson inside `Shulni` `edit-CAS` while keeping readable `.sn` text on disk (`G15`).
* **WO:** Defend against stale numeric JSON pointers via hash-verified `(epoch, body_hash, sig_hash, file_hash)` leases.
* **ST:** Keep human-readable canonical source mandatory for security and PQC code audits (`ADR-0010`).
* **WT:** Do not adopt textless JSON ASTs as Sharbh's primary source format.

---

## Competitive Positioning and TCO

| Dimension | `X07` (`Apache-2.0 OR MIT`) | `Shulni` (`MIT` Track B) | `Sharbh` Track A (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0 OR MIT` (`$0`) | `MIT` (`$0`) | `MIT` (`$0`) | Clean `MIT` core |
| **Source Format** | Textless JSON AST | Readable canonical `.sn` | Standard Rust / multi-lang | Human-auditable |
| **Patch Protocol** | RFC 6902 JSON Patch | `edit-CAS` `@fn:k` (`K <= 4`) | Git worktree + atomic diff | Stale-lease safe |
| **Ecosystem Activity** | `12` stars (`2026-07-12`) | Active Trinity submodule | Active ADE workspace | Low bus-factor risk |
| **PQC / MCU** | None documented | `SN-INV-01` + `RP2350` | `srx-pqc-sys` (`ADR-0010`) | First-class PQC |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Tool Builder** | Apply syntax-valid AST patches. | Text diffs break braces. | High lock-in to JSON AST. | `.sn` `fmt` + `edit-CAS`. |
| **Security Auditor** | Inspect diffs before merge. | JSON ASTs hide intent. | High review cost. | Readable canonical `.sn`. |
| **Language Designer** | Study textless patch loops. | Few reference implementations. | Zero; read-only study. | `G15` lease verification. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged patch source identity. | External repo controls. | Bind patches to signed Git commits. |
| **Tampering** | Stale JSON pointer hits wrong node. | Canonical AST structure. | Add content-hash preconditions. |
| **Repudiation** | Unattributed AST mutation. | Patch operation logs. | Persist immutable audit trail in `srx-store`. |
| **Information Disclosure** | Patch JSON embeds secrets. | Out-of-scope of AST format. | Scan patches with `K-INV-12`. |
| **Denial of Service** | Deeply nested JSON patch exhausts stack. | Rust compiler checks. | Bound JSON depth and patch count. |
| **Elevation of Privilege** | Opaque AST hides unsafe call. | Type checks in compiler. | Require explicit effect rows (`! {Io}`). |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stale JSON pointer shift** | High | High | Wrong node patched | Schema/hash mismatch | Abort batch and refresh handle. |
| **Reviewer misses bug in JSON** | High | Medium | Logic flaw merges | Human diff review | Keep canonical text projection. |
| **Upstream repo stagnation** | Low | High | Unfixed compiler bugs | Release date check | Keep strictly external `Interop`. |
| **Oversized JSON AST context** | Medium | High | Token budget breach | Token counter | Split into bounded `<= 4` fn leases. |
| **Patch rollback failure** | Medium | Low | Partial tree state | Atomic apply check | Restore pre-patch snapshot. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent tool builders and language researchers exploring textless AST manipulation without traditional lexer or bracket failures. |
| **Positioning & Messaging** | Eliminates hand-typed syntax completely by storing programs as canonical JSON ASTs mutated through standard RFC 6902 JSON patches. |
| **Distribution & Acquisition Channels** | Distributed as open-source Rust CLI at `x07lang/x07` (`12` stars, `v0.2.17`, pushed `2026-07-12`) and cataloged on `agentlanguages.dev`. |
| **Pricing, Packaging & Monetization** | Free dual-licensed `Apache-2.0 OR MIT` package (`$0`). Commercial tiers, support plans, and revenue are `Undisclosed` (none verified). |
| **Sales Motion & Adoption Loop** | Self-serve developer and research trial via Rust compiler CLI; no enterprise sales motion or IDE marketplace channel verified. |
| **Ecosystem, Partnerships & Moats** | Builds on the RFC 6902 JSON patch standard and Rust compiler safety, alongside peers `Edict` and `ilo`. |
| **Retention, Expansion & Risks** | Tiny `12`-star pool, quiet period since `2026-07-12`, stale numeric JSON pointer drift, and weak human PR auditability slow adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `X07` strictly as an optional external `Interop` reference for comparing textless versus text-backed structural edit loops.
* **Zero-lock-in land-and-expand path:** Let teams evaluate structural patching concepts on `X07`, then adopt `Shulni` `edit-CAS` (`G15`) for readable `.sn` files with hash-pinned `@fn:k` handles (`K <= 4`) under `MIT` core.
* **Boundary messaging:** Reject textless JSON ASTs as a primary source format inside Sharbh so humans retain line-by-line Git diff audits for security and `SN-INV-01` PQC code (`ADR-0009`, `ADR-0010`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Attacks syntax-parse errors at the root through canonical JSON ASTs and standard RFC 6902 patches.
* Uses a memory-safe Rust compiler core under permissive dual `Apache-2.0 OR MIT` licensing.
* Provides a crisp reference point for comparing textless versus text-backed structural edit loops.

### How Sharbh Outperforms or Uses It

* **External `Interop` reference:** Keeps `X07` outside Track A and Track B runtime dependencies (`ADR-0009`).
* **Best-of-both `edit-CAS` (`G15`):** `Shulni` keeps readable, Git-diffable canonical `.sn` text while agents submit atomic `K <= 4` batches against hash-pinned `@fn:k` handles (`prompt_epoch`, `body_hash`, `sig_hash`, `file_hash`).
* **Security and hardware depth:** Adds `SN-INV-01` PQC opacity (`ADR-0010`), strict ISO C11 output, and `RP2350` static SRAM guarantees.

### Structural Weaknesses Sharbh Refuses to Inherit

* No textless source-of-truth that blocks human line-by-line security audits in Git PRs.
* No unhashed positional array pointers vulnerable to silent drift across concurrent agent turns.
* No dependency on low-velocity external AST formats inside Sharbh core crates.

---

## Primary Sources

* [x07lang/x07 GitHub repository](https://github.com/x07lang/x07)
* [x07lang/x07 Releases (v0.2.17)](https://github.com/x07lang/x07/releases)
* [x07lang/x07 Issues](https://github.com/x07lang/x07/issues)
* [agentlanguages.dev catalog](https://agentlanguages.dev/)

---

## Cross-References

* [Zero Dossier](../zerolang/README.md), [Edict Dossier](../edict/README.md), [ilo Dossier](../ilo/README.md), [Blood Dossier](../blood/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
