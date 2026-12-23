<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-0003-7000-8000-000000000003"
key = "t-zed-wave2-tasks-git-ai"
kind = "task"
title = "Implement Zed tasks runner, Git hunk UI, edit prediction, Agent Panel, and CLI flags"
status = "done"
priority = "p0"
epic = "e-cp0h-zed-parity"
depends_on = ["t-zed-wave1-editor-lsp"]
labels = ["checkpoint-0h", "zed-parity", "wave-2"]

[ext]
checkpoint = "0H"
crates = ["srx-kernel", "srx-pty", "srx-vcs", "srx-llm", "srx-agent", "srx-mcp", "srx-ui", "srx"]
freeze = ["FF-160", "FF-161", "FF-165"]
milestone = "v0.1.0"
spec = "features/freeze.md"
```

# Implement Zed tasks runner, Git hunk UI, edit prediction, Agent Panel, and CLI flags

## Scope

Implement Wave 2 Zed parity across tasks, inline edit prediction, inline assistant, Agent Panel, Git panel, and `srx` CLI flags.

## Acceptance Criteria

* Load `.srx/tasks.toml` and import Zed `tasks.json` as passive data with trust gates before execution.
* Wire inline gutter diff hunks, hunk/line staging, amend, stash, blame, and hosting permalinks.
* Wire live edit prediction, inline assistant diff preview, and Agent Panel profiles (`write`, `ask`, `minimal`) with `Cedar` policy gates.
* Support `srx [path[:line[:col]]]`, `--wait`, `--diff`, `--add`, `--new`, stdin `-`, and validated SSH remote URIs.

## Summary of Changes

* Added `.srx/tasks.toml` parsing, passive Zed `tasks.json` JSONC import, `$ZED_*` typed `argv` expansion, and workspace trust gating in `srx-kernel`.
* Added inline gutter diff hunks, single-hunk and single-line staging patches, hunk revert, SSH-signed commit draft validation, stash/blame types, and 5-provider HTTPS permalink normalization in `srx-vcs`.
* Added Zed open CLI flags (`path[:line[:col]]`, `--wait`, `--diff`, `--add`, `--new`, stdin `-`, and validated `ssh://` URIs) in `srx`.
* Added `EditPredictionController`, `InlineAssistantController`, and Cedar-gated `AgentPanelController` (`Write`/`Ask`/`Minimal`) in `srx-ui::zed_ai` with palette actions in `gpui_app.rs`.
