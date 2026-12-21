<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4a45-767e-a3e3-6272574813e8"
key = "e-def-gates"
kind = "epic"
title = "Close Deferred Enforcement Register (DEF-004 and DEF-005)"
status = "done"
priority = "p1"

[ext]
checkpoint = "0F"
milestone = "v0.1.0"
```

# Close Deferred Enforcement Register (DEF-004 and DEF-005)

## Scope

Close the two open rows (`DEF-004` and `DEF-005`) in `DEFERRED.md` and keep `VERSION` at `0.0.1`.

* Add optional `cvc5` `Interop` formal policy proof verification in `srx-verify` and `srx-policy`.
* Add real-GPU `W1`–`W4`, `W5` Web bundle, and OS `AccessKit` latency gates across `srx-drive`, `srx-ui`, `srx-web`, and `srx-kit`.

## Verification Gates

* Pass `cargo xtask docs deferred-check` with `open=0`.
* Pass all workspace tests, `clippy --all-targets -- -D warnings`, and license checks.
