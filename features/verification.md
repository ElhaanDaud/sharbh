# Feature Spec: Verification Lanes and Blind Holdouts

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srb-verify`, `srb-oracle`, `srbd`
* **ADRs:** [ADR-0003](../adr/search.md)
* **References:** [Feature Matrix](./matrix.md) | [Trinity](../design/trinity/README.md) | [Mycelium](../design/mycelium/README.md) | [ASD-STE100 Linters](../design/asd-ste100-linters/README.md)

Sharbh separates code generation from proof and holdout evaluation so autonomous agents cannot game tests or hide failures.

---

## 1. Risk-Tiered Verification Pipeline

```mermaid
flowchart LR
    Turn["Agent Edit"] --> T0["Tier 0 (under 200 ms): cargo check, ast-grep-core, srb-lint"]
    T0 --> T1["Tier 1 (Seconds): proptest, turmoil, Miri, Z3, Kani"]
    T1 --> T2["Tier 2 (Async): Verus, Lean 4, VVAH, Strix, cargo-fuzz"]
    T2 --> Holdout["srb-oracle Separate-NS Holdout Barrier"]
    Holdout --> Audit["Hash-Chained srb-audit.db + Refinery Queue"]
```

---

## 2. Core Verification Mechanisms

* **Separate-namespace `srb-oracle`:** Run `srb-oracle` inside its own mount or Kubernetes namespace with `srb-oracle.db` unreachable by `srb-agent`.
* **Decrement before execute:** Subtract and commit probe caps inside `srb-oracle.db` before running any holdout probe so crashes never grant free retries.
* **`AuthorView` vs `AuditorView`:** Expose only typed `AuditorView` verdicts back across the barrier. Never leak holdout source files or assertion internals.
* **`Bucket D` / `Bucket N` split:** Keep deterministic spec checks (`Bucket D`) separate from noisy heuristic or LLM checks (`Bucket N`).
* **Eight `VerificationEnvelope` statuses:** Return `Pass`, `Fail`, `Unknown`, `Timeout`, `ResourceExhausted`, `Cancelled`, `Skipped`, or `NotApplicable`. Never map `Unknown` or `Timeout` to `Pass`.
* **Pure-Rust `srb-lint`:** Link `Apache-2.0` `harper-core` with user-supplied `.srb/ste-glossary.toml` to check ASD-STE100 Issue 9 rules across docs, CLI help, UI labels, and errors. Ship zero copyrighted ASD dictionary files.
* **Hash-chained `srb-audit.db`:** Protect audit rows, breaker states, mirrored oracle receipts, and `sigstore` attestations with `BEFORE UPDATE`/`BEFORE DELETE` triggers and `prev_row_hash` chains.

---

## 3. Trade-offs and Mitigations

* **Heavy formal-proof runtime:** Push `Verus`, `Lean 4`, `Kani`, and fuzzing to async `Tier 2` lanes or burst them via `srb-cluster`.
* **Flaky `Unknown` retries:** Cache negative and `Unknown` envelopes by `(tree_hash, tool_version)` so agents do not loop endlessly without changing code.

---

## 4. Verification Targets

* Confirm `srb-agent` receives `EACCES` or `ENOENT` when attempting to open `srb-oracle.db`.
* Confirm `srb-audit.db` triggers reject `UPDATE` and `DELETE` statements and verify `prev_row_hash` chain integrity.
