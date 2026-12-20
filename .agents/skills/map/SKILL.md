---
name: map
description: "Build a read-only codebase and dependency map without creating AGENTS.md files."
disable-model-invocation: true
---

Arguments: `<argument>` (optional crate, directory, or symbol scope).

1. Do not edit tracked repository files during `/map`.
   Do not create or modify `AGENTS.md` files in any directory.
2. Inspect workspace `Cargo.toml`, module entrypoints, trait boundaries, and linked specifications for the requested scope.
3. Write a redacted YAML summary under gitignored `.srx/runs/<run_id>/map.yaml` (`0700`).
   Include `indexed_tree_oid`, `completeness` (`partial` or `full`), crate boundaries, key entrypoints, and `isolation_mode`.
4. Scrub secrets (`K-INV-12`) from all paths and snippets before output.
5. Return an inline summary of at most `1,500` tokens so `/hyperplan` Round 0 can reuse it without context bloat.

<!-- srx:door:generated -->
