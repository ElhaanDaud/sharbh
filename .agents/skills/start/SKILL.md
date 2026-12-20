---
name: start
description: "Start a dedicated Sharbh worktree and verify local git configuration."
disable-model-invocation: true
---

Arguments: `<argument>` (`<slug>` and optional `--branch`, `--base <ref>`, `--owner <id>`).

1. Run `./scripts/flow.sh doctor`. Stop if `git` or `cargo` is missing.
2. Derive a lowercase slug (`a-z`, `0-9`, `-`, 1 to 48 bytes) from `<argument>` or ask the user for one.
3. Create the persistent worktree with `./scripts/flow.sh start <slug> [--branch] [--base origin/main] [--owner <id>]`.
4. Confirm inside the new worktree that:
   - `git config user.email` equals `sarvex.jatasra@gmail.com`.
   - `git config core.hooksPath` equals `.githooks`.
   - `git config gpg.format` equals `ssh` and `git config commit.gpgsign` equals `true` for maintainer commits.
5. List the exact files this task owns before editing. Do not edit files outside that scope.
6. Report the worktree path, branch state, and base commit SHA.

<!-- srx:door:generated -->
