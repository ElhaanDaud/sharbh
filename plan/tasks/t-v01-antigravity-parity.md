<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a29f00-1111-7000-8000-000000000002"
key = "t-v01-antigravity-parity"
kind = "task"
title = "Implement Antigravity ADE, IDE, and CLI parity across v0.1.0 crates"
status = "done"
priority = "p0"
epic = "e-v01-antigravity"
depends_on = ["t-crate-srx-verify-index"]
labels = ["antigravity", "ade", "ide", "cli", "v0.1.0"]

[ext]
checkpoint = "0F"
crates = ["srx-proto", "srx-store", "srx-webview", "srxd", "srx-agent", "srx-mcp", "srx-editor", "srx-kit", "srx-tui", "srx", "srx-ui"]
freeze = ["FF-034", "FF-095", "FF-096", "FF-097", "FF-137", "FF-138", "FF-139", "FF-140", "FF-141", "FF-142", "FF-143", "FF-144"]
milestone = "v0.1.0"
```

# Implement Antigravity ADE, IDE, and CLI parity across `v0.1.0` crates

## Scope

* Promote `srx-webview` and `/schedule` automations into `v0.1.0` (`31` crates, `14` desktop binaries).
* Implement `srx acp` JSON-RPC 2.0 server, full slash commands, `@` mentions, and CLI flags/subcommands.
* Implement Tab Supercomplete/Jump/Import, `Cmd+I` inline command, code lenses, visual diff overlays, and diagnostic auto-fix in `srx-editor`.
* Implement plan-execute orchestrator, dynamic subagents, `/learn`, plugin bundles, hooks, and sidecar validation in `srx-agent` and `srx-mcp`.
* Implement ADE Chat Canvas, collapsible Auxiliary Pane, Schedules, Plugins, Browser IPC, and searchable Settings in `srx-kit` and `srx-ui`.
