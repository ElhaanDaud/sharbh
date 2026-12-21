# Changelog Fragment: `t-v02-schema-v2-loop`

Author: Sarvex ☠ Jatasra
Version: 0.0.1
Status: Draft
Standard: ASD-STE100 Issue 9

## Summary

* Extended `KERNEL_V2_DDL` in `crates/srx-store/src/ddl.rs` with six `v0.2.0` `STRICT` tables (`taste_diff_events`, `bot_triggers`, `bot_memory_index`, `file_edit_intents`, `unified_loop_runs`, `local_usage_events`) and exported `KERNEL_V2_TABLE_COUNT = 52`.
* Added `VACUUM INTO` backup creation (`0600` on Unix, canonicalized parent path for `SQLITE_OPEN_NOFOLLOW`), automatic rollback restore on migration failure, and a `10 s` boot-gate hold (`MIGRATION_BACKUP_HOLD_NS`, `pending_migration_backup`, `finalize_migration_backup`) in `crates/srx-store/src/kernel_db.rs`.
* Added bounded CRUD methods on `KernelStore` for `file_edit_intents`, `local_automations`, `unified_loop_runs`, and idempotent `local_usage_events` totals.
* Exported `V02_LOOP_MAX_GENERATIONS` (`50`) and `GoalLoopGuard::from_snapshot_with_cap` in `crates/srx-agent/src/runtime.rs`, letting `UnifiedLoopDriver` run up to `50` generations while keeping legacy `/goal` capped at `10`.
* Added bounded, symlink-safe local usage NDJSON parsers for `claude`, `codex`, `opencode`, and `muse` with `LinearSecretMatcher` redaction in `crates/srx-agent/src/usage.rs`.
* Added integration tests in `crates/srx-store/tests/v2_migration.rs` and `crates/srx-agent/tests/v2_loop_usage.rs`, and updated `srx-store/tests/store.rs` to assert `KERNEL_V2_TABLE_COUNT` (`52`) while keeping `srx-audit.db` frozen at `7`.
