<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-1001-7000-8000-000000000311"
key = "t-v03-schema-v3-sync"
kind = "task"
title = "Migrate srx-kernel.db to user_version 3 with sync_queue table"
status = "todo"
priority = "p2"
epic = "e-v03-collab-web"
depends_on = ["t-v02-schema-v2-loop"]
labels = ["v0.3.0", "kernel", "store"]

[ext]
checkpoint = "3A"
crates = ["srx-store", "srx-kernel"]
freeze = ["FF-105", "FF-131"]
milestone = "v0.3.0"
spec = "specs/kernel.md"
```

# Migrate srx-kernel.db to user_version 3 with sync_queue table

## Scope

Migrate `srx-kernel.db` forward from `user_version = 2` to `3` and add the `STRICT` `sync_queue` table.

* Add forward-only `user_version = 2 -> 3` migration with a `VACUUM INTO` backup kept through a `10 s` boot gate.
* Refuse downgrades when `user_version` exceeds the binary schema version.
* Add typed record structs and bounded CRUD methods for `sync_queue`.

## Acceptance Criteria

* Failed migrations restore the original `user_version = 2` backup intact.
* The `sync_queue` table uses `STRICT` SQLite and rejects oversized payloads or plaintext secrets.
* Existing `v1` and `v2` tables remain compatible without data loss.

## Extensive Verification Plan

* Add integration tests for `v2 -> v3` backup retention, rollback restore, downgrade refusal, and `sync_queue` CRUD.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test -p srx-store -p srx-kernel`.
