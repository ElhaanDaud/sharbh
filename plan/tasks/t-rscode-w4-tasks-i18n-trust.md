<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2a21b-7bb9-775d-8963-41abdedf3192"
key = "t-rscode-w4-tasks-i18n-trust"
kind = "task"
title = "Implement Tasks runner, Output channels, Process Explorer, multi-root workspaces, profiles, trust, and i18n"
status = "done"
priority = "p1"
epic = "e-cp0g-rscode-parity"
depends_on = ["t-rscode-w3-workbench-kit"]

[ext]
checkpoint = "0G"
crates = ["srx-kernel", "srx-kit", "srx-pty"]
freeze = ["FF-070", "FF-150", "FF-152"]
milestone = "v0.1.0"
spec = "specs/surfaces.md"
```

# Implement Tasks runner, Output channels, Process Explorer, multi-root workspaces, profiles, trust, and i18n

## Scope

Implement Tasks Runner (`.srx/tasks.toml` and one-way `.vscode/tasks.json` import, problem matchers, compound tasks), Output Channels, and Process Explorer (`FF-152`).
Add multi-root workspace manifests, profile templates, Workspace Trust editor state (`FF-150`), and i18n display-language lookup and packs (`FF-070`).

## Acceptance Criteria

* Route task execution through `srx-sandbox` and `srx-pty`; never auto-run untrusted repository tasks.
* Load non-active locale packs outside `srx-kit` core.

## Verification

* `cargo test -p srx-kernel -p srx-kit -p srx-pty`
* `cargo clippy -p srx-kernel -p srx-kit -p srx-pty --all-targets -- -D warnings`
