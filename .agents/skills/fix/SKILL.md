---
name: fix
description: "Triage, diagnose via EGM, fix, verify, and close open GitHub issues."
disable-model-invocation: true
---

Arguments: `<argument>` (issue numbers, optional `--label <name>`, optional `--plan-only`).

1. Run `cargo xtask flow doctor`. Stop on failure.
2. Run `cargo xtask flow issue fetch` with any `--issue <n>` or `--label <name>` flags.
   Skip issues labeled `clarify` or freshly `claimed` unless requested directly.
3. Classify each issue (`fix`, `enhancement`, `already-fixed`, `working-as-designed`, `duplicate`, `clarify`, or `blocked`).
4. For `clarify` or `blocked`, stop under `--plan-only`. Otherwise run `cargo xtask flow issue comment <n> --body "<question>" --clarify` (or `--blocked`).
5. Claim active work with `cargo xtask flow issue claim <n>`. Start a worktree with `cargo xtask flow start fix-<n>-<slug>`.
6. Run a pre-fix cold EGM diagnosis in parallel (`egm-codebase-details`, `egm-design`) on root cause, invariants, and regression surface before editing code.
7. Write a failing test first, apply the minimal pure-Rust fix, and update `specs/`, docs, or `CHANGELOG.d/`.
   Run `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask flow agents check`, and crate `fmt`/`clippy`/`test`.
8. Run a post-fix cold EGM audit in parallel (`egm-codebase-details`, `egm-design`, `egm-implementation-readiness`, `egm-style`) compiled by `egm-synthesizer` on the diff and tests.
   Resolve every `CONCERN` or `DAMAGING` finding. `Bucket D` checks govern `Bucket N`; log `AirgapLocal` `AvailabilityHold` if offline.
9. Deliver through `/land`. Check `cargo xtask flow issue ci-status --commit <sha>`.
   Close with `cargo xtask flow issue close <n> --class <class> --commit <sha> --summary "<one line>"`.
   If CI is not `green`, keep label `verifying` and report the blocker.
10. Report verdict, class, commit SHA, issue URL, and EGM review status for each issue.

<!-- srx:door:generated -->
