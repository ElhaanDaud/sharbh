<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-0001-7000-8000-000000000001"
key = "e-cp0h-zed-parity"
kind = "epic"
title = "Complete Zed Editor Parity in v0.1.0"
status = "done"
priority = "p0"

[ext]
checkpoint = "0H"
milestone = "v0.1.0"
```

# Complete Zed Editor Parity in v0.1.0

## Scope

Promote full clean-room `MIT` Zed Editor and Zed Delta parity into `v0.1.0` (`36` crates, layered atop RSCode Checkpoint `0G`).
Promote `srx-collab` and `srx-remote` into Checkpoint `0H`.
Refuse all `GPL-3.0`/`AGPL-3.0` crates (`zed`, `delta-claude`), proprietary `DeltaDB`, Zed Cloud billing, and telemetry.

## Verification Gates

* Pass all workspace checks, clippy, and unit tests for every wave task.
* Pass `cargo xtask docs check`, `cargo xtask track check`, and `cargo xtask validate`.
