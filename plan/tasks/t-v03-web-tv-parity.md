<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-1003-7000-8000-000000000313"
key = "t-v03-web-tv-parity"
kind = "task"
title = "Complete srx-web wasm32 client and 10-foot TV focus parity"
status = "done"
priority = "p2"
epic = "e-v03-collab-web"
depends_on = ["t-v03-schema-v3-sync", "t-v02-editor-plan-ui"]
labels = ["v0.3.0", "web", "tv", "ui"]

[ext]
checkpoint = "3A"
crates = ["srx-web", "srx-kit", "srx-ui", "srx-drive"]
freeze = ["FF-080", "FF-106"]
milestone = "v0.3.0"
spec = "specs/surfaces.md"
```

# Complete srx-web wasm32 client and 10-foot TV focus parity

## Scope

Complete the `srx-web` `wasm32` client bundle and 10-foot TV directional focus parity across surfaces.

* Ship one `srx-web` `wasm32` bundle (`<= 2.0 MiB` gzip) with DOM, `Canvas2D`, and direct `web-sys` WebGPU `GlyphGrid` (`FF-106`).
* Enforce strict CSP and connect only to authenticated `srxd` or `srx-relay` endpoints.
* Complete `srx-kit::tv` 10-foot directional focus profile across `--kiosk-tv` and `srx-web?mode=tv` (`FF-080`).

## Acceptance Criteria

* Keep `srx-web` free of `wgpu`, `naga`, `vello`, `tree-sitter`, and persistent browser storage tokens.
* Pass `VER-SURF-01..52` checks at `390`, `768`, and `1440 px` viewports.
* Enforce read-only kiosk role rules on TV surfaces.

## Extensive Verification Plan

* Add unit and integration tests for CSP headers, WebGPU failover markers, TV directional focus traversal, and bundle size caps.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo xtask gui check`.
