---
name: start
description: "Start a dedicated Sharbh worktree with a cold EGM kickoff review."
disable-model-invocation: true
---

Arguments: `<argument>` (`<slug>` and optional `--branch`, `--base <ref>`, `--owner <id>`).

1. Run `cargo xtask flow doctor`. Stop if `git` or `cargo` is missing.
2. Derive a lowercase slug (`a-z`, `0-9`, `-`, 1 to 48 bytes) from `<argument>` or ask the user for one.
3. Create the persistent worktree with `cargo xtask flow start <slug> [--branch] [--base origin/main] [--owner <id>]`.
4. Confirm inside the new worktree that:
   - `git config user.email` equals `sarvex.jatasra@gmail.com`.
   - `git config core.hooksPath` equals `.githooks`.
   - `git config gpg.format` equals `ssh` and `git config commit.gpgsign` equals `true` for maintainer commits.
5. List the exact files this task owns and linked `specs/` or `adr/` contracts. Do not edit files outside that scope.
6. Run a cold EGM kickoff check in parallel (blind-by-attestation, zero prior reasoning shared):
   - `egm-implementation-readiness`: verify entry prerequisites, concrete test targets, and unambiguous scope.
   - `egm-zoom-out`: flag scope creep, duplicate helpers, and cross-session file overlap.
   If subagents are unavailable offline under `AirgapLocal`, log `AvailabilityHold` (`Skipped` advisory) explicitly.
7. Resolve any kickoff blocker before editing. Report the worktree path, branch state, base SHA, and EGM kickoff status.

<!-- srx:door:generated -->
