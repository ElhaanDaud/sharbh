<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a29f00-2222-7000-8000-000000000001"
key = "e-v01-opencode"
kind = "epic"
title = "OpenCode, Desktop, and Mobile Parity for v0.1.0"
status = "done"
priority = "p0"

[ext]
checkpoint = "0I"
milestone = "v0.1.0"
```

# OpenCode, Desktop, and Mobile Parity for `v0.1.0`

## Scope

Deliver clean-room pure-Rust parity for OpenCode, OpenCode Desktop, and OpenCode Mobile in Sharbh `v0.1.0` (`38` crates, `16` desktop binaries).

## Verification Gates

* Pass unit, integration, clippy, and isolation checks for every crate touched by OpenCode parity.
* Keep `srxd` free of `rustls`, `iroh`, `wasmtime`, `libwebkit*`, and `openssl-sys`.
* Keep Section 12 refusals enforced across CLI, desktop, web, and mobile surfaces.
