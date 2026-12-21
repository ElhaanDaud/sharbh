<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-0001-7000-8000-000000000301"
key = "e-v03-collab-web"
kind = "epic"
title = "Team Collab, Schema v3, Web WASM, and TV Parity (srx-collab, srx-web)"
status = "todo"
priority = "p2"

[ext]
checkpoint = "3A"
milestone = "v0.3.0"
```

# Team Collab, Schema v3, Web WASM, and TV Parity (srx-collab, srx-web)

## Scope

Deliver `v0.3.0` collaboration, schema migration, Web client, and 10-foot TV focus parity.

* Migrate `srx-kernel.db` forward to `user_version = 3` with the `sync_queue` table.
* Implement `srx-collab` with `loro` CRDT workspaces, `SSHSIG` COBs, and P2P sync.
* Complete the `srx-web` `wasm32` bundle and `srx-kit::tv` directional focus profile.

## Verification Gates

* Pass `user_version = 2 -> 3` migration tests and downgrade refusal checks.
* Pass `SSHSIG` verification, `AirgapLocal` `BEP 14` block, and `srx-web` `<= 2.0 MiB` gzip checks.
