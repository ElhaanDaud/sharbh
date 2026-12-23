<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-0005-7000-8000-000000000005"
key = "t-zed-wave4-collab-polish"
kind = "task"
title = "Wire P2P loro CRDT editing, follow mode, channels, and iroh calls"
status = "done"
priority = "p1"
epic = "e-cp0h-zed-parity"
depends_on = ["t-zed-wave2-tasks-git-ai", "t-zed-wave3-dap-remote-wasm"]
labels = ["checkpoint-0h", "zed-parity", "wave-4"]

[ext]
checkpoint = "0H"
crates = ["srx-collab", "srx-ui"]
freeze = ["FF-105", "FF-163"]
milestone = "v0.1.0"
spec = "specs/collab.md"
```

# Wire P2P loro CRDT editing, follow mode, channels, and iroh calls

## Scope

Wire `srx-collab` (`loro`, `iroh`, `str0m`) into `srx-ui` for self-hosted collaborative editing without Zed Cloud.

## Acceptance Criteria

* Sync multi-peer editor buffers, cursors, and follow mode over signed `loro` CRDT deltas.
* Provide channels and audio-first peer calls with zero external Zed Cloud dependency.

## Summary of Changes

* Added `PeerCursorState`, cycle-free `FollowModeState`, `CollabChannelTree`, `AudioCallRoom`, and Zed Cloud endpoint rejection in `srx-collab::live`.
* Added `K-INV-15`-compliant `CollabWorkbenchModel` in `srx-ui::zed_collab` with TV kiosk read-only guards and Collab palette entries in `gpui_app.rs`.
