<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2a21b-7898-760e-b071-513bfec7e9a4"
key = "e-cp0g-rscode-parity"
kind = "epic"
title = "RSCode Complete Pure-Rust IDE Parity for v0.1.0"
status = "in_progress"
priority = "p0"

[ext]
checkpoint = "0G"
milestone = "v0.1.0"
```

# RSCode Complete Pure-Rust IDE Parity for v0.1.0

## Scope

Deliver complete clean-room pure-Rust IDE parity with RSCode (`rokartur/rscode`) inside Sharbh `v0.1.0` (`34` crates, Checkpoint `0G`).
Promote `srx-debug`, `srx-wasm`, and `srx-wit` into `v0.1.0` (`34 + 3 + 2 + 5 = 44`; `srx-webview` shipped in `0F`).
Keep all `AGENTS.md` bans: zero Bun/Node `exthost`, zero C `onig`/`textmate`, zero `wasmtime` tree-sitter in the editor loop, zero bundled `OFL-1.1` fonts, and zero in-process OS WebViews inside `srx-ui`.

## Verification Gates

* Pass `VER-SURF-55` and `VER-SURF-68` across `srx-editor`, `srx-index`, `srx-kit`, `srx-ui`, `srx-debug`, `srx-webview`, and `srx-wasm`.
* Pass `cargo xtask docs check`, `cargo xtask backlog check`, `cargo xtask flow agents check`, and Cargo license checks.
