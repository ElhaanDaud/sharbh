<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-2004-7000-8000-000000000414"
key = "t-crate-srx-voice"
kind = "task"
title = "Implement srx-voice local dictation and TTS over srx-onnx"
status = "todo"
priority = "p2"
epic = "e-v04-voice-computer"
depends_on = ["t-v04-schema-v4-mdm"]
labels = ["v0.4.0", "voice", "onnx"]

[ext]
checkpoint = "4B"
crates = ["srx-voice", "srx-onnx"]
freeze = ["FF-107"]
milestone = "v0.4.0"
spec = "specs/surfaces.md"
```

# Implement srx-voice local dictation and TTS over srx-onnx

## Scope

Create the `srx-voice` crate for local voice dictation and text-to-speech over `srx-onnx`.

* Integrate `Silero`, `Parakeet`, and `Kokoro` pipelines via `srx-onnx` (`FF-107`).
* Use pure-Rust `loqui-g2p` with zero `espeak-ng` dependency.

## Acceptance Criteria

* Allow only `MIT`, `Apache-2.0`, or attributed `CC-BY-4.0` model weights.
* Run offline with zero audio upload in `AirgapLocal` mode.
* Hold exclusive GPU leases through `ResourceLeaseBroker` on capped hosts.

## Extensive Verification Plan

* Add unit tests for weight license validation, manifest SHA-256 pinning, and `AirgapLocal` enforcement.
* Add integration tests for offline VAD and G2P conversion pipelines.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
