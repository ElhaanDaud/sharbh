<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4b3b-78b9-aac2-f976b23d4c87"
key = "e-v02-bots-dream"
kind = "epic"
title = "Self-Hosted Bots and Offline Self-Refine Dream (srx-bots, srx-dream)"
status = "todo"
priority = "p1"

[ext]
checkpoint = "2C"
milestone = "v0.2.0"
```

# Self-Hosted Bots and Offline Self-Refine Dream (srx-bots, srx-dream)

## Scope

Ship self-hosted bot automation (`srx-bots`) and offline self-refine verification (`srx-dream`) for `v0.2.0`.

* Run bot templates, `SOUL.md`/`MEMORY.md` upkeep, constant-time HMAC webhooks, and self-hosted chat bridges.
* Run `srx-dream` offline with deterministic `Bucket D` admission and strict `V-INV-08` verifier isolation.

## Verification Gates

* Pass HMAC replay, secret-scrub importer, and `srx-proxy --broker` isolation tests.
* Pass `srx-dream` budget-cap, determinism, and `srx-verify`/`srx-oracle` isolation tests.
