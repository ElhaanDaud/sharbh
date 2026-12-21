<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-0004-7000-8000-000000000403"
key = "e-v04-debug-wasm"
kind = "epic"
title = "DAP Debugger and WASI 0.3 WASM Plugin Host (srx-debug, srx-wasm, srx-wit)"
status = "done"
priority = "p2"

[ext]
checkpoint = "4C"
milestone = "v0.4.0"
```

# DAP Debugger and WASI 0.3 WASM Plugin Host (srx-debug, srx-wasm, srx-wit)

## Scope

Deliver `v0.4.0` DAP debugging, probe persistence, and `WASI 0.3` AOT plugin hosting.

* Implement `srx-debug` with DAP sessions, disassembly view, ANSI console, and `debug_hypotheses`/`debug_probes` storage.
* Implement `srx-wasm` and `srx-wit` with `wasmtime` fuel limits, signed manifests, and Codemode tool chaining.

## Verification Gates

* Pass `V-DBG-01..03` debugger confinement and probe persistence tests.
* Pass WASM fuel-limit exhaustion, unsigned-manifest refusal, and capability-boundary tests.
