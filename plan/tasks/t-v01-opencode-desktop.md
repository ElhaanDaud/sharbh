<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a29f00-2222-7000-8000-000000000003"
key = "t-v01-opencode-desktop"
kind = "task"
title = "Implement OpenCode Desktop OS shell, UI state, and strict-CSP web shell"
status = "done"
priority = "p0"
epic = "e-v01-opencode"
depends_on = ["t-v01-opencode-core"]
labels = ["opencode", "desktop", "web", "v0.1.0"]

[ext]
checkpoint = "0I"
crates = ["srx-sys", "srx-ui", "srx-web", "srx-voice"]
freeze = ["FF-184", "FF-185"]
milestone = "v0.1.0"
```

# Implement OpenCode Desktop OS shell, UI state, and strict-CSP web shell

## Scope

* Add zero-`unsafe` `srx-sys::desktop` (`DesktopNotifier`, `KeepAwakeGuard`, `OsClipboard`, `ExternalLauncher`).
* Add `OpenCodeDeskState` mounted on `SharbhDesktopView` and `DesktopDaemonClient` RPC helpers in `srx-ui`.
* Ship strict-CSP `crates/srx-web/index.html` with zero browser storage or service workers.
