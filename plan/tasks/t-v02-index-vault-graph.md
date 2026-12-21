<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4c85-72fc-ae40-c08d05045ee2"
key = "t-v02-index-vault-graph"
kind = "task"
title = "Expand srx-index SCIP semantic call graphs and ai-vault transcript search"
status = "todo"
priority = "p1"
epic = "e-v02-platform"
depends_on = ["t-v02-schema-v2-loop"]
labels = ["v0.2.0", "index", "agent"]

[ext]
checkpoint = "2A"
crates = ["srx-index", "srx-store", "srx-agent"]
freeze = ["FF-005", "FF-017", "FF-119"]
milestone = "v0.2.0"
spec = "specs/agent.md"
```

# Expand srx-index SCIP semantic call graphs and ai-vault transcript search

## Scope

Expand `srx-index` with full SCIP semantic call graphs and add secret-scrubbed `ai-vault` transcript search.

* Upgrade `srx-index` from `GraphCompleteness::Partial` to full SCIP semantic call graphs (`FF-017`).
* Add `imported_transcript_manifests` (`trust_rank = 0`) for multi-CLI `ai-vault` search (`FF-005`).
* Add read-only external conversation import for user-selected files (`FF-119`).
* Run `SecretMatcher` scrubbing before indexing and keep `.gitignore` and `.env` exclusions enforced.

## Acceptance Criteria

* Never read browser cookies, foreign SQLite databases, or `.env` files.
* Tag every imported transcript and conversation with `TrustRank::UntrustedExternal` (`0`).
* Keep `srx-index` outside `srxd`'s crate dependency graph.

## Extensive Verification Plan

* Add unit tests for call-graph traversal bounds, transcript manifest schemas, and secret scrub paths.
* Add integration tests for CQRS rebuild, cross-CLI FTS5 search, and refusal of foreign DBs or symlinks.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
