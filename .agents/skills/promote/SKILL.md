---
name: promote
description: "Promote a verified Refinery wave to origin/main with one human SSH signature."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `--max-batch <n>`, `--max-bisect-depth <n>`, `--dry-run`).

1. Inspect the queue with `cargo xtask flow status --max-batch <n>`.
2. Run `cargo xtask flow step --max-batch <n> --max-bisect-depth <d>` to advance `refinery/verified` and fold `CHANGELOG.d/` fragments.
   Stop if attribution reports `CodeDefect`, `ToolchainFault`, or `ConflictWaiting`.
3. Run `cargo xtask flow promote` to print the deterministic wave manifest (`verified_ref`, `head_oid`, `tree_oid`, and commit list).
4. Run full batch gates on the verified tip:
   - `cargo xtask docs sync` and `cargo xtask docs check`
   - `cargo xtask docs deferred-check --base-ref origin/main`
   - `cargo xtask track check`
   - `cargo xtask flow agents check`
   - `cargo xtask validate`
   - `cargo test` for touched crates.
5. Stop under `--dry-run`. Otherwise ask the human maintainer to confirm the printed `tree_oid` and commit list.
6. Create one SSH-signed wave commit bound to the approved tree and push linearly to `origin/main`. Never force-push.
7. Run `cargo xtask flow sweep` to remove clean merged worktrees past their idle age.
8. Report promoted commit SHA, `tree_oid`, constituent commits, and sweep count.

<!-- srx:door:generated -->
