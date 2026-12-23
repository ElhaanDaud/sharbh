<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-0004-7000-8000-000000000004"
key = "t-zed-wave3-dap-remote-wasm"
kind = "task"
title = "Wire DAP debugger UI, REPL, SSH/WSL/DevContainer remote, and WASM extensions"
status = "done"
priority = "p0"
epic = "e-cp0h-zed-parity"
depends_on = ["t-zed-wave1-editor-lsp"]
labels = ["checkpoint-0h", "zed-parity", "wave-3"]

[ext]
checkpoint = "0H"
crates = ["srx-debug", "srx-remote", "srx-wasm", "srx-wit", "srx-sandbox", "srx-ui"]
freeze = ["FF-110", "FF-111", "FF-113", "FF-162", "FF-164", "FF-166"]
milestone = "v0.1.0"
spec = "features/freeze.md"
```

# Wire DAP debugger UI, REPL, SSH/WSL/DevContainer remote, and WASM extensions

## Scope

Wire `srx-debug`, `srx-remote`, `srx-wasm`, and `srx-wit` crates into live `srx-ui` workflows for `v0.1.0`.

## Acceptance Criteria

* Render DAP breakpoints, conditional/logpoints, call stack, variables, watch, step controls, and debug console.
* Connect trust-gated interactive REPL and `devcontainer.json` sessions alongside SSH and WSL 2 remote projects.
* Load sandboxed `WASI 0.3` extensions with symlink-safe tar extraction (`CVE-2026-27976` mitigation).

## Summary of Changes

* Added clean-room USTAR `tar` extractor (`srx-wasm::archive`) blocking symlinks, hardlinks, device nodes, FIFOs, PAX/GNU overrides, traversal paths, duplicates, and size bombs (`CVE-2026-27976`).
* Added passive `devcontainer.json` JSONC parser and trust-gated session planner (`srx-remote::devcontainer`) rejecting privileged flags, host namespaces, and Docker socket mounts.
* Added `K-INV-15`-compliant `DapWorkbenchModel`, `ReplWorkbenchModel`, `RemoteWorkbenchModel`, and `ExtensionWorkbenchModel` in `srx-ui::zed_runtime` with palette entries in `gpui_app.rs`.
