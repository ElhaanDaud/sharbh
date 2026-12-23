<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2a21b-7d67-738f-b5e4-2037ae93eb6a"
key = "t-rscode-w6-ui-debug-test-nb-ext"
kind = "task"
title = "Wire DAP debug, Test Explorer, Notebooks, out-of-process Webview, and WASI plugins into srx-ui"
status = "done"
priority = "p1"
epic = "e-cp0g-rscode-parity"
depends_on = ["t-rscode-w4-tasks-i18n-trust", "t-rscode-w5-ui-workbench-editor", "t-crate-srx-debug", "t-crate-srx-webview", "t-crate-srx-wasm-wit"]

[ext]
checkpoint = "0G"
crates = ["srx-ui", "srx-debug", "srx-webview", "srx-wasm", "srx-drive"]
freeze = ["FF-054", "FF-055", "FF-056", "FF-095", "FF-116", "FF-153", "FF-154"]
milestone = "v0.1.0"
spec = "specs/surfaces.md"
```

# Wire DAP debug, Test Explorer, Notebooks, out-of-process Webview, and WASI plugins into srx-ui

## Scope

Wire interactive `srx-ui` views for Checkpoint `0G` IDE subsystems (`FF-054`, `FF-055`, `FF-056`, `FF-095`, `FF-116`, `FF-153`, `FF-154`):
* DAP Debug (`Variables`, `Watch`, `Call Stack`, `Breakpoints`, `Disassembly`, `Debug Console`, `Inline Values`).
* Test Explorer (`Tree`, `Peek`, `Coverage Gutter`) and Jupyter Notebooks (`Cells`, `Kernel Picker`, `Outputs`, `Outline`, `Variables`).
* Out-of-process `srx-webview` panels/views, Simple Browser, visual PDF, Markdown scroll sync, Media Carousel, and `WASI 0.3` `srx-wasm`/`srx-wit` Plugins view.

## Acceptance Criteria

* Keep `srx-webview` out of process (`srx-ui` holds zero WebView OS linkage).
* Gate notebook kernels behind trust grants and plugin installs behind signed manifests.

## Verification

* `cargo test -p srx-ui -p srx-debug -p srx-webview -p srx-wasm -p srx-drive`
* `cargo clippy -p srx-ui -p srx-debug -p srx-webview -p srx-wasm --all-targets -- -D warnings`
