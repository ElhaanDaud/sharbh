# Creusot / Rocq (ex-Coq)

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [creusot-rs/creusot](https://github.com/creusot-rs/creusot) | [The Rocq Prover](https://rocq-prover.org)
* **Access & License:** **`LGPL-2.1-or-later`** (`creusot-rs/creusot`); required platform **`Why3`** is **`LGPL-2.1`**; **The Rocq Prover** (renamed from Coq starting at `9.0.0`, March 2025; `9.2.0` March 2026; `9.3.0` September 2026) is **`LGPL-2.1`**
* **Language / Stack:** Creusot: Rust `rustc` MIR driver -> **Coma** / **Why3** (OCaml/OPAM) -> SMT solvers (`Z3`, `CVC5`, `Alt-Ergo`); Rocq: OCaml (`OPAM` / `Dune` / Rocq Platform) on macOS and Linux
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Creusot / Rocq (ex-Coq)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `creusot-rs/creusot` | SPDX `LGPL-2.1` | release `v0.16.0` | stars `2,031` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cargo creusot` and `rocq compile` drive deductive proof obligations from terminals and CI. |
| **TUI** | None | Interactive proof stepping uses IDE plugins or Emacs Proof General. |
| **Desktop GUI** | Partial | RocqIDE and Why3 IDE provide standalone graphical proof browsers. |
| **IDE** | Full | VS Code (`VsRocq`), Emacs, and Nix-packaged setups support interactive tactic stepping. |
| **Web** | Partial | Educational browser sandboxes exist (`jsCoq` / community builds). |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Coq-to-Rocq rebrand (`9.0.0+`):** Starting March 2025 (`9.0.0` -> `9.2.0` March 2026 -> `9.3.0` September 2026), Coq renamed to **The Rocq Prover**, retaining `LGPL-2.1` licensing.
* **MIR-to-Why3 pipeline:** Creusot (`v0.16.0`) hooks nightly `rustc` MIR, translates safe Rust ownership/prophecies into **Coma / Why3** verification conditions, and dispatches SMT solvers (`Z3`, `CVC5`, `Alt-Ergo`).
* **OPAM/OCaml toolchain weight:** Running Creusot or Rocq requires OCaml, `OPAM`, `Dune`, and external SMT binaries outside standard `cargo` builds.
* **Disqualification rationale:** **`LGPL-2.1`** copyleft on Creusot, `Why3`, and Rocq fails Sharbh's strict permissive `Cargo.toml` allowlist (`MIT` / `Apache-2.0` / `BSD` / `ISC` / `Unlicense` / `CC0-1.0`).

---

## Core Concepts & Technical Mechanisms

Creusot (`creusot-rs/creusot`, `v0.16.0`) and The Rocq Prover (`9.x`) provide deductive formal verification for Rust and dependent-type proofs, excluded from Sharbh strictly due to `LGPL-2.1` licensing across Creusot, `Why3`, and Rocq.

* **Prophecy-based deductive verification (`Creusot`):** Uses Rust exclusive `&mut` ownership to encode mutable borrows as pure logical prophecies without heavy heap-separation logic.
* **Interactive tactic theorem proving (`Rocq`):** Certifies complex protocols, compilers, and cryptographic primitives via machine-checked dependent-type proofs.
* **Multi-solver dispatch (`Why3`):** Translates verification conditions across `Z3`, `CVC5`, and `Alt-Ergo` simultaneously to discharge proof obligations automatically.
* **Nightly `rustc` MIR driver:** Hooks unstable compiler internals to emit `Coma` / `Why3` intermediate logic from `Pearlite` specifications.
* **OCaml / `OPAM` / `Dune` stack:** Requires external OCaml package managers and solver binaries outside standard stable `cargo` toolchains.
* **Coq-to-Rocq transition (`9.x`):** Rebranded from Coq starting at `9.0.0` (March 2025), advancing through `9.2.0` (March 2026) and `9.3.0` (September 2026).
* **`VsRocq` / `RocqIDE` tooling:** Supports interactive proof stepping inside VS Code, Emacs Proof General, and standalone desktop browsers.
* **Strict `LGPL-2.1` exclusion:** Violates Sharbh's permissive `MIT` / `Apache-2.0` / `BSD-2-Clause` / `BSD-3-Clause` / `ISC` / `Unlicense` / `CC0-1.0` Cargo allowlist.
* **Proof-maintenance brittleness:** Small code refactors frequently break SMT trigger heuristics and require specialist proof engineering.
* **Permissive replacement path:** `srx-verify` routes formal obligations exclusively to allowlisted backends (`z3-smt-solver` `MIT`, `cvc5` `BSD-3-Clause`, `Kani`/`Verus`/`Lean 4` `Apache-2.0`, `bolero`).

```mermaid
flowchart LR
    Rust["Safe Rust + Pearlite Specs"] --> Mir["rustc MIR Driver (Creusot, LGPL-2.1)"]
    Mir --> Why["Coma / Why3 (OCaml / OPAM, LGPL-2.1)"]
    Why --> Smt["SMT Solvers (Z3 / CVC5 / Alt-Ergo)"]
    Rocq["The Rocq Prover 9.x (OCaml, LGPL-2.1)"] -. "Disqualified from core" .-> Smt
```

---

## Release Notes and Feature Evolution

* **`v0.16.0` (verified `2026-12-20`, `2,027` stars):** Active `LGPL-2.1` Creusot release pushed `2026-12-20` advancing `Coma`/`Why3` translation on nightly `rustc`.
* **Rocq `9.x` cadence:** Rebranded from Coq at `9.0.0` (March 2025), shipping `9.2.0` (March 2026) and `9.3.0` (September 2026).
* **License continuity:** Both Creusot and The Rocq Prover remain `LGPL-2.1`, keeping them permanently `Disqualified` from Sharbh core crates.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Tool | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `cargo creusot` | CLI | Runs nightly MIR -> `Coma`/`Why3` -> SMT | Excluded (`LGPL-2.1`); use `Kani`/`Verus` |
| `rocq compile` | CLI | Compiles dependent-type proof files | Excluded (`LGPL-2.1`); use `Lean 4` (`Interop`) |
| `Pearlite` specs | Rust | Contract annotations inside Rust source | Property tests (`bolero`) + `Verus` specs |
| `Why3` backend | Solver bus | Dispatches `Z3`, `CVC5`, `Alt-Ergo` | Direct `z3-smt-solver` (`MIT`) / `cvc5` |
| `VsRocq` / `RocqIDE` | IDE / GUI | Interactive tactic proof stepping | Out-of-process `Interop` LSP where needed |
| `OPAM` / `Dune` | Toolchain | External OCaml runtime manager | Zero OCaml/OPAM in Sharbh builds |

---

## Developer Workflow Analysis

1. **Toolchain install:** Specialist installs nightly `rustc`, OCaml, `OPAM`, `Dune`, `Why3`, and SMT solvers (`Z3`, `CVC5`, `Alt-Ergo`).
2. **Spec authoring:** Engineer annotates safe Rust functions with `Pearlite` contracts (or writes Rocq `9.x` tactic scripts).
3. **Proof discharge:** `cargo creusot` or `rocq compile` checks verification conditions, iterating inside `VsRocq` or `RocqIDE` when SMT heuristics stall.
4. **Sharbh approach:** Keeps everyday agent edits under `<200 ms` `VerifyLane 0` checks (`cargo check`, `ast-grep-core`), escalating critical crates strictly to permissive `Foundation`/`Interop` engines (`z3`, `cvc5`, `Kani`, `Verus`, `Lean 4`, `bolero`).

---

## Empirical Metrics and Benchmarks

* **Adoption and release activity:** `2,027` GitHub stars (`creusot-rs/creusot`, release `v0.16.0`, pushed `2026-12-20`, SPDX `LGPL-2.1`).
* **Verification turnaround vs. `VerifyLane 0`:** Nightly MIR translation plus OCaml/`Why3` + SMT solving takes seconds to minutes versus `<200 ms` local `VerifyLane 0` checks (`Unmeasured` exact ratio).
* **Proof-maintenance overhead:** Deductive annotations require specialist effort compared with property testing (`bolero`) and bounded model checking (`Kani`).

---

## Security Posture, CVEs, and User Pain Points

* **`LGPL-2.1` copyleft exclusion:** Linking, bundling, or copying Creusot, `Why3`, or Rocq code violates Sharbh's clean-room `MIT` license allowlist.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `creusot-rs/creusot` `v0.16.0` as of `2026-12-20`.
* **Heavy OCaml/`OPAM`/nightly stack (pain point):** Fragile cross-OS toolchain setup breaks frequently on developer laptops compared with stable Rust.
* **Proof brittleness (pain point):** Minor code edits routinely break SMT trigger heuristics and halt CI pipelines.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Prophecy-based `&mut` verification simplifies Rust deductive proofs (`2,027` stars, `v0.16.0`); mature Rocq `9.x` kernel powers verified compilers and crypto; multi-solver `Why3` dispatch. |
| **Weaknesses** | `LGPL-2.1` copyleft on Creusot, `Why3`, and Rocq fails Sharbh allowlist; fragile nightly `rustc` + OCaml/`OPAM` stack; high proof-maintenance cost under routine refactoring. |
| **Opportunities** | Preserving formal rigor inside `srx-verify` using permissive `MIT`/`Apache-2.0`/`BSD-3-Clause` tools (`z3`, `cvc5`, `Kani`, `Verus`, `Lean 4`, `bolero`). |
| **Threats** | Accidental copyleft contamination if contributors pull `LGPL-2.1` driver code or templates into `MIT` crates. |

### Strategic Takeaways

* **SO:** Run `<200 ms` `VerifyLane 0` checks on every edit and reserve formal SMT/BMC lanes for critical invariants (`FF-VRF-004`).
* **WO:** Standardize optional heavy verification on permissive `Kani`, `Verus`, `Lean 4`, `z3`, and `cvc5` `Interop` targets.
* **ST:** Enforce `cargo-deny` SPDX allowlists strictly in CI so zero `LGPL-2.1` crates enter Sharbh.
* **WT:** Never require nightly `rustc` or OCaml/`OPAM` installs for routine developer builds.

---

## Competitive Positioning and TCO

| Dimension | `Creusot / Rocq` (`LGPL-2.1`) | `Kani` / `Verus` (`Apache-2.0`) | `Sharbh` (`srx-verify` Lane 0) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `LGPL-2.1` (excluded) | `Apache-2.0` (`Interop`) | `MIT` core (`$0`) | Allowlisted only |
| **Idle Footprint** | Nightly + OCaml + `OPAM` + `Why3` | Rust + CBMC / SMT | `<200 ms` native stable Rust | Zero OCaml tax |
| **Offline / Air-Gap** | Fully offline once built | Fully offline local | Full `AirgapLocal` default | Stable toolchain |
| **Inner-Loop Speed** | Seconds to minutes | Seconds | `<200 ms` Lane 0 | Fast agent loop |
| **Sharbh Status** | **Disqualified** | Optional `Interop` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Formal Verification Eng** | Prove memory and logic invariants in Rust. | `LGPL-2.1` blocks `MIT` bundling; nightly churn. | High for legacy Rocq proofs; low for new code. | `Verus` / `Kani` / `Lean 4` `Interop`. |
| **Compliance Lead** | Block copyleft code inside `MIT` core crates. | `Why3` and Creusot carry `LGPL-2.1`. | Zero; excluded from Cargo graph. | Automated `cargo-deny` gates. |
| **Everyday Agent Dev** | Validate feature edits in under one second. | Deductive specs stall routine iteration. | Zero; Lane 0 default. | `<200 ms` `VerifyLane 0` + `bolero`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged proof artifact bypasses CI check. | Re-run prover in CI. | Bind `DSSE` receipts to `ChangeId` hash. |
| **Tampering** | Solver axiom or `Pearlite` spec weakened silently. | Manual proof review. | Blind `srx-oracle` + locked spec checks. |
| **Repudiation** | Disputed license review for `LGPL-2.1` helper. | Explicit `Disqualified` dossier. | Automated CI SPDX check logs. |
| **Information Disclosure** | External cloud proof service exposes source. | Local execution only. | `AirgapLocal` default in `srx-verify`. |
| **Denial of Service** | SMT timeout stalls CI queue indefinitely. | Solver timeout flags. | Hard Broker CPU/wall-clock caps in `srxd`. |
| **Elevation of Privilege** | Nightly plugin runs arbitrary macro code. | Compiler trust boundary. | Run optional provers inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`LGPL-2.1` code copied into `MIT` crate** | Critical | Low | License compliance breach | `cargo-deny` / audit | Reject PR; keep clean-room boundary. |
| **Nightly `rustc` update breaks Creusot** | High | High | Verification CI fails | Build error | Use stable Rust + pinned `Interop` tools. |
| **Small refactor breaks SMT triggers** | Medium | High | Blocked merge pending proof fix | Solver timeout | Tier proofs: Lane 0 -> `bolero` -> `Kani`/`Verus`. |
| **OCaml/`OPAM` fails cross-OS install** | Medium | High | Developer laptop cannot verify | Setup error | Zero OCaml dependency in Sharbh. |
| **Unchecked solver axiom hides bug** | High | Low | False proof confidence | Audit review | Combine proofs with blind `srx-oracle` tests. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Formal verification researchers, compiler authors, and high-assurance cryptography teams prove functional invariants in Rust or dependent-type kernels. Academic labs and safety-critical engineering groups drive adoption rather than commercial SaaS buyers. |
| **Positioning & Messaging** | Creusot markets prophecy-based deductive verification over Rust `&mut` borrows without heavy separation logic. The Rocq Prover (`9.0.0` to `9.3.0`) positions a battle-tested interactive theorem prover for certified compilers and protocols. |
| **Distribution & Acquisition Channels** | Distribution runs through GitHub (`creusot-rs/creusot`, `2,031` stars, `v0.16.0`), `rocq-prover.org`, `OPAM` / `Dune` OCaml repositories, Nix flakes, and `VsRocq` / Emacs extensions. Academic papers and verified benchmarks drive mindshare. |
| **Pricing, Packaging & Monetization** | Creusot (`LGPL-2.1-or-later`), `Why3` (`LGPL-2.1`), and Rocq (`LGPL-2.1`) all ship as free copyleft open-source toolchains with `$0` license fees. Commercial consulting or support revenue stays external (`Undisclosed` in repos). |
| **Sales Motion & Adoption Loop** | Specialists install nightly `rustc`, OCaml, `OPAM`, and SMT solvers (`Z3`, `CVC5`, `Alt-Ergo`), annotate `Pearlite` contracts, and step tactics in `VsRocq` or `RocqIDE`. Teams expand proofs onto core security libraries. |
| **Ecosystem, Partnerships & Moats** | Multi-solver `Why3` dispatch, `Coma` translation, and decades of Coq/Rocq proof libraries create formidable academic moats. Rebranding Coq to Rocq `9.x` modernizes tooling without changing `LGPL-2.1` terms. |
| **Retention, Expansion & Risks** | High proof-engineering sunk costs lock teams into legacy proof scripts. Risks include `LGPL-2.1` viral linkage blocking `MIT` bundling, fragile nightly `rustc` plus `OPAM` setups, and SMT trigger brittleness on refactors. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Exclude `LGPL-2.1` Creusot, `Why3`, and Rocq toolchains completely from Sharbh's workspace, Cargo graph, and developer install path (`ADR-0001`, `ADR-0006`), removing OCaml/`OPAM` and nightly `rustc` friction.
* **Migration path to `MIT` pure-Rust crates:** Run `<200 ms` `VerifyLane 0` checks (`cargo check`, `ast-grep-core`) and `bolero` property tests by default inside `srx-verify` (`FF-VRF-004`). Escalate critical invariants strictly to allowlisted `z3-smt-solver` (`MIT`), `cvc5` (`BSD-3-Clause`), `Kani`, `Verus`, or `Lean 4` (`Apache-2.0`) lanes (`ADR-0004`, `ADR-0007`).
* **Auditability & governance counter-messaging:** Enforce `cargo-deny` SPDX gates so zero `LGPL-2.1` code enters `MIT` crates, while Sharbh pairs permissive proofs with blind `srx-oracle` verification and `DSSE` receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Prophecy-based reasoning over Rust `&mut` ownership cuts deductive verification complexity sharply.
* Mature Rocq `9.x` dependent-type kernel backs landmark verified compilers and kernels.

### How Sharbh Outperforms or Uses This

* **Status (`Disqualified`):** Excluded completely from Sharbh's workspace, Cargo graph, and shipped binaries due to `LGPL-2.1` licensing on Creusot, `Why3`, and Rocq (`ADR-0001`, `ADR-0006`).
* **Permissive formal verification path (`srx-verify`):** Uses allowlisted pure-Rust/BSD/MIT/Apache-2.0 targets as optional out-of-process `Interop` or `Foundation` backends (`z3-smt-solver` `MIT`, `cvc5` `BSD-3-Clause`, `Kani` / `Verus` / `Lean 4` `Apache-2.0`, `bolero`) (`ADR-0004`, `ADR-0007`, `FF-VRF-004`).
* **Fast inner-loop baseline:** Keeps everyday agent edits under `<200 ms` `VerifyLane 0` checks before escalating critical crates to background SMT/model-checking lanes (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never link, bundle, or copy `LGPL-2.1` proof-assistant or driver code inside Sharbh.
* Never tie Sharbh's core verification workflow to fragile nightly `rustc` + OCaml/`OPAM` installs.
* Never force deductive proof annotations on standard feature branches.

---

## Primary Sources

* [creusot-rs/creusot Repository (`LGPL-2.1`)](https://github.com/creusot-rs/creusot)
* [The Rocq Prover Official Site (`LGPL-2.1`)](https://rocq-prover.org)
* [Z3 SMT Solver Dossier](../z3-smt-solver/README.md)

---

## Cross-References

* [Z3 SMT Solver Dossier](../z3-smt-solver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
