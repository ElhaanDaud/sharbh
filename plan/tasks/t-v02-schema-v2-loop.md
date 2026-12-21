<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4c36-7907-81d6-6b5843f943e4"
key = "t-v02-schema-v2-loop"
kind = "task"
title = "Migrate srx-kernel.db to user_version 2 with unified /loop and usage parsers"
status = "todo"
priority = "p1"
epic = "e-v02-platform"
depends_on = ["t-crate-srx-verify-index"]
labels = ["v0.2.0", "kernel", "store", "agent"]

[ext]
checkpoint = "2A"
crates = ["srx-store", "srx-kernel", "srx-agent"]
freeze = ["FF-023", "FF-032", "FF-034", "FF-135"]
milestone = "v0.2.0"
spec = "specs/kernel.md"
```

# Migrate srx-kernel.db to user_version 2 with unified /loop and usage parsers

## Scope

Migrate `srx-kernel.db` from `user_version = 1` to `2` and activate unified `/loop` persistence and local usage parsers.

* Add forward-only `user_version = 1 -> 2` migration with a `VACUUM INTO` backup kept through a `10 s` boot gate.
* Refuse downgrades when `user_version` exceeds the binary schema version.
* Activate `file_edit_intents`, unified `/loop` (`50` generations; merges `FF-023` and `FF-135`), and `local_automations` tables.
* Add bounded local usage log parsers (`FF-032`) with `SecretMatcher` redaction.

## Acceptance Criteria

* Failed migrations leave the original `user_version = 1` database intact via backup restore.
* All new tables use `STRICT` SQLite and reject plaintext secrets.
* Usage parsers stay local, bound memory, and redact detected secrets before storage.

## Extensive Verification Plan

* Add unit tests for migration SQL, downgrade refusal, `50`-generation `/loop` caps, and usage redaction.
* Add integration tests for crash recovery across the `10 s` boot gate and restart persistence.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
