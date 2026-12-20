---
name: fix
description: "Triage, fix, verify, and close open Sharbh GitHub issues."
disable-model-invocation: true
---

Arguments: `<argument>` (issue numbers, optional `--label <name>`, optional `--plan-only`).

1. Run `./scripts/flow.sh doctor`. Stop on failure.
2. Run `./scripts/flow.sh issue fetch` with any `--issue <n>` or `--label <name>` flags.
   Skip issues labeled `clarify` or freshly `claimed` unless requested directly.
3. Classify each issue:
   - `fix`: reproducible defect with no lawful path in `AGENTS.md`, `specs/`, or `adr/`.
   - `enhancement`: removes a clear cost while keeping every security rule and license rule.
   - `already-fixed`: cite the fixing commit on `origin/main` and run step 7.
   - `working-as-designed`: cite the governing rule and close as not planned.
   - `duplicate`: link the open duplicate issue and close as not planned.
   - `clarify` or `blocked`: ask one specific question with public facts only.
4. For `clarify` or `blocked`, stop before writing under `--plan-only`. Otherwise run:
   `./scripts/flow.sh issue comment <n> --body "<question>" --clarify` (or `--blocked`).
5. Claim active work with `./scripts/flow.sh issue claim <n>`. Start a worktree with `./scripts/flow.sh start fix-<n>-<slug>`.
6. Write a failing test first, apply the minimal pure-Rust fix, and update `specs/`, docs, or `CHANGELOG.d/`.
   Run `./scripts/docs.sh check`, `./scripts/track.sh check`, `./scripts/flow.sh doors check`, and crate `fmt`/`clippy`/`test`.
7. Deliver through `/land`. Check `./scripts/flow.sh issue ci-status --commit <sha>`.
   Close with `./scripts/flow.sh issue close <n> --class <class> --commit <sha> --summary "<one line>"`.
   If CI is not `green`, keep label `verifying` and report the blocker.
8. Report verdict, class, commit SHA, and issue URL for each issue.

<!-- srx:door:generated -->
