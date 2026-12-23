<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2a500-1111-7000-8000-000000000002"
key = "t-t3code-w1-proto-kernel-daemon"
kind = "task"
title = "Add Thread Hub RPCs, fail-closed t3.json importer, and srxd handlers"
status = "done"
priority = "p0"
epic = "e-cp0j-t3code-parity"
labels = ["t3code", "proto", "kernel", "srxd", "v0.1.0"]

[ext]
checkpoint = "0J"
crates = ["srx-proto", "srx-kernel", "srxd"]
freeze = ["FF-189", "FF-190", "FF-191", "FF-192", "FF-193", "FF-194"]
milestone = "v0.1.0"
```

# Add Thread Hub RPCs, fail-closed `t3.json` importer, and `srxd` handlers

## Scope

* Add `no_std` RPC opcodes and DTOs for worktree commit/push/PR-draft (`0x0027..=0x0029`), pair approve (`0x0055`), and Thread Hub/queue/handoff/checkpoints (`0x00A0..=0x00A9`).
* Implement fail-closed one-way `t3.json` importer in `crates/srx-kernel/src/t3_import.rs` with loopback `previewUrl` enforcement and untrusted hook neutralization.
* Add durable `STRICT` SQLite tables (`threads`, `thread_queue`, `thread_checkpoints`), `paired_devices.approved` migration, hardened Git actions, and `AirgapLocal` push guard in `srxd`.
