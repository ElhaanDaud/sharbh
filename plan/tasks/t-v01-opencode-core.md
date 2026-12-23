<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a29f00-2222-7000-8000-000000000002"
key = "t-v01-opencode-core"
kind = "task"
title = "Implement OpenCode core RPCs, LLM catalog, tools, CLI, and TUI parity"
status = "done"
priority = "p0"
epic = "e-v01-opencode"
depends_on = ["t-v01-antigravity-parity"]
labels = ["opencode", "core", "cli", "tui", "v0.1.0"]

[ext]
checkpoint = "0I"
crates = ["srx-proto", "srx-store", "srxd", "srx-llm", "srx-agent", "srx-mcp", "srx-tui", "srx"]
freeze = ["FF-175", "FF-176", "FF-177", "FF-178", "FF-179"]
milestone = "v0.1.0"
```

# Implement OpenCode core RPCs, LLM catalog, tools, CLI, and TUI parity

## Scope

* Add OpenCode RPC opcodes `0x0080..=0x0096` (range `0x0080..=0x009F`), `srx-store` CRUD over `user_version = 1` tables, and `srxd` handlers with strict Ed25519 checks.
* Expand `srx-llm` to 42 providers (43 entries) with `OpenAiResponses`, `GoogleGemini`, and `AwsBedrockConverse` streaming.
* Add built-in workspace tools in `srx-agent` and StreamableHTTP MCP helpers in `srx-mcp`.
* Add OpenCode CLI flags/subcommands (zero `--yolo`) and `srx-tui` composer, 36 JSON themes, pickers, and live daemon chat.
