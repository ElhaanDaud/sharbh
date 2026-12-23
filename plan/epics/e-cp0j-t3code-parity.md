<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2a500-1111-7000-8000-000000000001"
key = "e-cp0j-t3code-parity"
kind = "epic"
title = "T3 Code Control-Plane and Multi-Surface Parity for v0.1.0"
status = "done"
priority = "p0"

[ext]
checkpoint = "0J"
milestone = "v0.1.0"
```

# T3 Code Control-Plane and Multi-Surface Parity for `v0.1.0`

## Scope

Deliver clean-room, `Apache-2.0` pure-Rust T3 Code (`pingdotgg/t3code`, `v0.1.17`) parity in Sharbh `v0.1.0` (`38` crates, Checkpoint `0J`, `FF-187`–`FF-194`).
Reuse `srx-web` promoted in Checkpoint `0I` (`38 + 3 + 0 + 3 = 44`).
Keep all `AGENTS.md` bans: zero Electron or Node.js runtime, zero unsandboxed `t3.json` auto-run hooks, zero hosted relay default, and zero browser storage tokens in `srx-web`.

## Verification Gates

* Pass `srx-proto`, `srx-kernel`, `srxd`, `srx`, `srx-web`, `srx-relay`, `srx-kit`, `srx-tui`, and `srx-ui` tests and clippy checks.
* Pass `cargo xtask docs check`, `cargo xtask backlog check`, `cargo xtask validate`, and `cargo xtask gui check`.
