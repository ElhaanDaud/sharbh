<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-0005-7000-8000-000000001001"
key = "e-v10-ga-graduation"
kind = "epic"
title = "v1.0.0 General Availability Freeze, Fuzz, Miri, Soak, and Release Attestations"
status = "done"
priority = "p2"

[ext]
checkpoint = "10A"
milestone = "v1.0.0"
```

# v1.0.0 General Availability Freeze, Fuzz, Miri, Soak, and Release Attestations

## Scope

Complete the `v1.0.0` GA graduation gates from [design/roadmap.md](../../design/roadmap.md).

* Add deterministic fuzz harnesses and `Miri` test coverage for core parsers, codecs, and policy evaluation.
* Wire CycloneDX `1.6` SBOM generation, `cargo-about` checks, and `sigstore`/DSSE release attestations.
* Add the multi-surface soak and RSS leak-slope harness across `srxd`, `srx-pty`, `srx-agent`, and `srx-collab`.
* Freeze wire protocol `1.0` golden frames and all five primary SQLite schemas with deprecation windows.

## Verification Gates

* Pass fuzz, `Miri`, SBOM, and soak harness checks in CI with zero RSS leaks or hash-chain breaks.
* Verify drop-and-rebuild compatibility for `srx-verify.db` and `srx-advisory.db`.
