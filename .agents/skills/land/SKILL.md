---
name: land
description: "Verify, commit, land via Refinery or direct push, and clean up a worktree."
disable-model-invocation: true
---

Arguments: `<argument>` (`<slug>`, optional `--direct` or `--refinery`).

1. Confirm you are inside the dedicated worktree under `~/Knowledge/worktrees/sharbh-<slug>`. Do not commit on the primary checkout.
2. Run verification checks:
   - `./scripts/docs.sh check`
   - `./scripts/track.sh check`
   - `./scripts/flow.sh doors check`
   - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` for each touched crate.
   - `bash -n scripts/*.sh .githooks/*` when shell scripts or hooks changed.
3. Stage only explicitly owned paths. Do not run `git add -A` or `git add .`.
4. Commit atomic logical changes with `git commit -m "<type>(<scope>): <summary>"`.
   Do not pass `--no-verify` or `--no-gpg-sign` for maintainer commits.
5. Choose landing mode:
   - **Parallel worker mode (default for concurrent tasks):** Run `./scripts/flow.sh enqueue <slug>` and `./scripts/flow.sh step`. Advance `refinery/verified` and hand off to `/promote`.
   - **Direct maintainer mode (`--direct`):** Run `git fetch origin`, `git rebase origin/main`, re-run checks if `origin/main` moved, and push with `git push origin HEAD:main`. Never force-push.
6. For direct pushes, verify signature and author with `git log -n 1 --format=fuller --show-signature`.
   Confirm `sarvex.jatasra@gmail.com`.
7. Remove the finished worktree with `./scripts/flow.sh cleanup <slug>` and report the commit SHA and test results.

<!-- srx:door:generated -->
