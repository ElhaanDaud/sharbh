<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a29f00-2222-7000-8000-000000000004"
key = "t-v01-opencode-mobile"
kind = "task"
title = "Implement OpenCode Mobile parity, E2EE push decrypt, and signed approvals"
status = "done"
priority = "p0"
epic = "e-v01-opencode"
depends_on = ["t-v01-opencode-core"]
labels = ["opencode", "mobile", "relay", "v0.1.0"]

[ext]
checkpoint = "0I"
crates = ["srx-mobile", "srx-relay"]
freeze = ["FF-186"]
milestone = "v0.1.0"
```

# Implement OpenCode Mobile parity, E2EE push decrypt, and signed approvals

## Scope

* Preserve the frozen 8-symbol C-ABI while adding real X25519+HKDF+ChaCha20-Poly1305 push decrypt, predictive echo, draft preservation, and canonical approval payloads in `srx-mobile`.
* Add OpenCode REST routes, `Last-Event-ID` SSE frames, and P-256 verification with device key pinning and nonce replay checks in `srx-relay`.
* Update `app/apple` and `app/android` with chat, pins, diff comments, machines, loopback-only Android cleartext config, single SSE stream with backoff, and signed biometric approvals.
