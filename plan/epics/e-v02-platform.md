<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4a99-7591-9215-e8a54fce5341"
key = "e-v02-platform"
kind = "epic"
title = "v0.2.0 Schema v2, Semantic Call Graph, Multi-Forge, and Plan UI"
status = "done"
priority = "p1"

[ext]
checkpoint = "2A"
milestone = "v0.2.0"
```

# v0.2.0 Schema v2, Semantic Call Graph, Multi-Forge, and Plan UI

## Scope

Deliver `v0.2.0` platform upgrades across schema migration, semantic indexing, multi-forge integrations, and interactive workbench UI.

* Migrate `srx-kernel.db` forward to `user_version = 2` with backup protection and unified `/loop` state.
* Expand `srx-index` SCIP semantic call graphs and secret-scrubbed `ai-vault` transcript search.
* Add GitLab, Bitbucket, Azure DevOps, Gitea, bidirectional tracker APIs, and interactive Plan DAG views.

## Verification Gates

* Pass `user_version = 1 -> 2` migration tests, rollback backup checks, and `srx-proxy --broker` token isolation tests.
* Pass all workspace tests, `cargo deny check licenses bans sources`, and crate isolation checks.
