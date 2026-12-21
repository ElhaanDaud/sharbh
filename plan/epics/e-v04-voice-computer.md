<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-0003-7000-8000-000000000402"
key = "e-v04-voice-computer"
kind = "epic"
title = "Local Voice Dictation and Three-OS Computer Use (srx-voice, srx-computer)"
status = "done"
priority = "p2"

[ext]
checkpoint = "4B"
milestone = "v0.4.0"
```

# Local Voice Dictation and Three-OS Computer Use (srx-voice, srx-computer)

## Scope

Deliver `v0.4.0` local voice dictation, local TTS, three-OS accessibility control, and verified emulator interop.

* Implement `srx-voice` over `srx-onnx` with pure-Rust `loqui-g2p` and zero `espeak-ng`.
* Implement `srx-computer` with default-off gating, window allowlists, and destructive-chord guards.
* Verify `simctl` and `scrcpy` emulator `Interop` against Ed25519 release manifests.

## Verification Gates

* Pass voice weight license allowlist tests and offline inference smoke checks.
* Pass Sharbh-window block, TCC-dialog block, and destructive-chord rejection tests.
