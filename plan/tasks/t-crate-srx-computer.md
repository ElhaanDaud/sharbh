<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-2005-7000-8000-000000000415"
key = "t-crate-srx-computer"
kind = "task"
title = "Implement srx-computer three-OS accessibility and verified emulator interop"
status = "done"
priority = "p2"
epic = "e-v04-voice-computer"
depends_on = ["t-v04-schema-v4-mdm"]
labels = ["v0.4.0", "computer", "emulator"]

[ext]
checkpoint = "4B"
crates = ["srx-computer", "srx-policy", "srx-sys"]
freeze = ["FF-108", "FF-109"]
milestone = "v0.4.0"
spec = "specs/surfaces.md"
```

# Implement srx-computer three-OS accessibility and verified emulator interop

## Scope

Create `srx-computer` for three-OS accessibility automation and verified mobile emulator control.

* Implement default-off AX, UIAutomation, and AT-SPI actions with explicit window allowlists (`FF-108`).
* Block Sharbh windows and TCC dialogs, pause on `Cedar` modals, and reject destructive chords via `InputEvent`.
* Add verified `simctl` and `scrcpy` emulator `Interop` using Ed25519-signed release manifests (`FF-109`).

## Acceptance Criteria

* Keep computer control disabled until explicit user opt-in.
* Reject unverified or tampered `scrcpy` binaries before execution.
* Keep all three-OS accessibility dependencies isolated inside `srx-computer`.

## Extensive Verification Plan

* Add unit tests for window allowlists, destructive-chord rejection, modal pause rules, and manifest verification.
* Add integration tests for `Cedar` policy gating and emulator dry-run guards.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
