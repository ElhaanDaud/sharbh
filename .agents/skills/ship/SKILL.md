---
name: ship
description: "Pick a backlog feature, run two-wave EGM review and tests, and release."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `<key>`, `--epic <key>`, `--milestone <m>`, `--bump alpha|beta|rc|graduate|patch|minor|major`, `--release none`, `--dry-run`).

1. Run `cargo xtask flow doctor` and `cargo xtask backlog check`. Stop on failure.
2. Select a ready feature from `plan/tasks/`:
   - If `<key>` is given, run `cargo xtask backlog show <key>`. Otherwise run `cargo xtask backlog next` (with any `--epic` or `--milestone` filter).
   - Run `cargo xtask flow start feat-<key>` and claim the task with `cargo xtask backlog pick <key>`.
3. Wave 1 (Pre-code EGM design and readiness):
   - Read `plan/tasks/<key>.md`, linked `specs/`, `adr/`, and `features/freeze.md` rows. Confirm `AGENTS.md` license and security rules.
   - Launch parallel cold Goldfish (`egm-design`, `egm-zoom-out`, `egm-implementation-readiness`, `egm-inventive-catalyst`) compiled by `egm-synthesizer` with zero prior reasoning shared.
   - Resolve design contradictions, lock minimal clean-room architecture, and freeze the extensive test matrix before editing code. Log `AirgapLocal` `AvailabilityHold` if offline.
4. Implement the feature in pure Rust with extensive tests:
   - Add unit tests for core logic, boundary inputs, and invariants.
   - Add integration tests for happy paths, error paths, idempotency, and fail-closed security or redaction checks.
   - Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo check --no-default-features -p srx-proto`.
5. Complete the task and run `Bucket D` gates:
   - Add an ASD-STE100 entry at `CHANGELOG.d/<key>.md`.
   - Run `cargo xtask backlog set-status <key> done` and `cargo xtask backlog sync`.
   - Run `cargo xtask validate`, `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask backlog check`, `cargo xtask flow agents check`, and `cargo xtask package --target all --dry-run`.
6. Wave 2 (Post-code EGM audit before guarded release):
   - Launch parallel cold Goldfish (`egm-codebase-details`, `egm-design`, `egm-comprehension`, `egm-style`) compiled by `egm-synthesizer` on the full diff, tests, `CHANGELOG.d/<key>.md`, and release preview.
   - Resolve every `CONCERN` or `DAMAGING` finding and re-run impacted tests (`Bucket D` governs `Bucket N`; log `AirgapLocal` `AvailabilityHold` if offline).
   - Commit atomic feature changes inside the worktree with SSH signing and active hooks.
7. Prepare a guarded release:
   - If `--release none` is given, finish through `/land feat-<key> --direct` and stop.
   - Run `cargo xtask release status` and `cargo xtask release prepare --bump <tier> --dry-run` (default `--bump alpha`).
   - Present test summary, Wave 1 and Wave 2 EGM status, target version, changelog preview, and packager output. Ask the human maintainer to confirm before writing release files, tagging, or pushing. Stop under `--dry-run`.
8. After explicit human confirmation:
   - Run `cargo xtask release prepare --bump <tier>` and commit `chore(release): v<version>`.
   - Rebase linearly onto `origin/main`, push with `git push origin HEAD:main`, run `git tag -s v<version> -m "Release v<version>"`, and push `git push origin v<version>`. Never force-push.
   - Run `cargo xtask flow cleanup feat-<key>`. Report task key, test counts, EGM verdicts, version, commit SHA, and signed tag.

<!-- srx:door:generated -->
