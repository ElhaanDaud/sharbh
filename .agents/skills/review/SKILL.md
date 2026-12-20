---
name: review
description: "Perform a cold review of a diff, PR, or commit against Sharbh invariants."
disable-model-invocation: true
---

Arguments: `<argument>` (commit SHA, branch range, PR number, or `HEAD`).

1. Inspect only the target diff and affected contracts. Avoid unrelated workspace state.
2. Check every changed file against Sharbh invariants:
   - License allowlist (`deny.toml` and `AGENTS.md` Section 1); zero copyleft or source-available code copied.
   - Clean-room pure Rust with zero third-party deps in `srx-xtask`, `srx-docgen`, `srx-track`, `srx-flow`, `srx-research`, and `srx-dossier`.
   - `#![forbid(unsafe_code)]`, `rust_2018_idioms`, and zero `unwrap`/`expect` calls.
   - ASD-STE100 Issue 9 prose in docs, specs, door templates, CLI help, and error messages.
   - Security fail-closed defaults, `K-INV-12` secret redaction, and zero raw host paths leaked.
   - Test coverage and regression checks for the defect or feature.
3. Assign exactly one verdict:
   - `SAFE`: ready to land or already safe on `origin/main`.
   - `SAFE-WITH-NOTES`: no blocker; record minor follow-up suggestions.
   - `CONCERN`: real gap, missing test, or invariant drift needing a forward fix.
   - `DAMAGING`: regression, secret leak, license defect, or broken build.
4. State clearly that the review is blind by attestation, not sandbox-isolated.
5. Never revert landed commits automatically. Route `CONCERN` and `DAMAGING` items forward through `/fix` with concrete reproduction steps.
6. Output a concise table: file, rule or invariant, finding, severity, and verdict.

<!-- srx:door:generated -->
