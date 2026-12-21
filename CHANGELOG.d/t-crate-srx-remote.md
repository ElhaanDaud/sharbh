# t-crate-srx-remote

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

Added the pure-Rust `srx-remote` crate covering WSL 2 `vsock` relays, transactional SSH activation, cloud VM leases, sanitized remote layouts, loopback PKCE `S256` auth, and federated dispatch.

* Added WSL 2 `vsock` launch verification refusing login profiles, TCP binds, and tampered digests with mutual Ed25519/HMAC auth (`FF-110`, `TC-32`).
* Added `TransactionalSshActivator` enforcing protocol floor, monotonic `release_epoch_ns`, and atomic health-probe rollback (`FF-111`, `TC-33`).
* Added `TrustedRepoHead` `environment_recipes` parsing and `CloudLeaseManager` persistence with auto-reap in `cloud_leases` (`FF-112`).
* Added declarative remote layout sanitization rejecting commands, env maps, and secrets (`FF-113`, `TC-34`).
* Added loopback-only `HostOAuthBroker` (`PKCE S256`) and `FederatedDispatchRouter` (`--on <server>`) (`FF-118`, `FF-122`).
