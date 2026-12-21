<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4e20-719a-b599-9e62efa3b953"
key = "t-crate-srx-bots"
kind = "task"
title = "Implement srx-bots runtime, SOUL/MEMORY upkeep, HMAC webhooks, and bridges"
status = "done"
priority = "p1"
epic = "e-v02-bots-dream"
depends_on = ["t-v02-schema-v2-loop"]
labels = ["v0.2.0", "bots", "relay"]

[ext]
checkpoint = "2C"
crates = ["srx-bots", "srx-relay", "srx-store", "srx-policy", "srx"]
freeze = ["FF-034", "FF-099", "FF-100", "FF-101", "FF-102", "FF-103", "FF-104"]
milestone = "v0.2.0"
spec = "specs/agent.md"
```

# Implement srx-bots runtime, SOUL/MEMORY upkeep, HMAC webhooks, and bridges

## Scope

Create the pure-Rust `srx-bots` crate for self-hosted bot automation, memory upkeep, HMAC webhooks, and chat bridges.

* Implement `24` bot templates and signed `@mention` group rooms with explicit taint ranks (`FF-099`).
* Implement `SOUL.md` and `MEMORY.md` with read-only `Look Around` and zero-tool `Memory Upkeep` (`FF-100`).
* Add secret-scrub importers for OpenClaw, Hermes, and OpenBot that refuse DB and private-key files (`FF-101`).
* Add constant-time `subtle` HMAC webhooks, offline `bot-eval` (`FF-104`), and self-hosted bridges via `srx-relay` and `srx-proxy --broker` (`FF-102`, `FF-103`).

## Acceptance Criteria

* Never read `chat.db` or request Full Disk Access; limit iMessage to opt-in `Interop`.
* Verify webhook HMAC signatures in constant time with replay-window enforcement.
* Keep every external token inside `srx-proxy --broker` and scrub imported secrets with `SecretMatcher`.

## Extensive Verification Plan

* Add unit tests for taint-rank propagation, HMAC replay rejection, importer refusal rules, and zero-tool upkeep.
* Add integration tests for `local_automations` triggers, offline `bot-eval`, and `srx-relay` bridge round trips.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

## Verification

* Implemented `crates/srx-bots` with `24` templates, signed `@mention` group rooms, read-only `Look Around`, and zero-tool `Memory Upkeep`.
* Implemented secret-scrub importers for OpenClaw, Hermes, and OpenBot that refuse databases, private keys, and cookie stores.
* Added constant-time `subtle` HMAC webhook verification, `srx-proxy --broker` guards, opt-in iMessage `Interop` checks, and offline `bot-eval`.
* Extended `crates/srx-store` with `bot_triggers` and `bot_memory_index` CRUD and `crates/srx-relay` with bounded `BotDeliver`/`BotPoll` bridge operations.
* Wired `srx bots` CLI subcommands (`templates`, `import`, `eval`, `verify-webhook`, `upkeep`).
* Verified zero new external dependencies and `#![forbid(unsafe_code)]` across modified crates.
