---
name: land
description: "Verify, run a cold EGM pre-land audit, commit, land, and clean up a worktree."
disable-model-invocation: true
---

Arguments: `<argument>` (`<slug>`, optional `--direct` or `--refinery`).

1. Confirm you are inside `~/Knowledge/worktrees/sharbh-<slug>`. Do not commit on the primary checkout.
2. Run deterministic `Bucket D` checks:
   - `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask backlog check`
   - `cargo xtask flow agents check`, `cargo xtask validate`
   - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` for each touched crate.
3. Run a cold EGM pre-land audit in parallel (`egm-codebase-details`, `egm-design`, `egm-style` compiled by `egm-synthesizer`) on `git diff origin/main..HEAD`.
   Block landing on any unresolved `DAMAGING` or high-severity `CONCERN` finding.
   `Bucket D` governs `Bucket N`. If offline under `AirgapLocal`, log `AvailabilityHold` (`Skipped` advisory) explicitly.
4. Stage only explicitly owned paths. Do not run `git add -A` or `git add .`.
5. Commit atomic logical changes with `git commit -m "<type>(<scope>): <summary>"`.
   Do not pass `--no-verify` or `--no-gpg-sign` for maintainer commits.
6. Choose landing mode:
   - **Parallel worker mode (default):** Run `cargo xtask flow enqueue <slug>` and `cargo xtask flow step`. Advance `refinery/verified` and hand off to `/promote`.
   - **Direct maintainer mode (`--direct`):** Run `git fetch origin`, `git rebase origin/main`, re-run checks if `origin/main` moved, and push with `git push origin HEAD:main`. Never force-push.
7. For direct pushes, verify signature and email `sarvex.jatasra@gmail.com` with `git log -n 1 --format=fuller --show-signature`.
8. Remove the finished worktree with `cargo xtask flow cleanup <slug>`. Report commit SHA, test results, and EGM status.

<!-- srx:door:generated -->
