<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4ae8-73e6-bc1e-1c195865e221"
key = "e-v02-browser-design"
kind = "epic"
title = "Out-of-Process WebView and Design Mode (srx-webview, srx-design)"
status = "todo"
priority = "p1"

[ext]
checkpoint = "2B"
milestone = "v0.2.0"
```

# Out-of-Process WebView and Design Mode (srx-webview, srx-design)

## Scope

Ship the out-of-process browser (`srx-webview`) and visual Design Mode (`srx-design`) crates for `v0.2.0`.

* Keep `libwebkit*`, `libgtk*`, and `WebView2` completely outside `srx-ui`.
* Isolate browser profiles, loopback proxy traffic, autofill vault access, and `@eN` accessibility refs.
* Provide workspace-confined source-map inspection and DOM secret stripping in `srx-design`.

## Verification Gates

* Verify `cargo tree -p srx-ui` contains zero OS WebView libraries.
* Pass out-of-process IPC, SSRF, origin-check, and DOM secret-scrub tests.
