<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-3002-7000-8000-000000001012"
key = "t-v10-sbom-release-attest"
kind = "task"
title = "Wire CycloneDX 1.6 SBOM, cargo-about, and sigstore/DSSE release attestations"
status = "todo"
priority = "p1"
epic = "e-v10-ga-graduation"
depends_on = ["t-crate-srx-verify-index", "t-crate-srx-cluster-telemetry"]
labels = ["v1.0.0", "sbom", "release"]

[ext]
checkpoint = "10A"
crates = ["srx-verify", "srx-xtask"]
milestone = "v1.0.0"
spec = "specs/verify.md"
```

# Wire CycloneDX 1.6 SBOM, cargo-about, and sigstore/DSSE release attestations

## Scope

Wire supply-chain attestation and SBOM verification into release automation.

* Generate CycloneDX `1.6` SBOM manifests from workspace dependency metadata.
* Verify `cargo-about` license attribution against the Sharbh SPDX allowlist.
* Emit offline `DSSE`/`in-toto` attestation bundles and opt-in `sigstore` signatures in `cargo xtask release`.

## Acceptance Criteria

* Reject any release artifact that lacks a matching SBOM digest or valid attestation envelope.
* Keep release workflows fail-closed with zero unlicensed or excluded crates.

## Extensive Verification Plan

* Test SBOM generation, digest verification, and tampered-bundle refusal offline.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
