<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-2001-7000-8000-000000000411"
key = "t-v04-schema-v4-mdm"
kind = "task"
title = "Migrate srx-kernel.db to user_version 4 with OrgMdm, tar archive, and updater"
status = "done"
priority = "p2"
epic = "e-v04-remote-cluster"
depends_on = ["t-v03-schema-v3-sync"]
labels = ["v0.4.0", "store", "policy", "sys"]

[ext]
checkpoint = "4A"
crates = ["srx-store", "srx-kernel", "srx-policy", "srx-sys", "srx-sandbox"]
freeze = ["FF-010", "FF-011", "FF-078", "FF-120"]
milestone = "v0.4.0"
spec = "specs/kernel.md"
```

# Migrate srx-kernel.db to user_version 4 with OrgMdm, tar archive, and updater

## Scope

Migrate `srx-kernel.db` forward to `user_version = 4` and complete OS policy, archive, and signed updater primitives.

* Add forward-only `user_version = 3 -> 4` migration with `cache_ledger`, `cloud_leases`, `debug_hypotheses`, and `debug_probes` (`FF-120`).
* Activate root-owned `O_NOFOLLOW` `ConfigLayer::OrgMdm` loading with Ed25519 signature pins (`FF-011`).
* Add deterministic USTAR/PAX tar archive writer and safe extractor (`FF-010`).
* Add opt-in `ocpatch-v1` Zstd delta updater verified through `srx-proxy` and Ed25519 hashes (`FF-078`).

## Acceptance Criteria

* Failed `v3 -> v4` migrations restore the `user_version = 3` backup intact.
* Tar extraction rejects absolute paths, parent traversal, and symlink escapes.
* The delta updater stays disabled until explicit user opt-in.

## Extensive Verification Plan

* Add integration tests for `v3 -> v4` migration, `OrgMdm` ownership/symlink checks, tar traversal rejection, and updater signature checks.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
