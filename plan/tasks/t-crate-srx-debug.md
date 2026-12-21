<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-2006-7000-8000-000000000416"
key = "t-crate-srx-debug"
kind = "task"
title = "Implement srx-debug DAP debugger, disassembly view, and probe store"
status = "done"
priority = "p2"
epic = "e-v04-debug-wasm"
depends_on = ["t-v04-schema-v4-mdm"]
labels = ["v0.4.0", "debug", "dap"]

[ext]
checkpoint = "4C"
crates = ["srx-debug", "srx-editor", "srx-ui", "srx-store"]
freeze = ["FF-056"]
milestone = "v0.4.0"
spec = "specs/agent.md"
```

# Implement srx-debug DAP debugger, disassembly view, and probe store

## Scope

Create `srx-debug` for sandboxed DAP debugging, disassembly rendering, and hypothesis probe persistence.

* Implement DAP session control, breakpoint state, disassembly view, and ANSI debug console (`FF-056`).
* Persist `debug_hypotheses` and `debug_probes` inside `srx-kernel.db` (`user_version = 4`).
* Confine local debug adapters inside the active workspace sandbox tier.

## Acceptance Criteria

* Pass `V-DBG-01..03` confinement, probe persistence, and crash-recovery checks.
* Redact detected secrets from debug console output before storage or agent prompts.
* Reject debug adapter paths outside allowlisted executables.

## Extensive Verification Plan

* Add unit tests for DAP framing, disassembly formatting, and probe store CRUD.
* Add integration tests for sandboxed mock DAP adapter sessions and secret scrubbing.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
