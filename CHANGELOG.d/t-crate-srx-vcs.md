section: Added
* Added `HardenedGitRunner`, static `ConfigAudit`, and `SHA-256`/`reftable` reads to `srx-vcs` (`VCS-01`, `VCS-02`, `VCS-10`, `VCS-12`, `t-crate-srx-vcs`).
* Added isolated `0700` `ghost-odb` commits, guarded `expected_tree_oid` rollback, startup crash garbage collection, and CoW `.staging/` fallback (`FF-004`, `FF-015`, `VCS-03`, `VCS-04`, `VCS-08`, `VCS-11`, `VCS-13`).
* Added `HEAD`-only `.worktreeinclude` copy, rebase-stable `AiBlameSpan` lookups, idempotent `RefineryQueue` bisection, bounded `TasteDiffFeed`, and canonical OID checks (`W-01`, `VCS-05`, `VCS-06`, `VCS-07`, `VCS-09`, `VCS-14`).
