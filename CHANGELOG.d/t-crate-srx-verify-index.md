# Changelog Fragment: `t-crate-srx-verify-index`

Author: Sarvex ☠ Jatasra
Version: 0.0.1
Status: Draft
Standard: ASD-STE100 Issue 9

## Summary

* Added `GitignoreMatcher`, `is_excluded_index_path`, and overlay caps (`MAX_ACTIVE_WORKTREES`, `MAX_OVERLAY_FILES_PER_WORKTREE`, `MAX_GITIGNORE_BYTES`, `MAX_GITIGNORE_RULES`) in `crates/srx-index/src/overlay.rs`.
* Re-exported the exclusion and overlay limit items from `crates/srx-index/src/lib.rs`.
* Blocked excluded credential and build paths inside `SqliteSearchIndex::index_blob` in `crates/srx-index/src/store.rs` while `retire_key` still removes legacy entries.
* Updated `walk_workspace` and `run_map` in `crates/srx-index/src/main.rs` to skip `.gitignore` matches, excluded paths, and secret-bearing files detected by `LinearSecretMatcher`.
* Bounded `SqliteVerifyCache` in `crates/srx-verify/src/lanes.rs` with `MAX_VERIFY_CACHE_JSON_BYTES` (`1 MiB`) and LRU eviction at `MAX_VERIFY_CACHE_ENTRIES`.
* Updated `find_assert_eq_tautology` and `compute_file_assertion_delta` in `crates/srx-verify/src/lanes.rs` to detect `assert_ne!(false, true)`, `assert_ne!(true, false)`, and widened timeouts (`>= 300s`).
* Rewrote `strip_sql_comments` and `strip_lean4_comments` in `crates/srx-verify/src/lanes.rs` with UTF-8 `char_indices` iteration, nested Lean 4 block comments, and string-literal skipping.
* Enforced `read_only_verified` and `pre_tree_sha384 == post_tree_sha384` on `base_report` inside `evaluate_bug_refutation`.
* Added `MAX_BUNDLE_JSON_BYTES` (`2 MiB`) and `LinearSecretMatcher` scanning to `crates/srx-verify/src/dsse.rs`, and re-exported the new caps from `crates/srx-verify/src/lib.rs`.
* Added regression tests in `crates/srx-index/tests/ga.rs`, `crates/srx-verify/tests/lanes.rs`, and `crates/srx-verify/tests/dsse.rs`.
