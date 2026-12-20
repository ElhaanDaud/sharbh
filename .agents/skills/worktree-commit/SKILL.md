---
name: worktree-commit
description: >-
  Creates a dedicated Git worktree under ~/Knowledge/worktrees so work survives
  restarts, verifies SSH-signed commit identity as Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>,
  runs Sharbh pre-commit checks, commits atomic changes, rebases, pushes
  periodically to origin/main, and removes the worktree once pushed. Use when
  starting a parallel agent task or committing changes while other sessions
  edit the repository.
---

# Dedicated Worktree Atomic Commit and Push

Run each Sharbh agent task in a dedicated Git worktree under `~/Knowledge/worktrees/` so work survives restarts and concurrent sessions do not collide on `Cargo.toml`, generated files, or `.githooks/pre-commit`. Do not use `/tmp` for worktrees.

## Steps

1. Create a dedicated worktree from `origin/main` under `~/Knowledge/worktrees/` (prefer an Orca-managed worktree when running inside Orca):

   ```bash
   mkdir -p ~/Knowledge/worktrees
   git fetch origin
   git worktree add -b task/<slug> ~/Knowledge/worktrees/sharbh-<slug> origin/main
   ```

   For isolating already-modified files from a dirty primary tree, use a detached worktree at `origin/main`:

   ```bash
   mkdir -p ~/Knowledge/worktrees
   git worktree add --detach ~/Knowledge/worktrees/sharbh-<slug> origin/main
   ```

   Copy only the owned files into `~/Knowledge/worktrees/sharbh-<slug>`.

2. Verify Git identity, SSH signing, and hooks inside the worktree:

   ```bash
   git config user.name         # must equal Sarvex ☠ Jatasra
   git config user.email        # must equal sarvex.jatasra@gmail.com
   git config gpg.format        # must equal ssh
   git config commit.gpgsign    # must equal true
   git config pull.rebase       # must equal true
   git config core.hooksPath    # must equal .githooks
   ```

   Do not edit `~/.gitconfig`. Set `user.name` and `user.email` repo-locally only if missing:

   ```bash
   git config user.name "Sarvex ☠ Jatasra"
   git config user.email sarvex.jatasra@gmail.com
   ```

3. Make scoped edits and run verification checks inside the worktree:

   ```bash
   cargo xtask docs check
   cargo xtask track check
   cargo xtask validate
   ```

   Run crate checks (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`) for touched crates.

4. Stage only explicitly owned paths. Do not run `git add -A` or `git add .` on a shared tree.

   ```bash
   git add <path1> <path2>
   git commit -m "<type>(<scope>): <summary>"
   ```

   Do not pass `--no-verify` or `--no-gpg-sign`.

5. Rebase onto `origin/main`, re-run checks if `origin/main` moved, and push periodically without force-push:

   ```bash
   git fetch origin
   git rebase origin/main
   git push origin HEAD:main
   ```

6. Verify the commit signature and author metadata:

   ```bash
   git log -n 1 --format=fuller --show-signature
   ```

   Confirm output shows `Good "git" signature` and `Author: Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>`.

7. Remove the finished worktree after the push succeeds and prune stale metadata:

   ```bash
   git worktree remove ~/Knowledge/worktrees/sharbh-<slug>
   git worktree prune
   ```

   If local `main` was behind only by this commit (`git rev-list --count HEAD..origin/main` equals `1`), fast-forward `main`:

   ```bash
   git merge --ff-only origin/main
   ```

## Parallel Refinery Mode

When running multiple concurrent workers, use `cargo xtask flow` (`crates/srx-flow`, standalone zero-dependency tool):

```bash
cargo xtask flow start <slug>
cargo xtask flow enqueue <slug>
cargo xtask flow step
cargo xtask flow promote
cargo xtask flow cleanup <slug>
```

Workers create unsigned local commits inside isolated worktrees under `~/Knowledge/worktrees/sharbh-<slug>`. Refinery verifies candidate batches on `refinery/verified`. A human promotes the verified wave onto `origin/main` with one SSH-signed commit bound to the `promote` manifest.
