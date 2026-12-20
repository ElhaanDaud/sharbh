# Creusot / Rocq (ex-Coq)

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [creusot-rs/creusot](https://github.com/creusot-rs/creusot) | [The Rocq Prover](https://rocq-prover.org)
* **Access & License:** **`LGPL-2.1-or-later`** (`creusot-rs/creusot`); required platform **`Why3`** is **`LGPL-2.1`**; **The Rocq Prover** (renamed from Coq starting at `9.0.0`, March 2025; `9.2.0` March 2026; `9.3.0` September 2026) is **`LGPL-2.1`**
* **Language / Stack:** Creusot: Rust `rustc` MIR driver -> **Coma** / **Why3** (OCaml/OPAM) -> SMT solvers (`Z3`, `CVC5`, `Alt-Ergo`); Rocq: OCaml (`OPAM` / `Dune` / Rocq Platform) on macOS and Linux
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Creusot / Rocq (ex-Coq)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `creusot-rs/creusot` | SPDX `LGPL-2.1` | release `v0.16.0` | stars `2,027` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cargo creusot` and `rocq compile` drive deductive proof obligations from terminals and CI. |
| **TUI** | None | Interactive proof stepping uses IDE plugins or Emacs Proof General. |
| **Desktop GUI** | Partial | RocqIDE / Why3 IDE provide standalone graphical proof browsers. |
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

## Core Concepts and Technical Mechanisms

* **Prophecy-based deductive verification (`Creusot`):** Exploits Rust's exclusive `&mut` ownership model to encode mutable borrows as pure logical prophecies, eliminating heavy heap-separation logic.
* **Interactive tactic theorem proving (`Rocq`):** Certifies complex protocols, compilers, and cryptographic primitives via machine-checked dependent-type proofs.
* **Multi-solver dispatch (`Why3`):** Translates verification conditions across `Z3`, `CVC5`, and `Alt-Ergo` simultaneously to maximize automatic proof discharge.

```mermaid
flowchart LR
    Rust["Safe Rust + Pearlite Specs"] --> Mir["rustc MIR Driver (Creusot, LGPL-2.1)"]
    Mir --> Why["Coma / Why3 (OCaml / OPAM, LGPL-2.1)"]
    Why --> Smt["SMT Solvers (Z3 / CVC5 / Alt-Ergo)"]
    Rocq["The Rocq Prover 9.x (OCaml, LGPL-2.1)"] -. "Disqualified from core" .-> Smt
```

---

## Empirical Metrics and Benchmarks

* **Adoption and release activity:** `2,027` GitHub stars (`creusot-rs/creusot`, release `v0.16.0`, pushed `2026-12-20`).
* **Verification turnaround vs. `VerifyLane 0`:** Nightly MIR translation plus OCaml/Why3 + SMT solving adds seconds to minutes versus `<200 ms` local `cargo check` / `ast-grep-core` (`Unmeasured`).
* **Proof-maintenance overhead:** Deductive spec annotations demand specialist expertise compared to property testing (`bolero`) and bounded model checking (`Kani`).

---

## Security Posture, CVEs, and User Pain Points

* **`LGPL-2.1` copyleft exclusion:** Linking, bundling, or copying Creusot, Why3, or Rocq code violates Sharbh's clean-room `MIT` license allowlist.
* **Heavy OCaml/OPAM/nightly dependency stack:** Fragile cross-OS setup breaks easily on developer laptops compared to stable Rust toolchains.
* **Proof brittleness under refactoring:** Small code edits frequently break SMT trigger heuristics or Rocq tactic scripts, stalling automated agent workflows.

---

## Architectural Trade-offs and Limitations

* **Copyleft license barrier:** Strictly excluded from Sharbh's Cargo graph, installers, and core dependencies.
* **Nightly `rustc` pin risk:** Creusot tracks internal `rustc` MIR APIs that churn across nightly compiler releases.
* **Specialist annotation cost:** Poor default ergonomic fit for general-purpose ADE repositories.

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
* Never tie Sharbh's core verification workflow to fragile nightly `rustc` + OCaml/OPAM installs.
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
