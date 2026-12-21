<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4be3-78e9-b120-56f316724916"
key = "t-def-005-gpu-a11y-gates"
kind = "task"
title = "Close DEF-005 with real-GPU W1-W4, W5 Web, and AccessKit latency gates"
status = "todo"
priority = "p1"
epic = "e-def-gates"
depends_on = ["t-crate-srx-ui"]
labels = ["deferred", "surfaces", "perf"]

[ext]
checkpoint = "0F"
crates = ["srx-drive", "srx-ui", "srx-web", "srx-kit"]
freeze = ["FF-067", "FF-068"]
milestone = "v0.1.0"
spec = "specs/surfaces.md"
```

# Close DEF-005 with real-GPU W1-W4, W5 Web, and AccessKit latency gates

## Scope

Close `DEF-005` in `DEFERRED.md`. Add real-GPU `W1`–`W4`, `W5` Web bundle, and OS `AccessKit` latency gates.

* Add a real-GPU `W1`–`W4` frame, RSS, and leak harness (`<= 250 MB` `VmRSS`, `<= 5 MiB` per `1,000` frames).
* Add the `W5` Web bundle check (`<= 2.0 MiB` gzip cap) with DOM and `Canvas2D` verification.
* Add an OS `AccessKit` `10–15 Hz` latency gate across `srx-kit` and `srx-ui`.
* Record hardware tier metadata with each benchmark artifact.
* Update row `DEF-005` in `DEFERRED.md` with its live test paths.

## Acceptance Criteria

* Keep `srx-drive` strictly inside dev/CI and excluded from release binaries.
* Fail the gate when RSS, leak slope, gzip size, or `AccessKit` latency exceeds spec limits.
* Keep zero `libwebkit*`, `libgtk*`, or `WebView2` linkage inside `srx-ui`.

## Extensive Verification Plan

* Add unit tests for budget threshold checks, metadata parsing, and gzip size guards.
* Add integration tests for `W1`–`W4` headless/GPU harnesses, `W5` Web checks, and `AccessKit` update budgets.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo xtask docs deferred-check`.
