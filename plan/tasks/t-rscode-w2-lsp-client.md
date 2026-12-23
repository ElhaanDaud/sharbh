<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2a21b-7a3c-76e7-949c-3fa0443bad22"
key = "t-rscode-w2-lsp-client"
kind = "task"
title = "Implement pure-Rust JSON-RPC 2.0 LSP client in srx-index over DefaultLspPool"
status = "done"
priority = "p0"
epic = "e-cp0g-rscode-parity"
depends_on = ["t-rscode-w1-editor-core", "t-crate-srx-verify-index"]

[ext]
checkpoint = "0G"
crates = ["srx-index", "srx-editor"]
freeze = ["FF-147"]
milestone = "v0.1.0"
spec = "specs/agent.md"
```

# Implement pure-Rust JSON-RPC 2.0 LSP client in srx-index over DefaultLspPool

## Scope

Implement a pure-Rust JSON-RPC 2.0 LSP client inside `crates/srx-index` wired to `DefaultLspPool` and `srx-sandbox` (`FF-147`).
Support diagnostics, hover, completion, signature help, go-to definitions/implementations, references, call/type hierarchy, document/workspace symbols, code actions, rename/bulk edits, inlay hints, code lens, semantic tokens, linked editing, document colors, and formatting.
Flush `HostSyncState` edits before LSP queries and convert UTF-16 positions cleanly through `srx-editor`.

## Acceptance Criteria

* Bound frame sizes, response queues, and per-worktree LSP RSS via `DefaultLspPool`.
* Sandbox spawned language servers with zero ambient credential leakage.

## Verification

* `cargo test -p srx-index -p srx-editor`
* `cargo clippy -p srx-index -p srx-editor --all-targets -- -D warnings`
