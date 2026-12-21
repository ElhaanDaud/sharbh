<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-2002-7000-8000-000000000412"
key = "t-crate-srx-remote"
kind = "task"
title = "Implement srx-remote SSH servers, WSL 2 vsock, cloud VMs, and federated dispatch"
status = "done"
priority = "p2"
epic = "e-v04-remote-cluster"
depends_on = ["t-v04-schema-v4-mdm"]
labels = ["v0.4.0", "remote", "ssh", "vm"]

[ext]
checkpoint = "4A"
crates = ["srx-remote", "srx-sys", "srx-sandbox", "srx-store", "srxd"]
freeze = ["FF-110", "FF-111", "FF-112", "FF-113", "FF-118", "FF-122"]
milestone = "v0.4.0"
spec = "specs/compute.md"
```

# Implement srx-remote SSH servers, WSL 2 vsock, cloud VMs, and federated dispatch

## Scope

Create the `srx-remote` crate for managed remote `srxd` hosts, WSL 2 guests, ephemeral VMs, and federated dispatch.

* Add WSL 2 `vsock` guest relay verification with mutual Ed25519/HMAC challenge (`FF-110`).
* Add transactional SSH `srxd` activation with `min_protocol_ver`, `release_epoch_ns`, and health-probe rollback (`FF-111`).
* Add opt-in ephemeral cloud VM recipes tracked in `cloud_leases` (`FF-112`) and sanitized remote layout restore (`FF-113`).
* Add loopback `host-oauth` PKCE `S256` broker (`FF-118`) and federated `--on <server>` dispatch (`FF-122`).

## Acceptance Criteria

* Require `UserGlobal` opt-in plus cost and TTL approval before cloud VM creation.
* Strip commands and secrets from restored remote layout snapshots.
* Keep zero HTTP dependencies inside `srx-store` for `host-oauth`.

## Extensive Verification Plan

* Add unit tests for SSH activation rollback, layout sanitization, PKCE `S256` validation, and `vsock` digest pinning.
* Add integration tests for `cloud_leases` and `task_leases.target_host_id` dispatch routing.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

## Verification

* Created pure-Rust `crates/srx-remote` with zero new external dependencies and zero HTTP dependencies in `srx-store`.
* Implemented WSL 2 `vsock`-only launch verification, login-profile blocking, constant-time SHA-256 pinning, and mutual Ed25519/HMAC challenge-response (`FF-110`, `TC-32`).
* Implemented `TransactionalSshActivator` with `min_protocol_ver`, monotonic `release_epoch_ns`, Ed25519 verification, and atomic health-probe rollback (`FF-111`, `TC-33`).
* Implemented `TrustedRepoHead` `.srx/config.toml` `environment_recipes` parsing and `CloudLeaseManager` over `cloud_leases` with opt-in, cost/TTL approval, and auto-reap (`FF-112`).
* Implemented `sanitize_and_validate_layout` blocking forbidden command/env/secret fields and `SecretMatcher` matches (`FF-113`, `TC-34`).
* Implemented loopback `HostOAuthBroker` with RFC 7636 PKCE `S256` constant-time verification (`FF-118`) and `FederatedDispatchRouter` for `--on <server>` (`FF-122`).
