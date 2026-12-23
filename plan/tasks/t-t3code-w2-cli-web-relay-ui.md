<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2a500-1111-7000-8000-000000000003"
key = "t-t3code-w2-cli-web-relay-ui"
kind = "task"
title = "Wire srx lifecycle CLI, srx-web/relay routes, and TUI/Desktop controls"
status = "done"
priority = "p0"
epic = "e-cp0j-t3code-parity"
depends_on = ["t-t3code-w1-proto-kernel-daemon"]
labels = ["t3code", "cli", "web", "relay", "ui", "v0.1.0"]

[ext]
checkpoint = "0J"
crates = ["srx", "srx-web", "srx-relay", "srx-kit", "srx-tui", "srx-ui"]
freeze = ["FF-187", "FF-188", "FF-189", "FF-190", "FF-191", "FF-192", "FF-193", "FF-194"]
milestone = "v0.1.0"
```

# Wire `srx` lifecycle CLI, `srx-web`/`srx-relay` routes, and TUI/Desktop controls

## Scope

* Add `srx up`, `srx serve`, `srx status`, `srx connect`, `srx thread`, `srx import-t3`, `srx worktree commit|push|pr-draft`, and `srx pair approve` with `SRX_HOST`/`SRX_PORT`/`SRX_PORT_OFFSET`/`SRX_INSTANCE`.
* Add authenticated Thread Hub, checkpoint, commit/push/PR-draft, and device-approval routes in `srx-web` and `srx-relay` with zero browser storage tokens (`INV-SURF-06`).
* Add `DeviceApprovalPolicy`, TUI slash commands, and `srx-ui` live Thread Hub actions.
