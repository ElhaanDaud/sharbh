# t-crate-srx-bots

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

Added the pure-Rust `srx-bots` crate, `srx-store` bot table CRUD, `srx-relay` bot bridge operations, and `srx bots` CLI subcommands.

* Shipped `24` read-only declarative bot templates and Ed25519-signed `@mention` group rooms with monotonic taint propagation (`FF-099`).
* Added `SOUL.md` and `MEMORY.md` trust-rank loading, read-only `Look Around`, and zero-tool `Memory Upkeep` with hard token caps (`FF-100`).
* Added OpenClaw, Hermes, and OpenBot importers that refuse databases, `chat.db`, private keys, and cookie stores before scrubbing secrets (`FF-101`).
* Added constant-time `subtle` HMAC-SHA256 webhooks with replay windows and offline `bot-eval` fixtures (`FF-104`).
* Added `srx-proxy --broker` token indirection, opt-in iMessage `Interop` guards, `local_automations` rate-limit gates, and `srx-relay` `BotDeliver`/`BotPoll` bridge queues (`FF-034`, `FF-102`, `FF-103`).
