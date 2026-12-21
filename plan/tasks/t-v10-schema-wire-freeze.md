<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-3004-7000-8000-000000001014"
key = "t-v10-schema-wire-freeze"
kind = "task"
title = "Freeze wire protocol 1.0 golden frames and primary SQLite schemas"
status = "done"
priority = "p2"
epic = "e-v10-ga-graduation"
depends_on = ["t-crate-srx-debug", "t-v10-fuzz-miri-suite", "t-v10-sbom-release-attest", "t-v10-soak-rss-harness"]
labels = ["v1.0.0", "wire", "schema"]

[ext]
checkpoint = "10A"
crates = ["srx-proto", "srx-store", "srx-index", "srx-oracle", "srx-collab"]
milestone = "v1.0.0"
spec = "specs/proto.md"
```

# Freeze wire protocol 1.0 golden frames and primary SQLite schemas

## Scope

Freeze Sharbh wire contracts and primary database schemas for `v1.0.0`.

* Lock wire protocol `1.0` golden frame fixtures and deprecation window rules.
* Freeze schemas for `srx-kernel.db`, `srx-audit.db`, `srx-index.db`, `srx-oracle.db`, and `srx-collab.db`.
* Verify drop-and-rebuild safety for `srx-verify.db` and `srx-advisory.db` caches.

## Acceptance Criteria

* Reject any unapproved breaking change to frozen golden frames or primary SQLite DDL.
* Document forward-migration and deprecation windows across all five primary databases.

## Extensive Verification Plan

* Run golden frame decode/encode checks and database schema snapshot tests.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
